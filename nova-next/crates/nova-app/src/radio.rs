// Quran Radio's window (new in 1.8): what it shows and what it asks for. The island does the
// playing (views/radio.js); this passes the window's choice to the island and the island's state
// back to the window. Favourites live in radio.json in the data folder.
use std::{cell::RefCell, rc::Rc, sync::OnceLock};

use serde_json::{json, Value};

use crate::{prefs::Kind, App};

/// The 114 surah names, in Mushaf order (mp3quran's list).
pub fn suwar() -> Value {
    static NAMES: OnceLock<Value> = OnceLock::new();
    NAMES
        .get_or_init(|| {
            let v: Value = serde_json::from_str(include_str!("../../../tools/radio/source/suwar.json")).unwrap_or_default();
            let mut list: Vec<(i64, String)> = v["suwar"].as_array().into_iter().flatten().filter_map(|s| Some((s["id"].as_i64()?, s["name"].as_str()?.trim().to_string()))).collect();
            list.sort();
            Value::Array(list.into_iter().map(|(_, n)| json!(n)).collect())
        })
        .clone()
}

/// (3.6.9) A station's playable address. Live stations answer their https address with a redirect
/// to a plain-http edge host, and the page - which lives on the app's own https origin - is not
/// allowed to load that: it stalls for ever on "Reconnecting...". So the redirect is resolved here,
/// on a worker thread, and the edge host is asked over https, which it serves with the same token.
/// Anything that cannot be resolved is handed back unchanged, so a direct https station is untouched.
///
/// (3.6.11) The walk follows each answer's own `Location` header instead of the request handle's
/// idea of where it ended up, every outcome is written to nova.log, and the https address is handed
/// over even when its confirmation request fails: a plain-http address can never be played, so the
/// https one is always the better answer and the page names the reason if it still will not play.
///
/// (3.6.15) An https address is handed back untouched, with no request made at all. The stations
/// that needed the walk (https answered by a plain-http edge) left the list in 3.6.12, and every
/// station since is https with no redirect off it, so the walk only spent connections: redirect_to
/// and final_url each open a real GET on the stream server, and a server that caps listeners per
/// address can then refuse the page's own connection, the one that was supposed to make the sound.
/// Only a plain-http address still walks, to be upgraded to its https edge.
pub fn resolve(url: &str) -> String {
    let u = url.trim();
    if u.starts_with("https://") {
        nova_core::log::info(&format!("[radio] resolve skipped, already https: {u}"));
        return u.to_string();
    }
    if !u.starts_with("http://") {
        return u.to_string();
    }
    let out = resolve_now(u);
    nova_core::log::info(&format!("[radio] resolve {u} -> {out}"));
    out
}

fn resolve_now(u: &str) -> String {
    let Some(mut at) = nova_core::http::redirect_to(u, 8000) else {
        nova_core::log::info("[radio] the station's address could not be reached");
        return u.to_string();
    };
    // the same token over the edge host's https port: the one address this page may play
    if let Some(rest) = at.strip_prefix("http://") {
        at = format!("https://{rest}");
    }
    if !at.starts_with("https://") {
        return u.to_string();
    }
    match nova_core::http::final_url(&at, 8000) {
        Some(v) if v.starts_with("https://") => at,
        other => {
            nova_core::log::info(&format!("[radio] the edge host answered {other:?} over https"));
            at
        }
    }
}

/// The radio's stations, if it is installed and on.
fn stations(a: &Rc<RefCell<App>>) -> Value {
    let active = a.borrow().plugins.active();
    active.as_array().and_then(|l| l.iter().find(|p| p["kind"] == "radio")).map(|p| p["stations"].clone()).unwrap_or(json!([]))
}

fn favorites(a: &Rc<RefCell<App>>) -> Value {
    a.borrow().core.store.load("radio.json").map(|v| v["favorites"].clone()).filter(Value::is_array).unwrap_or(json!([]))
}

/// Everything the window shows when it opens.
pub fn data(a: &Rc<RefCell<App>>) -> Value {
    json!({ "stations": stations(a), "suwar": suwar(), "now": a.borrow().radio_now.clone(), "favorites": favorites(a) })
}

fn to_window(a: &Rc<RefCell<App>>, state: Value) {
    crate::prefs::send_kind(a, Kind::Radio, "radio-state", state);
}

/// The island's radio changed (station, surah, playing).
pub fn now(a: &Rc<RefCell<App>>, v: Value) {
    a.borrow_mut().radio_now = v.clone();
    to_window(a, json!({ "now": v }));
}

/// The plugin was switched on / off, removed or updated.
pub fn plugins_changed(a: &Rc<RefCell<App>>) {
    let s = stations(a);
    to_window(a, json!({ "stations": s }));
}

/// Messages from the window (radio/preload.js).
pub fn channel(a: &Rc<RefCell<App>>, channel: &str, args: &[Value]) -> Option<Value> {
    let arg0 = args.first().cloned().unwrap_or(Value::Null);
    match channel {
        "radio-data" => return Some(data(a)),
        // the island plays it
        "radio-play" => {
            let station = arg0["station"].as_str().filter(|s| !s.is_empty() && s.len() <= 80).map(str::to_string);
            let surah = arg0["surah"].as_i64().filter(|n| (1..=114).contains(n));
            let page = a.borrow().page.clone();
            if let (Some(st), Some(p)) = (station, page) {
                p.event("radio-play", json!({ "station": st, "surah": surah }));
            }
        }
        "radio-fav" => {
            let (Some(id), on) = (arg0.as_str(), args.get(1) == Some(&json!(true))) else { return Some(Value::Null) };
            let mut list: Vec<Value> = favorites(a).as_array().cloned().unwrap_or_default();
            list.retain(|x| x.as_str() != Some(id));
            if on && id.len() <= 80 {
                list.push(json!(id));
            }
            let _ = a.borrow().core.store.save("radio.json", &json!({ "favorites": list }));
            to_window(a, json!({ "favorites": list }));
        }
        "radio-window" => match arg0.as_str() {
            Some("close") => crate::prefs::close_kind(Kind::Radio),
            Some("minimize") => crate::prefs::minimize_kind(Kind::Radio),
            _ => {}
        },
        _ => return None,
    }
    Some(Value::Null)
}
