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

/// (3.6.17) The app fetches the stream itself and hands it to the page over loopback. The page's
/// own network path (the WebView2 process) delivered no audio at all on the owner's machine -
/// allowed hosts stalled with no byte arriving, the rest were refused by the page's CSP - while
/// the app's own WinHTTP path (updates, weather) works. Through here the page loads only
/// 127.0.0.1, the CSP question disappears, an https address answered by a plain-http edge is
/// followed on this side, and nova.log names the upstream status and byte count either way.
static PROXY_PORT: OnceLock<u16> = OnceLock::new();

/// The loopback port the page plays stations through, starting the server on first use.
pub fn proxy_port() -> u16 {
    *PROXY_PORT.get_or_init(|| {
        let listener = match std::net::TcpListener::bind(("127.0.0.1", 0)) {
            Ok(l) => l,
            Err(e) => {
                nova_core::log::error(&format!("[radio] the loopback stream server could not start: {e}"));
                return 0;
            }
        };
        let port = listener.local_addr().map(|a| a.port()).unwrap_or(0);
        nova_core::log::info(&format!("[radio] the loopback stream server is on 127.0.0.1:{port}"));
        std::thread::spawn(move || {
            for conn in listener.incoming() {
                match conn {
                    Ok(sock) => {
                        std::thread::spawn(move || serve_stream(sock));
                    }
                    Err(_) => break,
                }
            }
        });
        port
    })
}

/// The hosts a station may stream from: the checked list's, and no others, so the loopback
/// server is never an open proxy for whatever asks.
fn stream_host_ok(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://")) else { return false };
    let host = rest.split(['/', ':', '?']).next().unwrap_or("").to_ascii_lowercase();
    const HOSTS: &[&str] = &[
        "awwabradio.com",
        "l3.itworkscdn.net",
        "webradio1.tda.dz",
        "radio.mp3islam.com",
        "live.atyaf.co",
        "halo.streamerr.co",
        "radio.trtel.vip",
        "live.trtel.vip",
        "qurango.net",
        "cdn.mp3quran.net",
    ];
    HOSTS.contains(&host.as_str()) || host.ends_with(".qurango.net") || host.ends_with(".radiojar.com")
}

fn pct_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn serve_stream(mut sock: std::net::TcpStream) {
    use std::io::{Read, Write};
    // each chunk goes out as it arrives, never held back to fill a packet
    let _ = sock.set_nodelay(true);
    let _ = sock.set_read_timeout(Some(std::time::Duration::from_secs(10)));
    let mut req = Vec::new();
    let mut buf = [0u8; 4096];
    while !req.windows(4).any(|w| w == b"\r\n\r\n") && req.len() < 16384 {
        match sock.read(&mut buf) {
            Ok(0) | Err(_) => return,
            Ok(n) => req.extend_from_slice(&buf[..n]),
        }
    }
    let line = String::from_utf8_lossy(&req);
    let target = line.split_whitespace().nth(1).unwrap_or("");
    let Some(enc) = target.strip_prefix("/radio?u=") else {
        let _ = sock.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n");
        return;
    };
    let url = pct_decode(enc.split('&').next().unwrap_or(""));
    if !stream_host_ok(&url) {
        nova_core::log::error(&format!("[radio] refused a stream address outside the station hosts: {url}"));
        let _ = sock.write_all(b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\n\r\n");
        return;
    }
    nova_core::log::info(&format!("[radio] fetching the stream in the app: {url}"));
    let mut body = match sock.try_clone() {
        Ok(s) => s,
        Err(_) => return,
    };
    // (3.6.20) The answer never ends while the page is listening. A live station that closes (or
    // drops) is opened again and its bytes keep going into the same response: a declared length that
    // is not reached is a network error to Chromium, and the player falls straight back to
    // "Reconnecting...". Only a failed write to the page ends the answer.
    const DECLARED: u64 = 1 << 30;
    let head_sent = std::cell::Cell::new(false);
    let total = std::cell::Cell::new(0u64);
    let gone = std::cell::Cell::new(false);
    let empty_runs = std::cell::Cell::new(0u32);
    let started = std::time::Instant::now();
    let mut first_logged = false;
    while !gone.get() && total.get() < DECLARED {
        let before = total.get();
        let r = nova_core::http::stream(
            &url,
            &mut |status, content_type| {
                if head_sent.get() {
                    // a reconnect: the head is already out, only the bytes matter now
                    return true;
                }
                let ct = if content_type.is_empty() { "audio/mpeg" } else { content_type };
                nova_core::log::info(&format!("[radio] the station answered {status} {ct}: {url}"));
                if !(200..300).contains(&status) {
                    let _ = sock.write_all(format!("HTTP/1.1 {status} Upstream\r\nContent-Length: 0\r\n\r\n").as_bytes());
                    return false;
                }
                head_sent.set(
                    sock.write_all(format!("HTTP/1.1 200 OK\r\nContent-Type: {ct}\r\nCache-Control: no-store\r\nAccept-Ranges: none\r\nContent-Length: {DECLARED}\r\nConnection: close\r\n\r\n").as_bytes())
                        .is_ok(),
                );
                head_sent.get()
            },
            &mut |chunk| {
                let room = DECLARED.saturating_sub(total.get());
                if room == 0 {
                    return false;
                }
                let n = (chunk.len() as u64).min(room) as usize;
                if body.write_all(&chunk[..n]).is_err() {
                    gone.set(true);
                    return false;
                }
                total.set(total.get() + n as u64);
                true
            },
        );
        if gone.get() {
            break;
        }
        match r {
            Ok(_) if !head_sent.get() => {
                // the station refused before any byte reached the page: nothing to keep open
                nova_core::log::error(&format!("[radio] the station gave no stream: {url}"));
                break;
            }
            Ok(n) => {
                nova_core::log::info(&format!("[radio] the station closed after {n} bytes ({} to the page); opening it again: {url}", total.get()));
            }
            Err(e) => {
                if !head_sent.get() {
                    nova_core::log::error(&format!("[radio] the stream failed: {e}: {url}"));
                    let _ = sock.write_all(b"HTTP/1.1 502 Bad Gateway\r\nContent-Length: 0\r\n\r\n");
                    break;
                }
                nova_core::log::warn(&format!("[radio] the stream dropped after {} bytes ({e}); opening it again: {url}", total.get()));
            }
        }
        if !first_logged && total.get() > 0 {
            first_logged = true;
            nova_core::log::info(&format!("[radio] the first bytes reached the page after {} ms", started.elapsed().as_millis()));
        }
        if total.get() == before {
            empty_runs.set(empty_runs.get() + 1);
            if empty_runs.get() >= 8 {
                nova_core::log::error(&format!("[radio] the station keeps closing without audio: {url}"));
                break;
            }
        } else {
            empty_runs.set(0);
        }
        std::thread::sleep(std::time::Duration::from_millis(300));
    }
    nova_core::log::info(&format!("[radio] the stream ended after {} bytes: {url}", total.get()));
}
