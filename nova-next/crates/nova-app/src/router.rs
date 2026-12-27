// Routes page messages (the channels in contract/ipc.json) to the app. Channels not ported yet
// answer invokes with null and are counted, so each step can see what is still missing.
use std::collections::HashMap;
use std::{cell::RefCell, collections::BTreeMap, rc::Rc};

use nova_web::Msg;
use serde_json::{json, Value};

use crate::{screen::Rect, App};

thread_local! {
    static SEEN: RefCell<BTreeMap<String, u32>> = const { RefCell::new(BTreeMap::new()) };
}

/// (3.3.90) Where every page reads the applied theme from: a stylesheet the app saved itself and
/// serves from its own origin, so a multi-megabyte pack never has to cross the page bridge.
pub const THEME_URL: &str = "https://nova.island/__theme.css";

/// The commands the island may send to the system bridge (nova.js MEDIA_CMD).
fn media_cmd_ok(c: &str) -> bool {
    let num = |s: &str| !s.is_empty() && s.split_once('.').map_or(s.bytes().all(|b| b.is_ascii_digit()), |(a, b)| !a.is_empty() && !b.is_empty() && a.bytes().chain(b.bytes()).all(|x| x.is_ascii_digit()));
    match c.split_once(' ') {
        None => matches!(c, "toggle" | "next" | "prev" | "mute"),
        Some(("seek", v)) => num(v),
        Some(("vol", v)) => (v.starts_with('0') || v.starts_with('1')) && (v.len() == 1 || v.as_bytes()[1] == b'.') && num(v),
        Some(("bright", v)) => (1..=3).contains(&v.len()) && v.bytes().all(|b| b.is_ascii_digit()),
        _ => false,
    }
}

/// Which page a message came from. Each page numbers its own requests, so an id carries the page:
/// id * 8 + page (1.8.3: room for the Tasks window and more).
#[derive(Clone, Copy, PartialEq)]
pub enum Src {
    Island = 0,
    Prefs = 1,
    Mini = 2,
    Radio = 3,
    Tasks = 4,
    Dock = 5,
}

const SRC_SLOTS: u64 = 8;

thread_local! {
    /// Tests: every answer the Settings page got, to replay to 1.7 for the golden comparison.
    static RECORD: RefCell<Option<(HashMap<u64, String>, Vec<Value>)>> = const { RefCell::new(None) };
}

pub fn record_start() {
    RECORD.with(|r| *r.borrow_mut() = Some((HashMap::new(), Vec::new())));
}

pub fn record_take() -> Value {
    RECORD.with(|r| r.borrow_mut().take().map(|(_, v)| Value::Array(v)).unwrap_or(Value::Null))
}

/// The answer to request `id` (as handle() numbered it), to the page that asked.
pub fn answer(app: &Rc<RefCell<App>>, id: u64, v: Value) {
    if id % SRC_SLOTS == Src::Prefs as u64 {
        RECORD.with(|r| {
            if let Some((pending, out)) = r.borrow_mut().as_mut() {
                if let Some(c) = pending.remove(&id) {
                    out.push(json!({ "c": c, "v": v }));
                }
            }
        });
    }
    let page = match id % SRC_SLOTS {
        0 => app.borrow().page.clone(),
        1 => app.borrow().prefs.as_ref().map(|p| p.page.clone()),
        2 => crate::mini::page(),
        3 => crate::prefs::page(app, crate::prefs::Kind::Radio),
        4 => crate::prefs::page(app, crate::prefs::Kind::Tasks),
        // (3.6.8) the dock is out of the product, so its reply slot is gone with it
        _ => None,
    };
    if let Some(p) = page {
        p.resolve(id / SRC_SLOTS, v);
    }
}

/// generalState() in nova.js
pub fn general_state(app: &Rc<RefCell<App>>) -> Value {
    let s = app.borrow();
    json!({
        "shown": !s.core.user_hidden,
        "vertical": s.core.prefs.get("vertical").and_then(Value::as_bool).unwrap_or(false),
        "side": s.core.prefs.get("side").and_then(Value::as_str).unwrap_or("right"),
        "startWithWindows": crate::startup::starts_with_windows(),
        "version": env!("CARGO_PKG_VERSION"),
        "store": crate::startup::store(),
        "battery": s.glass.battery.0,
        "saver": s.glass.saver_on,
    })
}

/// (3.3.9) writes features and does what follows a change: the page, the glass, the layout.
pub fn set_features(app: &Rc<RefCell<App>>, patch: &Value) {
    let before = app.borrow().core.features.get();
    let changed = app.borrow_mut().core.features.set(patch);
    if !changed {
        return;
    }
    let f = {
        let s = app.borrow();
        s.glass.island_features(&s.core.features)
    };
    (app.borrow().core.send)("features", f.clone());
    {
        let mut s = app.borrow_mut();
        s.core.update_ghost();
        s.core.update_visibility();
    }
    crate::after_change(app);
    crate::features_changed(app, &before);
}

/// (3.3.9) the tray's Card shape: the same pref the header button and Settings write.
pub fn set_card_shape(app: &Rc<RefCell<App>>, mode: &str) {
    let mut look = {
        let f = app.borrow().core.features.get();
        let raw = f.get("lookJson").and_then(Value::as_str).unwrap_or("{}");
        serde_json::from_str::<Value>(raw).ok().and_then(|v| v.as_object().cloned()).unwrap_or_default()
    };
    look.insert("mode".to_string(), json!(mode));
    set_features(app, &json!({ "lookJson": Value::Object(look).to_string() }));
}

pub fn notify_general(app: &Rc<RefCell<App>>) {
    let g = general_state(app);
    crate::prefs::send(app, "general", g);
}

/// Settings > Support: the page names a link, the app holds the addresses.
fn support_link(key: &str) -> Option<&'static str> {
    Some(match key {
        "kofi" => "https://ko-fi.com/binamer",
        "instapay" => "https://ipn.eg/S/binamerbm/instapay/38txJO",
        "github" => "https://github.com/ahmedgared/finish-island",
        "upstream" => "https://github.com/NOVA-TECH-KIT/nova-island",
        "facebook" => "https://www.facebook.com/nova4kit/",
        "telegram" => "https://t.me/nova4apps",
        "qrnova" => "https://github.com/NOVA-TECH-KIT/qr-nova/releases/latest",
        "qrnova-src" => "https://github.com/NOVA-TECH-KIT/qr-nova",
        "startupapps" => "ms-settings:startupapps",
        _ => return None,
    })
}

/// Runs `f` on a worker thread and answers invoke `id` with its result.
/// (3.3.40) What the island's own player can play: the audio and video files in the folder the user
/// picked, sorted by name, plus what state the folder is in so the page can say so plainly.
const MEDIA_EXT: &[&str] = &["mp3", "m4a", "aac", "wav", "flac", "ogg", "opus", "mp4", "m4v", "webm", "mkv", "mov"];

fn url_name(n: &str) -> String {
    let mut out = String::new();
    for b in n.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

pub fn music_list(app: &Rc<RefCell<App>>) -> Value {
    let folder = app.borrow().core.features.get()["musicFolder"].as_str().unwrap_or("").to_string();
    if folder.is_empty() {
        if let Ok(mut g) = nova_web::MEDIA_DIR.lock() {
            *g = None;
        }
        return json!({ "folder": "", "state": "none", "tracks": [] });
    }
    let dir = std::path::PathBuf::from(&folder);
    if !dir.is_dir() {
        if let Ok(mut g) = nova_web::MEDIA_DIR.lock() {
            *g = None;
        }
        return json!({ "folder": folder, "state": "missing", "tracks": [] });
    }
    if let Ok(mut g) = nova_web::MEDIA_DIR.lock() {
        *g = Some(dir.clone());
    }
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_file())
        .filter_map(|e| {
            let p = e.path();
            let ext = p.extension()?.to_str()?.to_ascii_lowercase();
            if !MEDIA_EXT.contains(&ext.as_str()) {
                return None;
            }
            Some(p.file_name()?.to_string_lossy().to_string())
        })
        .collect();
    names.sort_by_key(|n| n.to_lowercase());
    let tracks: Vec<Value> = names.iter().map(|n| json!({ "name": n, "url": format!("{}{}__media/{}", nova_web::ORIGIN, "", url_name(n)) })).collect();
    let state = if tracks.is_empty() { "empty" } else { "ok" };
    json!({ "folder": folder, "state": state, "tracks": tracks })
}

thread_local! {
    /// ids whose answer is coming from a worker thread (later()), so handle() must not answer them
    /// with the null it has at that moment.
    static DEFERRED: std::cell::RefCell<std::collections::HashSet<u64>> = std::cell::RefCell::new(std::collections::HashSet::new());
}

fn later(app: &Rc<RefCell<App>>, id: Option<u64>, f: impl FnOnce() -> Value + Send + 'static) {
    if let Some(id) = id {
        DEFERRED.with(|d| {
            d.borrow_mut().insert(id);
        });
    }
    let bus = app.borrow().bus.clone();
    std::thread::spawn(move || {
        let v = f();
        if let Some(id) = id {
            bus.resolve(id, v);
        }
    });
}

/// Settings-only channels (prefs/preload.js). None when the channel isn't one of them.
fn prefs_channel(app: &Rc<RefCell<App>>, channel: &str, args: &[Value], id: Option<u64>) -> Option<Option<Value>> {
    let arg0 = args.first().cloned().unwrap_or(Value::Null);
    let v = match channel {
        "features-get" => app.borrow().core.features.get(),
        "features-reset" => {
            let before = app.borrow().core.features.get();
            app.borrow_mut().core.features.reset();
            let f = {
                let s = app.borrow();
                s.glass.island_features(&s.core.features)
            };
            (app.borrow().core.send)("features", f);
            crate::after_change(app);
            crate::features_changed(app, &before);
            Value::Null
        }
        "general-get" => general_state(app),
        "general-set" => {
            let on = !matches!(args.get(1), None | Some(Value::Null) | Some(Value::Bool(false)));
            match arg0.as_str() {
                Some("shown") => {
                    let mut s = app.borrow_mut();
                    s.core.user_hidden = !on;
                    s.core.update_visibility();
                }
                Some("vertical") => app.borrow_mut().core.set_vertical(on),
                // (3.5.1) Settings › Island › Where it stands
                Some("side") => {
                    let side = args.get(1).and_then(Value::as_str).unwrap_or("right").to_owned();
                    app.borrow_mut().core.set_side(&side);
                }
                Some("startWithWindows") => crate::startup::set_start_with_windows(on),
                Some("resetPosition") => app.borrow_mut().core.reset_position(),
                _ => {}
            }
            notify_general(app);
            Value::Null
        }
        "prefs-window" => {
            match arg0.as_str() {
                Some("close") => crate::prefs::close(),
                Some("minimize") => crate::prefs::minimize(),
                _ => {}
            }
            Value::Null
        }
        "reminder-preview" => {
            (app.borrow().core.send)("reminder-now", Value::Null);
            Value::Null
        }
        // the system bridge lives inside the app now: it's running whenever the app is
        "bridge-status" => json!({ "state": "ok", "detail": "", "engine": "built-in" }),
        // (3.3.40) the island's own player: pick the folder, forget it, or list it
        "music-list" => music_list(app),
        "music-pick" => {
            match arg0.as_str() {
                Some("pick") => {
                    if let Some(p) = crate::files::pick(None, "Choose a folder to play", true, None) {
                        app.borrow_mut().core.features.set(&json!({ "musicFolder": p }));
                    }
                }
                Some("clear") => {
                    app.borrow_mut().core.features.set(&json!({ "musicFolder": "" }));
                }
                _ => {}
            }
            let v = music_list(app);
            (app.borrow().core.send)("music-list", v.clone());
            v
        }
        "open-log" => {
            if let Some(p) = nova_core::log::path().filter(|p| p.exists()) {
                crate::files::open(&p.to_string_lossy());
            }
            Value::Null
        }
        // Settings › Widgets: what there is, what's set, and changes (applied at once)
        "widgets-get" => crate::widgets::get_with_previews(),
        "widgets-do" => crate::widgets::act(&args.first().cloned().unwrap_or(Value::Null)),
        // Settings' update bar (1.8): what's waiting, and "Update now" (the island counts down,
        // as its own card does, then installs)
        // (3.3.33) what the waiting release says about itself, so Settings can show it
        "update-state" => {
            let a = app.borrow();
            json!({ "ready": a.updater.ready_version(), "notes": a.updater.ready_notes() })
        }
        // Settings › General › Check for updates (1.8.6): the answer comes as "update-check"
        "update-check" => {
            app.borrow().updater.check_now();
            Value::Null
        }
        // (3.3.33) Settings › Troubleshooting: is the glass live on this PC, and why not.
        // The theme decides whether a capture is even wanted, the switches say what stops it, and
        // the age of the last frame says whether the capture itself is working.
        "glass-state" => {
            let a = app.borrow();
            let f = a.core.features.get();
            let theme = f["theme"].as_str().unwrap_or("").to_string();
            let p = a.glass.perf(&a.core.features);
            let solid = nova_core::features::SOLID_THEMES.contains(&theme.as_str());
            json!({
                "theme": theme,
                "glassTheme": !solid && !theme.is_empty() && theme != "custom",
                "blur": !p.no_blur,
                "frozen": p.glass_freeze,
                "saver": a.glass.saver_on,
                "recording": a.glass.recording,
                "captureAgeMs": a.glass.last_at.map(|t| t.elapsed().as_millis() as u64),
                "hasFrame": a.glass.last.is_some(),
            })
        }
        // (3.3.33) the one link Settings may open from a release note: this fork's own releases,
        // so a note can never send the window anywhere else
        "open-url" => {
            if let Some(u) = args.first().and_then(|v| v.as_str()) {
                // (3.3.83) the subscription page is the one other address Settings may open: it is
                // where the receipt is sent, and the Pro screen links to it
                if u.starts_with("https://github.com/ahmedgared/finish-island/")
                    || u.starts_with("https://finish-island-accounts.finish-island.workers.dev/")
                {
                    crate::files::open(u);
                }
            }
            Value::Null
        }
        "update-now" => {
            if let Some(p) = app.borrow().page.clone() {
                p.event("update-now", Value::Null);
            }
            Value::Null
        }
        "copy-report" => {
            let report = crate::report(app);
            app.borrow().system.write_quiet(&report);
            json!(true)
        }
        "open-support" => {
            if let Some(url) = arg0.as_str().and_then(support_link) {
                crate::bus::open_external(url);
            }
            Value::Null
        }
        "dl-folder-add" => {
            let hwnd = app.borrow().prefs.as_ref().map(|p| p.hwnd);
            match crate::files::pick(hwnd, "Add a download folder", true, None) {
                Some(p) => app.borrow().downloads.add_folder(&p),
                None => app.borrow().downloads.folder_list(),
            }
        }
        // (1.8.7) the adhan's sound (adhan.rs): which file, choose one, back to Nova's own
        "adhan-get" => crate::adhan::info(),
        "adhan-pick" => {
            let hwnd = app.borrow().prefs.as_ref().map(|p| p.hwnd);
            let fajr = arg0 == "fajr";
            let r = match crate::files::pick(hwnd, if fajr { "Choose the Fajr adhan" } else { "Choose the adhan" }, false, Some(("Audio", "*.mp3;*.m4a;*.ogg;*.opus;*.wav;*.aac"))) {
                Some(p) => crate::adhan::set_file(fajr, &p),
                None => json!({ "cancel": true }),
            };
            if r.get("ok").is_some() {
                if let Some(p) = app.borrow().page.clone() {
                    p.event("adhan-file", Value::Null);
                }
            }
            r
        }
        "adhan-reset" => {
            crate::adhan::reset(arg0 == "fajr");
            if let Some(p) = app.borrow().page.clone() {
                p.event("adhan-file", Value::Null);
            }
            crate::adhan::info()
        }
        // (3.3.13) the muezzin picker (adhan.rs): fetch a licensed recording once, then use it
        "adhan-muezzin-fetch" => {
            let rec = arg0.as_str().unwrap_or("").to_string();
            let have = crate::adhan::info()["cached"].as_array().map(|a| a.iter().any(|v| v.as_str() == Some(rec.as_str()))).unwrap_or(false);
            if rec.is_empty() {
                return Some(Some(json!({ "error": "unknown" })));
            }
            if have {
                return Some(Some(json!({ "ok": true, "cached": true })));
            }
            later(app, id, move || crate::adhan::fetch(&rec));
            return Some(None);
        }
        "adhan-muezzin-use" => {
            let fajr = arg0 == "fajr";
            let rec = args.get(1).and_then(Value::as_str).unwrap_or("").to_string();
            let mut v = crate::adhan::use_muezzin(fajr, &rec);
            if v.get("ok").is_some() {
                if let Some(p) = app.borrow().page.clone() {
                    p.event("adhan-file", Value::Null);
                }
            }
            if let Value::Object(m) = &mut v {
                m.insert("info".into(), crate::adhan::info());
            }
            v
        }
        "adhan-muezzin-source" => {
            if let Some(u) = crate::adhan::source(arg0.as_str().unwrap_or("")) {
                crate::bus::open_web_link(&u);
            }
            Value::Null
        }
        // (3.3.95) a plugin from a file: the app says what the file declares and installs nothing
        // until the user answers. An imported bundle is saved off and stays off.
        "plugin-install-file" => {
            let hwnd = app.borrow().prefs.as_ref().map(|p| p.hwnd);
            // (3.3.102) the types a plugin really arrives as: a signed .nvp bundle, or a .zip package
            // (the way people share them). A single "*.nvp" entry greyed a zip out entirely.
            match crate::files::pick_multi(
                hwnd,
                "Install a plugin",
                false,
                &[("Finish Island plugin (*.nvp)", "*.nvp"), ("Plugin package (*.zip)", "*.zip"), ("Theme file (*.css)", "*.css")],
            ) {
                Some(p) => app.borrow().plugins.inspect_file(&p),
                None => json!({ "ok": false, "cancel": true }),
            }
        }
        "plugin-install-yes" => {
            let f = arg0.get("file").and_then(Value::as_str).unwrap_or("").to_string();
            app.borrow().plugins.install_imported(&f)
        }
        _ => return None,
    };
    let _ = id;
    Some(Some(v))
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default()
}

pub fn handle(app: &Rc<RefCell<App>>, msg: Msg, src: Src) {
    let (kind, channel, args, id) = match msg {
        Msg::Send { channel, args } => ("send", channel, args, None),
        Msg::Invoke { id, channel, args } => ("invoke", channel, args, Some(id * SRC_SLOTS + src as u64)),
    };
    if src == Src::Radio {
        if let (Some(v), Some(id)) = (crate::radio::channel(app, &channel, &args), id) {
            answer(app, id, v);
        }
        return;
    }
    if src == Src::Mini {
        crate::mini::channel(app, &channel, &args);
        return;
    }
    if src == Src::Tasks {
        if let Some(v) = crate::tasks::channel(app, &channel, &args) {
            if let Some(id) = id {
                answer(app, id, v);
            }
        }
        return;
    }
    // (3.6.8) the dock is out of the product: its channels are not answered any more
    if let (Src::Prefs, Some(id)) = (src, id) {
        RECORD.with(|r| {
            if let Some((pending, _)) = r.borrow_mut().as_mut() {
                pending.insert(id, channel.clone());
            }
        });
    }
    if src == Src::Prefs {
        if let Some(Some(v)) = prefs_channel(app, &channel, &args, id) {
            if let Some(id) = id {
                answer(app, id, v);
            }
            return;
        }
    }
    let arg0 = args.first().cloned().unwrap_or(Value::Null);
    let hwnd = app.borrow().core.win.hwnd;
    let mut handled = true;
    let reply: Value = match channel.as_str() {
        // (3.3.40) the island's own player asks what it can play, and can pick a folder too
        "music-list" => music_list(app),
        "music-pick" => {
            match arg0.as_str() {
                Some("pick") => {
                    if let Some(p) = crate::files::pick(Some(hwnd), "Choose a folder to play", true, None) {
                        app.borrow_mut().core.features.set(&json!({ "musicFolder": p }));
                    }
                }
                Some("clear") => {
                    app.borrow_mut().core.features.set(&json!({ "musicFolder": "" }));
                }
                _ => {}
            }
            let v = music_list(app);
            (app.borrow().core.send)("music-list", v.clone());
            v
        }
        "drag-start" => {
            if app.borrow_mut().core.drag_start() {
                crate::drag_timer(hwnd, true);
            }
            Value::Null
        }
        "drag-end" => {
            crate::drag_timer(hwnd, false);
            app.borrow_mut().core.drag_end();
            // refresh the glass for the new spot right away
            crate::capture_now(app);
            Value::Null
        }
        "island-rect" => {
            let r = Rect { x: arg0["x"].as_f64().unwrap_or(0.0), y: arg0["y"].as_f64().unwrap_or(0.0), width: arg0["width"].as_f64().unwrap_or(0.0), height: arg0["height"].as_f64().unwrap_or(0.0) };
            let old = app.borrow().core.island_rect;
            app.borrow_mut().core.set_island_rect(r);
            if r.width != old.width || r.height != old.height {
                app.borrow_mut().glass.shape_changed();
                crate::schedule_capture(hwnd, 120);
            }
            Value::Null
        }
        "focus-input" => {
            let on = arg0.as_bool().unwrap_or(false);
            app.borrow_mut().core.focus_input(on);
            // the window has focus now; the page inside it (WebView2's own window) needs it too, or
            // the typing never reaches the search box
            if on {
                if let Some(p) = app.borrow().page.clone() {
                    unsafe {
                        let _ = p.controller.MoveFocus(webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC);
                    }
                }
            }
            Value::Null
        }
        "clickable" => {
            app.borrow_mut().core.set_clickable(arg0.as_bool().unwrap_or(false));
            Value::Null
        }
        "pinned" => {
            app.borrow_mut().core.set_pinned(arg0.as_bool().unwrap_or(false));
            Value::Null
        }
        "context-menu" => {
            crate::menu(hwnd);
            Value::Null
        }
        "media-cmd" => {
            if let Some(c) = arg0.as_str().filter(|c| media_cmd_ok(c)) {
                let _ = app.borrow().sys.send(c.to_string());
            }
            Value::Null
        }
        // (3.4.0) the island's mode, so the dock can step out of the way while the island is open
        "island-mode" => {
            // (3.6.8) nothing follows the island's mode for a dock any more
            Value::Null
        }
        "island-features" => {
            let s = app.borrow();
            s.glass.island_features(&s.core.features)
        }
        "features-set" => {
            set_features(app, &arg0);
            Value::Null
        }
        "system-snapshot" => app.borrow().system.snapshot(),
        // the reminder card's copy button (1.8.6): its text to the clipboard, kept out of
        // Nova's own clipboard history
        // (1.8.7) a verse / dhikr / du'a card for the taskbar strip (the strip is on)
        "strip-card" => {
            crate::taskbar::card(&arg0);
            Value::Null
        }
        "copy-text" => {
            if let Some(t) = args.first().and_then(Value::as_str).filter(|t| !t.is_empty() && t.len() < 20_000) {
                app.borrow().system.write_quiet(t);
            }
            Value::Null
        }
        "clip-copy" => {
            if let Some(i) = arg0.as_u64() {
                app.borrow().system.copy_clip(i as usize);
            }
            Value::Null
        }
        "clip-clear" => {
            app.borrow().system.clear_clips();
            Value::Null
        }
        // clipboard (1.8.3): the whole text of a clip, and pinning one
        "clip-full" => arg0.as_u64().map(|i| app.borrow().system.clip_full(i as usize)).unwrap_or(Value::Null),
        "clip-pin" => {
            if let Some(i) = arg0.as_u64() {
                let on = args.get(1).and_then(Value::as_bool).unwrap_or(true);
                app.borrow().system.pin_clip(i as usize, on);
            }
            Value::Null
        }
        // smart clipboard: act on what the app itself recognised, never on data from the page
        "clip-action" => {
            let s = app.borrow().system.last_smart();
            if let Some(s) = s {
                match (s["type"].as_str(), arg0.as_str()) {
                    (Some("url"), Some("open")) => crate::bus::open_web_link(s["url"].as_str().unwrap_or("")),
                    (Some("math"), Some("copy")) => app.borrow().system.write_quiet(s["result"].as_str().unwrap_or("")),
                    // to IDM Nova (video sites as media); if it doesn't take it, open the link
                    (Some("url"), Some("download")) => {
                        let dl = app.borrow().downloads.clone();
                        let (url, host) = (s["url"].as_str().unwrap_or("").to_string(), s["host"].as_str().unwrap_or("").to_lowercase());
                        const VIDEO_HOSTS: &[&str] = &["youtube.com", "youtu.be", "instagram.com", "tiktok.com", "x.com", "twitter.com", "facebook.com", "fb.watch", "vimeo.com", "reddit.com", "soundcloud.com", "dailymotion.com"];
                        let media = VIDEO_HOSTS.iter().any(|h| host == *h || host.ends_with(&format!(".{h}")));
                        std::thread::spawn(move || {
                            if dl.add_url(&url, media).is_err() {
                                crate::bus::open_web_link(&url);
                            }
                        });
                    }
                    _ => {}
                }
            }
            Value::Null
        }
        // (3.6.9) a station's playable address, redirects resolved on a worker thread
        "radio-resolve" => {
            let u = arg0.as_str().unwrap_or("").to_string();
            later(app, id, move || json!(crate::radio::resolve(&u)));
            return;
        }
        // (3.6.17) the loopback port the page plays stations through; the app fetches the stream
        "radio-proxy" => json!(crate::radio::proxy_port()),
        // (3.6.23) the native player's commands come from the island page, so they are answered
        // here: in 3.6.21/22 they sat in the radio window's channel table, which the island
        // never reaches - the command vanished, nothing was logged, and the page waited forever
        "radio-native-play" => {
            let url = arg0["url"].as_str().unwrap_or("").to_string();
            let volume = arg0["volume"].as_f64().unwrap_or(0.8) as f32;
            if url.is_empty() {
                json!({ "ok": false, "error": "مفيش محطة" })
            } else {
                crate::sound::play(&url, volume)
            }
        }
        "radio-native-stop" => {
            crate::sound::stop();
            Value::Null
        }
        "radio-native-volume" => {
            crate::sound::set_volume(arg0.as_f64().unwrap_or(0.8) as f32);
            Value::Null
        }
        "radio-native-state" => crate::sound::state(),
        "prayer-snapshot" => app.borrow().prayer.snapshot(),
        "net-get" => app.borrow().network.snapshot(),
        // --- apps (icons are made on a worker thread) ---
        "apps-list" => {
            let a = app.borrow().apps.clone();
            later(app, id, move || a.list());
            return;
        }
        "apps-all" => {
            let a = app.borrow().apps.clone();
            later(app, id, move || a.all());
            return;
        }
        "apps-running" => {
            let a = app.borrow().apps.clone();
            later(app, id, move || a.running());
            return;
        }
        "apps-add" | "apps-remove" | "apps-reorder" => {
            let a = app.borrow().apps.clone();
            let ch = channel.clone();
            std::thread::spawn(move || match ch.as_str() {
                "apps-add" => a.add(arg0.as_str().unwrap_or("")),
                "apps-remove" => a.remove(arg0.as_str().unwrap_or("")),
                _ => a.reorder(&arg0),
            });
            Value::Null
        }
        // (3.6.0) the dock's preview popup: the app's windows with a picture of each, then the one
        // window picked (or all of them put down). Drawing a window takes as long as it takes, so
        // both go on a worker and the answer comes back on the page's own id.
        "apps-windows" => {
            let a = app.borrow().apps.clone();
            let app_id = arg0.as_str().unwrap_or("").to_string();
            later(app, id, move || a.windows(&app_id));
            return;
        }
        "apps-window" => {
            let a = app.borrow().apps.clone();
            let app_id = arg0.as_str().unwrap_or("").to_string();
            let h = args.get(1).and_then(Value::as_i64).unwrap_or(0);
            let act = args.get(2).and_then(Value::as_str).unwrap_or("focus").to_string();
            std::thread::spawn(move || {
                a.window_action(&app_id, h as isize, &act);
            });
            Value::Null
        }
        "apps-launch" => {
            let a = app.borrow().apps.clone();
            let fresh = args.get(1).and_then(Value::as_bool).unwrap_or(false);
            std::thread::spawn(move || a.launch(arg0.as_str().unwrap_or(""), fresh));
            Value::Null
        }
        // --- news ---
        "news-shown" | "news-dismiss" | "news-open" | "news-read" => {
            let n = app.borrow().news.clone();
            let id = arg0.as_str().unwrap_or("").to_string();
            match channel.as_str() {
                "news-shown" => n.shown(&id),
                "news-dismiss" => n.dismiss(&id),
                "news-read" => n.mark_read(&strings(&arg0)),
                _ => {
                    n.mark_read(&[id.clone()]);
                    crate::open_nova_link(&n.link_of(&id));
                }
            }
            Value::Null
        }
        // --- calendar ---
        "cal-get" => app.borrow().calendar.snapshot(),
        "cal-set" => app.borrow().calendar.set_url(arg0.as_str().unwrap_or("")),
        "open-meeting" => {
            let l = arg0.as_str().unwrap_or("");
            if nova_services::calendar::service::is_join_link(l) {
                crate::bus::open_external(l);
            }
            Value::Null
        }
        // --- plugins (the island's own controls; the Settings page comes with step 7) ---
        "plugins-active" => app.borrow().plugins.active(),
        "plugins-list" => {
            let p = app.borrow().plugins.clone();
            later(app, id, move || {
                p.refresh(false);
                p.list()
            });
            return;
        }
        "plugin-install" => {
            let p = app.borrow().plugins.clone();
            let pid = arg0.as_str().unwrap_or("").to_string();
            later(app, id, move || Value::Bool(p.install(&pid)));
            return;
        }
        "plugin-remove" => {
            app.borrow().plugins.remove(arg0.as_str().unwrap_or(""));
            Value::Null
        }
        "plugin-enable" => {
            app.borrow().plugins.set_enabled(arg0.as_str().unwrap_or(""), args.get(1).and_then(Value::as_bool).unwrap_or(false));
            Value::Null
        }
        "plugin-setting" => {
            let (key, value) = (args.get(1).and_then(Value::as_str).unwrap_or("").to_string(), args.get(2).cloned().unwrap_or(Value::Null));
            app.borrow().plugins.set_setting(arg0.as_str().unwrap_or(""), &key, &value);
            Value::Null
        }
        // --- downloads ---
        "dl-snapshot" => {
            let d = app.borrow().downloads.clone();
            later(app, id, move || d.snapshot());
            return;
        }
        "dl-control" => {
            let d = app.borrow().downloads.clone();
            let action = args.get(1).and_then(Value::as_str).unwrap_or("").to_string();
            std::thread::spawn(move || d.control(arg0.as_str().unwrap_or(""), &action));
            Value::Null
        }
        "dl-folders" => app.borrow().downloads.folder_list(),
        "dl-folder-remove" => app.borrow().downloads.remove_folder(arg0.as_str().unwrap_or("")),
        "shot-to-shelf" => {
            app.borrow().shots.to_shelf(0.0);
            Value::Null
        }
        // --- shelf ---
        "shelf-list" => {
            let s = app.borrow().shelf.clone();
            later(app, id, move || s.list());
            return;
        }
        "shelf-add" => {
            let s = app.borrow().shelf.clone();
            let paths = strings(&arg0);
            std::thread::spawn(move || s.add(&paths, 0.0));
            Value::Null
        }
        "shelf-remove" => {
            app.borrow().shelf.remove(arg0.as_str().unwrap_or(""));
            Value::Null
        }
        "shelf-clear" => {
            app.borrow().shelf.clear();
            Value::Null
        }
        "shelf-open" | "shelf-reveal" | "shelf-drag" => {
            let p = arg0.as_str().unwrap_or("").to_string();
            if app.borrow().shelf.has(&p) {
                match channel.as_str() {
                    "shelf-open" => crate::files::open(&p),
                    "shelf-reveal" => crate::files::reveal(&p),
                    _ => crate::files::drag_out(hwnd, &p),
                }
            }
            Value::Null
        }
        // (3.3.26) accounts and plans: the page names a path on the accounts service, the answer
        // comes back whole (accounts.rs). No decision is made here; the service decides.
        "acct-call" => {
            let req = arg0.clone();
            let base = app.borrow().core.features.get()["acctBase"].as_str().unwrap_or("").to_string();
            let path0 = req.get("path").and_then(|v| v.as_str()).unwrap_or("").to_string();
            // (3.3.90) a theme stylesheet is fetched here, saved to the app's own folder, and the
            // pages link https://nova.island/__theme.css. The answer used to come back through the
            // page bridge as one string and the bridge caps an answer at 64 KB: the CR7 pack (6.5 MB)
            // and even the shop's preview sheet (73 KB) came back as "answer too big", so every card
            // looked the same and no theme applied. Only the small "applied" answer crosses now.
            if path0.starts_with("/api/theme-css") {
                let bus = app.borrow().bus.clone();
                let file = app.borrow().core.store.file("theme.css");
                if let Some(id) = id {
                    DEFERRED.with(|d| {
                        d.borrow_mut().insert(id);
                    });
                }
                std::thread::spawn(move || {
                    let token = req.get("token").and_then(|v| v.as_str()).unwrap_or("");
                    let r = nova_services::accounts::css_via(&base, &path0, token);
                    let ok = r["status"].as_u64() == Some(200);
                    let css = match r["css"].as_str() {
                        Some(c) if ok => c.to_string(),
                        _ => {
                            if let Some(id) = id {
                                bus.resolve(id, r);
                            }
                            return;
                        }
                    };
                    let bytes = css.len();
                    if std::fs::write(&file, &css).is_err() {
                        if let Some(id) = id {
                            bus.resolve(id, json!({ "status": 0, "error": "could not save the theme" }));
                        }
                        return;
                    }
                    let name = path0.split("id=").nth(1).unwrap_or("").split('&').next().unwrap_or("").to_string();
                    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
                    let url = format!("{THEME_URL}?v={stamp}");
                    let host = r["host"].clone();
                    bus.ui(move |a| {
                        nova_web::set_theme_file(Some(file));
                        set_features(a, &json!({
                            "userTheme": name,
                            "userThemeUrl": url,
                            "userThemeCss": "",
                            "theme": "custom"
                        }));
                    });
                    if let Some(id) = id {
                        bus.resolve(id, json!({ "status": 200, "applied": true, "bytes": bytes, "host": host }));
                    }
                });
                Value::Null
            } else {
            later(app, id, move || {
                let path = req.get("path").and_then(|v| v.as_str()).unwrap_or("");
                let token = req.get("token").and_then(|v| v.as_str()).unwrap_or("");
                let body = req.get("body").filter(|v| !v.is_null()).cloned();
                // (3.3.46) the user's own address wins when the setting holds one, and the answer
                // says which host served it (or which ones failed and how)
                nova_services::accounts::call_via(&base, path, body, token)
            });
            Value::Null
            }
        }
        // (3.3.50) the theme-tinted taskbar: read what Windows has, apply the theme's colour, or
        // put everything back. The page decides the colour; this only writes it.
        "taskbar-theme" => {
            let action = arg0.get("action").and_then(|v| v.as_str()).unwrap_or("get");
            match action {
                "restore" => json!({ "ok": nova_sys::taskbar_theme::restore() }),
                "set" => {
                    // (3.3.100) the light/dark sense is the colour's own luminance, computed in
                    // taskbar_theme: the page's guess was what made a dark theme paint a light bar
                    let transparency = arg0.get("transparency").and_then(|v| v.as_bool()).unwrap_or(true);
                    let hex = arg0.get("color").and_then(|v| v.as_str()).unwrap_or("#22232b");
                    let h = hex.trim_start_matches('#');
                    let n = u32::from_str_radix(if h.len() >= 6 { &h[..6] } else { "22232b" }, 16).unwrap_or(0x22232b);
                    let rgb = (((n >> 16) & 0xff) as u8, ((n >> 8) & 0xff) as u8, (n & 0xff) as u8);
                    nova_sys::taskbar_theme::apply(transparency, rgb)
                }
                _ => nova_sys::taskbar_theme::current(),
            }
        }
        // (3.3.51) Windows notifications, mirrored. Access is asked once, then read-only lists.
        "notif-access" => {
            let ask = arg0.get("ask").and_then(|v| v.as_bool()).unwrap_or(false);
            later(app, id, move || nova_sys::notif::access(ask));
            Value::Null
        }
        "notif-list" => {
            later(app, id, || json!({ "items": nova_sys::notif::list() }));
            Value::Null
        }
        "notif-dismiss" => {
            let nid = arg0.get("id").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
            later(app, id, move || json!({ "ok": nova_sys::notif::dismiss(nid) }));
            Value::Null
        }
        "notif-clear" => {
            later(app, id, || json!({ "ok": nova_sys::notif::clear_all() }));
            Value::Null
        }
        "notif-open" => {
            let app_id = arg0.get("appId").and_then(|v| v.as_str()).unwrap_or("").to_string();
            later(app, id, move || json!({ "ok": nova_sys::notif::open(&app_id) }));
            Value::Null
        }
        // (3.3.50) the per-app mixer: the sessions on the default speaker, and the device's own
        // volume. Setting is immediate - a slider is the action, there is no confirm step.
        "mixer-list" => {
            later(app, id, || {
                let apps = nova_sys::mixer::list();
                json!({ "device": nova_sys::mixer::device(), "apps": apps })
            });
            Value::Null
        }
        "mixer-set" => {
            let pid = arg0.get("pid").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
            let volume = arg0.get("volume").and_then(|v| v.as_f64()).map(|v| v as f32);
            let mute = arg0.get("mute").and_then(|v| v.as_bool());
            let ok = if pid == 0 {
                nova_sys::mixer::set_device(volume, mute)
            } else {
                nova_sys::mixer::set_app(pid, volume, mute)
            };
            json!({ "ok": ok })
        }
        // (3.3.48) Settings > Themes: what actually happens on the network, as text he can copy
        "net-diag" => {
            later(app, id, nova_services::diag::run);
            Value::Null
        }
        // (3.3.26) Settings > Themes: a theme from a file the user picked (theme_import.rs)
        "theme-import" => {
            let hwnd = app.borrow().prefs.as_ref().map(|p| p.hwnd);
            match crate::files::pick(hwnd, "اختار ملف الثيم (.css)", false, Some(("Theme file", "*.css"))) {
                Some(p) => match crate::theme_import::read(&p) {
                    Ok((css, name)) => {
                        // (3.3.90) the same route as a theme from the service: the sheet is saved
                        // and linked, so a pack of any size the import allows can paint. A small one
                        // keeps its css in the settings as well, which the import page previews.
                        let file = app.borrow().core.store.file("theme.css");
                        let saved = std::fs::write(&file, &css).is_ok();
                        if saved {
                            nova_web::set_theme_file(Some(file));
                        }
                        let inline = if saved && css.len() > 512 * 1024 { String::new() } else { css };
                        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
                        let url = if saved { format!("{THEME_URL}?v={stamp}") } else { String::new() };
                        set_features(app, &json!({ "userTheme": name, "userThemeCss": inline, "userThemeUrl": url, "theme": "custom" }));
                        json!({ "ok": true, "name": name })
                    }
                    Err(e) => json!({ "error": e }),
                },
                None => json!({ "cancel": true }),
            }
        }
        "theme-clear" => {
            nova_web::set_theme_file(None);
            set_features(app, &json!({ "userTheme": "", "userThemeCss": "", "userThemeUrl": "", "theme": "madar" }));
            json!({ "ok": true })
        }
        "loc-get" => app.borrow().system.location_info(),
        "loc-set" => {
            let system = app.borrow().system.clone();
            std::thread::spawn(move || system.set_location(&arg0));
            Value::Null
        }
        "loc-search" => {
            // answered later from a worker thread (a network call)
            let (system, bus) = (app.borrow().system.clone(), app.borrow().bus.clone());
            if let Some(id) = id {
                let q = arg0.as_str().unwrap_or("").to_string();
                std::thread::spawn(move || bus.resolve(id, system.search_city(&q).unwrap_or(Value::Null)));
            }
            return;
        }
        // pop a YouTube video out of the browser: pause the tab, find its address, play it here
        "mini-open" => {
            let app_id = arg0["app"].as_str().unwrap_or("").to_string();
            let proc = crate::mini::browser_proc(&app_id);
            let Some(proc) = proc.filter(|_| crate::mini::app_id_ok(&app_id)) else {
                if let Some(id) = id {
                    answer(app, id, json!({ "ok": false, "error": "not-browser" }));
                }
                return;
            };
            let pos = arg0["pos"].as_f64().filter(|p| p.is_finite()).unwrap_or(0.0).max(0.0);
            let was_playing = match &arg0["playing"] {
                Value::Null => false,
                Value::Bool(b) => *b,
                Value::Number(n) => n.as_f64().is_some_and(|n| n != 0.0),
                Value::String(s) => !s.is_empty(),
                _ => true,
            };
            let title = match &arg0["title"] {
                Value::Null => String::new(),
                Value::String(s) => s.clone(),
                v => v.to_string(),
            };
            // pause first so the tab stops exactly where the mini player will pick up
            let sys = app.borrow().sys.clone();
            let _ = sys.send(format!("pauseapp {app_id}"));
            let bus = app.borrow().bus.clone();
            std::thread::spawn(move || {
                let short: String = title.chars().take(200).collect();
                let r: Value = serde_json::from_str(&nova_sys::yturl::yt_url(proc, &short)).unwrap_or_default();
                let reply = match crate::mini::youtube_id(r["url"].as_str().unwrap_or("")) {
                    None => {
                        if was_playing {
                            let _ = sys.send(format!("playapp {app_id}"));
                        }
                        json!({ "ok": false, "error": "no-url" })
                    }
                    Some(vid) => {
                        let s = crate::mini::Session { id: vid, t: pos, app_id, title };
                        bus.ui(move |a| crate::mini::open(a, s));
                        json!({ "ok": true })
                    }
                };
                if let Some(id) = id {
                    bus.resolve(id, reply);
                }
            });
            return;
        }
        // "Update ready · Restart": the installer runs silently and opens the app again
        "update-install" => {
            if app.borrow().updater.install() {
                unsafe {
                    let _ = windows::Win32::UI::WindowsAndMessaging::DestroyWindow(hwnd);
                }
            }
            Value::Null
        }
        // Quran Radio (1.8): its window, and the island's state for it
        "radio-open" => {
            crate::prefs::open_kind(crate::prefs::Kind::Radio, None);
            Value::Null
        }
        // Tasks (1.8.3): the island's list, finishing one, a reminder snoozed, the window
        // Bluetooth (3.3.18): what is connected and what is only paired, read from Windows.
        // (3.3.19) on a worker: PowerShell takes a second or more, and the window cannot repaint
        // while this thread waits, which is what made tapping the tab look like a freeze.
        "bt-list" => {
            later(app, id, crate::bluetooth::list);
            return;
        }
        // a short scan for devices that are discoverable right now (unpaired Bluetooth devices)
        "bt-scan" => {
            let secs = arg0.as_u64().unwrap_or(crate::btscan::DEFAULT_SECONDS);
            later(app, id, move || crate::btscan::scan(secs));
            return;
        }
        // the radio itself, in this process: the permission Windows hands out belongs to the app
        "bt-radio" => {
            later(app, id, crate::btradio::snapshot);
            return;
        }
        "bt-set" => {
            let on = arg0.as_bool().unwrap_or(false);
            later(app, id, move || crate::btradio::set(on));
            return;
        }
        "bt-open" => {
            // ShellExecute can stall while Windows starts the Settings app: not on the window thread
            later(app, id, || {
                crate::bus::open_external("ms-settings:bluetooth");
                Value::Null
            });
            return;
        }
        "tasks-list" => app.borrow().tasks.list(),
        "tasks-done" => {
            if let Some(id) = arg0.as_str() {
                let done = args.get(1).and_then(Value::as_bool).unwrap_or(true);
                app.borrow().tasks.update(id, &json!({ "done": done }));
            }
            Value::Null
        }
        "tasks-snooze" => {
            if let (Some(id), Some(m)) = (arg0.as_str(), args.get(1).and_then(Value::as_i64)) {
                app.borrow().tasks.snooze(id, m);
            }
            Value::Null
        }
        "tasks-open" => {
            if crate::tasks::active(app) {
                crate::prefs::open_kind(crate::prefs::Kind::Tasks, None);
            }
            Value::Null
        }
        "radio-now" => {
            crate::radio::now(app, arg0.clone());
            Value::Null
        }
        "radio-suwar" => crate::radio::suwar(),
        // another app's notification on the island: open that app
        "app-notify-open" => {
            if let Some(id) = arg0.as_u64().and_then(|i| u32::try_from(i).ok()) {
                let n = app.borrow().app_notify.clone();
                std::thread::spawn(move || n.open(id));
            }
            Value::Null
        }
        "open-settings" => {
            crate::prefs::open(None);
            Value::Null
        }
        "island-ready" => {
            nova_core::log::info("island ready");
            crate::set_page_alive(true);
            app.borrow_mut().core.relayout();
            Value::Null
        }
        _ => {
            handled = false;
            Value::Null
        }
    };
    if !handled {
        SEEN.with(|s| *s.borrow_mut().entry(format!("{kind}:{channel}")).or_default() += 1);
    }
    if let Some(id) = id {
        let deferred = DEFERRED.with(|d| d.borrow_mut().remove(&id));
        if !deferred {
            answer(app, id, reply);
        }
    }
}

/// The channels the page used that aren't ported yet (printed on exit).
pub fn print_summary() {
    SEEN.with(|s| println!("not ported yet: {}", serde_json::to_string(&*s.borrow()).unwrap_or_default()));
}
