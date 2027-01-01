//! Settings: the FI prefs page (prefs/index.html, prefs/preload.js) in a process of its own
//! that is there only while the window is open. So the island never holds a browser, and
//! closing gives it all back. (3.6.52) Every channel the page sends is answered here: the
//! Notchy-era ones (features/general/cal/widgets/adhan/loc/matches/team) and Finish Island's
//! own (accounts, plugins, theme import, download folders, notifications access, network
//! diagnostic, taskbar theme, support links, updates) through the same nova-services the
//! WebView2 build used. A channel nobody handles answers null and is logged — it never
//! crashes the page.
use std::{cell::RefCell, path::PathBuf, rc::Rc, sync::{mpsc::{channel, Sender}, Arc, Mutex}};

use nova_core::{features::Features, settings::Store};
use nova_render::desktop;
use nova_services::{calendar::service::Calendar, ctx::Ctx, downloads::Downloads, plugins::Plugins, system::System};
use nova_web::{Bridge, Msg, Page};
use serde_json::{json, Value};
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use windows::{
    core::{w, Interface, HSTRING, PCWSTR, PWSTR},
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::{Com::CoTaskMemFree, LibraryLoader::GetModuleHandleW},
        UI::{HiDpi::*, Shell::ShellExecuteW, WindowsAndMessaging::*},
    },
};

use crate::{matches::{self, Follow}, names};

pub const CLASS: PCWSTR = w!("FinishIslandSettings");
/// To the island: 0 read the settings again, 1 show a reminder now, 2 show it, 3 hide it, 4 back to its own place, 5 on the side, 6 off it, 7 the widgets changed, 8 open Settings, 9 update now.
pub const TELL: u32 = WM_APP + 4;
const ANSWER: u32 = WM_APP + 1;
/// From the island: a widget was taken off with its own menu.
pub const WIDGETS: u32 = WM_APP + 2;
/// An answer that no question waits for: the calendar's news.
const CALENDAR: u64 = u64::MAX;
/// And a service event for the page (plugins-list, plugin-progress, update, update-check…).
const EVENT: u64 = u64::MAX - 10;
/// The switches the island follows; the page's others are left out until it does.
const CAN: &str = "['browserLine','hideFullscreen','mediaPill','trackPeek','netToasts','slowNetToast','smartClipboard','prayerAlerts','autoUpdate','aiStatus','gameStats','asrHanafi','reminders','remindAyah','remindDhikr','remindDua','quietHours','hudVolume','hudBrightness','battery','kbdToast','capsToast','screenshotToast','privacyDots','clipboardHistory','appNotify','notifyCount','notifyTab','slideStats','slidePrayer','slideClock','tabMedia','tabPrayer','tabTimer','tabSystem','tabApps','tabPro','tabTools','noBlur','clickOnly','novaEyes','theme','closedTheme','adhanSound','meetings','autoLocation']";

thread_local! {
    static PAGE: RefCell<Option<Rc<Page>>> = const { RefCell::new(None) };
}

/// Settings > Support: the page names a link, the app holds the addresses (router.rs, exact).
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

/// bus.rs open_external, exact: https or a Windows Settings page, nothing else.
fn open_external(url: &str) {
    let ok = url.to_ascii_lowercase().starts_with("https://") || url.starts_with("ms-settings:");
    if !ok {
        return;
    }
    unsafe {
        ShellExecuteW(None, &HSTRING::from("open"), &HSTRING::from(url), None, None, SW_SHOWNORMAL);
    }
}

struct Settings {
    hwnd: HWND,
    island: HWND,
    dir: PathBuf,
    features: Features,
    /// the features the services in this process read; kept in step on every change
    shared: Arc<Mutex<Value>>,
    place: Arc<System>,
    calendar: Arc<Calendar>,
    plugins: Arc<Plugins>,
    downloads: Arc<Downloads>,
    later: Sender<(u64, Value)>,
}

impl Settings {
    fn tell(&self, what: usize) {
        unsafe {
            let _ = PostMessageW(Some(self.island), TELL, WPARAM(what), LPARAM(0));
        }
    }
    fn changed(&self) {
        *self.shared.lock().unwrap() = self.features.get();
        self.tell(0);
        say("features", self.features.get());
    }
    /// A features patch from here (theme import/clear, music folder): reload first, so what
    /// the island changed meanwhile is never written over.
    fn set_features(&mut self, patch: &Value) {
        self.features = Features::load(Store::new(self.dir.clone()));
        if self.features.set(patch) {
            self.changed();
        }
    }
    /// Answers the page when `f` is done, on a thread of its own.
    fn later(&self, id: Option<u64>, f: impl FnOnce() -> Value + Send + 'static) {
        let (later, hwnd) = (self.later.clone(), self.hwnd.0 as isize);
        std::thread::spawn(move || {
            let _ = later.send((id.unwrap_or(0), f()));
            let _ = unsafe { PostMessageW(Some(HWND(hwnd as *mut _)), ANSWER, WPARAM(0), LPARAM(0)) };
        });
    }
    /// The island's own player: the audio/video files in the folder the user picked
    /// (router.rs music_list, exact; the folder is served under __media/ in this process).
    fn music_list(&self) -> Value {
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
        let folder = self.features.get()["musicFolder"].as_str().unwrap_or("").to_string();
        if folder.is_empty() {
            if let Ok(mut g) = nova_web::MEDIA_DIR.lock() {
                *g = None;
            }
            return json!({ "folder": "", "state": "none", "tracks": [] });
        }
        let dir = PathBuf::from(&folder);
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
        let tracks: Vec<Value> = names.iter().map(|n| json!({ "name": n, "url": format!("{}__media/{}", nova_web::ORIGIN, url_name(n)) })).collect();
        let state = if tracks.is_empty() { "empty" } else { "ok" };
        json!({ "folder": folder, "state": state, "tracks": tracks })
    }
    /// The page's messages (prefs/preload.js); None when the answer comes later.
    fn handle(&mut self, channel: &str, args: &[Value], id: Option<u64>) -> Option<Value> {
        let arg = args.first().cloned().unwrap_or(Value::Null);
        match channel {
            "features-get" => {
                // the island writes there too (the bell on its Prayer tab): never stale
                self.features = Features::load(Store::new(self.dir.clone()));
                return Some(self.features.get());
            }
            "features-set" => {
                // the island writes there too (the bell on its Prayer tab): never over what it changed
                self.features = Features::load(Store::new(self.dir.clone()));
                if self.features.set(&arg) {
                    self.changed();
                }
            }
            "features-reset" => {
                self.features.reset();
                self.changed();
            }
            "general-get" => return Some(json!({ "shown": true, "vertical": Store::new(self.dir.clone()).load("place.json").is_some_and(|p| p["side"].is_string()), "side": Store::new(self.dir.clone()).load("place.json").and_then(|p| p["side"].as_str().map(str::to_string)), "startWithWindows": crate::startup::on(), "version": env!("CARGO_PKG_VERSION"), "store": crate::startup::store(), "battery": -1, "saver": false })),
            "general-set" => {
                let on = args.get(1).is_some_and(|v| v == true);
                match arg.as_str() {
                    Some("startWithWindows") => crate::startup::set(on),
                    Some("shown") => self.tell(if on { 2 } else { 3 }),
                    Some("vertical") => self.tell(if on { 5 } else { 6 }),
                    // (3.6.53) which side, exactly: 10 left, 11 right
                    Some("side") => self.tell(if args.get(1).and_then(Value::as_str) == Some("left") { 10 } else { 11 }),
                    Some("resetPosition") => self.tell(4),
                    _ => {}
                }
            }
            "prefs-window" => unsafe {
                if arg == "close" {
                    let _ = PostMessageW(Some(self.hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
                } else if arg == "minimize" {
                    let _ = ShowWindow(self.hwnd, SW_MINIMIZE);
                }
            },
            "cal-get" => return Some(self.calendar.snapshot()),
            "cal-set" => {
                let v = self.calendar.set_url(arg.as_str().unwrap_or(""));
                self.tell(0);
                return Some(v);
            }
            "widgets-get" => {
                let mut v = desktop::panel(&self.dir);
                v["previews"] = desktop::previews(&self.dir);
                return Some(v);
            }
            "widgets-do" => {
                desktop::apply(&self.dir, &arg);
                self.tell(7);
                return Some(desktop::panel(&self.dir));
            }
            "adhan-get" => return Some(crate::adhan::info()),
            "adhan-pick" => {
                let fajr = arg == "fajr";
                let title = if fajr { "Choose the Fajr adhan" } else { "Choose the adhan" };
                let v = match crate::files::pick(Some(self.hwnd), title, false, Some(("Audio", "*.mp3;*.m4a;*.ogg;*.opus;*.wav;*.aac"))) {
                    Some(p) => crate::adhan::set_file(fajr, &p),
                    None => json!({ "cancel": true }),
                };
                if v.get("ok").is_some() {
                    self.tell(0);
                }
                return Some(v);
            }
            "adhan-reset" => {
                crate::adhan::reset(arg == "fajr");
                self.tell(0);
                return Some(crate::adhan::info());
            }
            // the muezzin picker (adhan.rs): fetch a licensed recording once, then use it
            "adhan-muezzin-fetch" => {
                let rec = arg.as_str().unwrap_or("").to_string();
                let have = crate::adhan::info()["cached"].as_array().map(|a| a.iter().any(|v| v.as_str() == Some(rec.as_str()))).unwrap_or(false);
                if rec.is_empty() {
                    return Some(json!({ "error": "unknown" }));
                }
                if have {
                    return Some(json!({ "ok": true, "cached": true }));
                }
                self.later(id, move || crate::adhan::fetch(&rec));
                return None;
            }
            "adhan-muezzin-use" => {
                let fajr = arg == "fajr";
                let rec = args.get(1).and_then(Value::as_str).unwrap_or("");
                let mut v = crate::adhan::use_muezzin(fajr, rec);
                if v.get("ok").is_some() {
                    self.tell(0);
                }
                if let Value::Object(m) = &mut v {
                    m.insert("info".into(), crate::adhan::info());
                }
                return Some(v);
            }
            "adhan-muezzin-source" => {
                if let Some(u) = crate::adhan::source(arg.as_str().unwrap_or("")) {
                    open_external(&u);
                }
            }
            "reminder-preview" => self.tell(1),
            // updates (crate::update over nova_services::updater): a check downloads and
            // verifies first, then "update-check" / "update" say how it went, as events
            "update-check" => crate::update::check_now(),
            // the island does it: it is the one to be replaced
            "update-now" => self.tell(9),
            "update-state" => {
                let ready = crate::update::ready();
                return Some(json!({ "ready": ready.as_ref().map(|r| r.version.clone()), "notes": ready.map(|r| r.notes).unwrap_or_default() }));
            }
            "bridge-status" => return Some(json!({ "state": "ok", "detail": "", "engine": "built-in" })),
            // (3.6.53) the island's glass, from the theme it wears: solid themes capture
            // nothing, glass themes are live. No more "—".
            "glass-state" => {
                let theme = self.features.get()["theme"].as_str().unwrap_or("madar").to_string();
                let glass = !nova_core::features::SOLID_THEMES.contains(&theme.as_str());
                return Some(json!({ "glassTheme": glass, "blur": glass, "recording": false, "hasFrame": glass, "captureAgeMs": 0 }));
            }
            "loc-get" => return Some(self.place.location_info()),
            "loc-set" => {
                self.place.set_location(&arg);
                say("location", self.place.location_info());
                self.tell(0);
            }
            "loc-search" => {
                let place = self.place.clone();
                self.later(id, move || place.search_city(arg.as_str().unwrap_or("")).unwrap_or(Value::Null));
                return None;
            }
            "matches-get" => return Some(Follow::load(&Store::new(self.dir.clone())).page()),
            "matches-set" => {
                let store = Store::new(self.dir.clone());
                let f = Follow::load(&store).with(&arg);
                f.save(&store);
                self.tell(0);
                return Some(f.page());
            }
            "team-search" => {
                self.later(id, move || json!(matches::search(arg.as_str().unwrap_or(""))));
                return None;
            }
            // the page may only show pictures it is handed
            "match-pictures" => {
                self.later(id, move || {
                    let ids: Vec<String> = arg["ids"].as_array().into_iter().flatten().filter_map(|v| Some(v.as_str()?.into())).take(20).collect();
                    let l = matches::pictures(arg["leagues"] == true, &ids);
                    l.into_iter().map(|(id, b)| (id, json!(format!("data:image/png;base64,{}", nova_sys::media::base64(&b))))).collect::<serde_json::Map<_, _>>().into()
                });
                return None;
            }
            // the Store's package only: how each look shows two teams, for the page to choose from
            "team-names" => {
                if !cfg!(feature = "store") {
                    return Some(Value::Null);
                }
                self.later(id, || json!(names::LOOKS.map(|l| {
                    let of = |name: &str, c| {
                        let (side, px) = names::draw(l, name, c, 90.0);
                        json!({ "name": name, "side": side, "px": nova_sys::media::base64(&names::for_page(&px)) })
                    };
                    json!([l, [of("BAR", [[43.0, 79.0, 163.0], [178.0, 34.0, 68.0]]), of("RMA", [[242.0, 242.0, 246.0], [200.0, 176.0, 98.0]])]])
                })));
                return None;
            }
            // --- Finish Island's own (router.rs prefs channels, same behaviour) ---
            // accounts and plans: the page names a path on the accounts service, the answer
            // comes back whole; the service decides what a plan allows, never this app
            "acct-call" => {
                let req = arg.clone();
                let base = self.features.get()["acctBase"].as_str().unwrap_or("").to_string();
                let path = req.get("path").and_then(|v| v.as_str()).unwrap_or("").to_string();
                let (dir, island) = (self.dir.clone(), self.island.0 as isize);
                self.later(id, move || {
                    let token = req.get("token").and_then(|v| v.as_str()).unwrap_or("");
                    // a theme stylesheet is saved to the app's folder and linked
                    // (https://nova.island/__theme.css), never pushed through the bridge:
                    // the bridge caps an answer at 64 KB and a pack is megabytes
                    if path.starts_with("/api/theme-css") {
                        let r = nova_services::accounts::css_via(&base, &path, token);
                        let ok = r["status"].as_u64() == Some(200);
                        let Some(css) = r["css"].as_str().filter(|_| ok).map(str::to_string) else { return r };
                        let file = Store::new(dir.clone()).file("theme.css");
                        if std::fs::write(&file, &css).is_err() {
                            return json!({ "status": 0, "error": "could not save the theme" });
                        }
                        nova_web::set_theme_file(Some(file));
                        let name = path.split("id=").nth(1).unwrap_or("").split('&').next().unwrap_or("").to_string();
                        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
                        let mut f = Features::load(Store::new(dir));
                        f.set(&json!({ "userTheme": name, "userThemeUrl": format!("https://nova.island/__theme.css?v={stamp}"), "userThemeCss": "", "theme": "custom" }));
                        let _ = unsafe { PostMessageW(Some(HWND(island as *mut _)), TELL, WPARAM(0), LPARAM(0)) };
                        return json!({ "status": 200, "applied": true, "bytes": css.len(), "host": r["host"].clone() });
                    }
                    let body = req.get("body").filter(|v| !v.is_null()).cloned();
                    nova_services::accounts::call_via(&base, &path, body, token)
                });
                return None;
            }
            // plugins: the service validates everything (a radio station against the offered
            // stations, the migration only when the saved one is gone — plugins.rs invariants)
            "plugins-list" => {
                let p = self.plugins.clone();
                self.later(id, move || {
                    p.refresh(false);
                    p.list()
                });
                return None;
            }
            "plugin-install" => {
                let p = self.plugins.clone();
                let pid = arg.as_str().unwrap_or("").to_string();
                self.later(id, move || Value::Bool(p.install(&pid)));
                return None;
            }
            // a plugin from a file: what it declares first, installed only on the user's yes
            "plugin-install-file" => {
                return Some(match crate::files::pick_multi(
                    Some(self.hwnd),
                    "Install a plugin",
                    false,
                    &[("Finish Island plugin (*.nvp)", "*.nvp"), ("Plugin package (*.zip)", "*.zip"), ("Theme file (*.css)", "*.css")],
                ) {
                    Some(p) => self.plugins.inspect_file(&p),
                    None => json!({ "ok": false, "cancel": true }),
                });
            }
            "plugin-install-yes" => {
                let f = arg.get("file").and_then(Value::as_str).unwrap_or("");
                let v = self.plugins.install_imported(f);
                self.tell(0);
                return Some(v);
            }
            "plugin-remove" => {
                self.plugins.remove(arg.as_str().unwrap_or(""));
                self.tell(0);
            }
            "plugin-enable" => {
                self.plugins.set_enabled(arg.as_str().unwrap_or(""), args.get(1).and_then(Value::as_bool).unwrap_or(false));
                self.tell(0);
            }
            "plugin-setting" => {
                let key = args.get(1).and_then(Value::as_str).unwrap_or("");
                let value = args.get(2).cloned().unwrap_or(Value::Null);
                self.plugins.set_setting(arg.as_str().unwrap_or(""), key, &value);
                self.tell(0);
            }
            // a theme the user wrote, from a file (theme_import.rs validates it)
            "theme-import" => {
                return Some(match crate::files::pick(Some(self.hwnd), "اختار ملف الثيم (.css)", false, Some(("Theme file", "*.css"))) {
                    Some(p) => match crate::theme_import::read(&p) {
                        Ok((css, name)) => {
                            let file = Store::new(self.dir.clone()).file("theme.css");
                            let saved = std::fs::write(&file, &css).is_ok();
                            if saved {
                                nova_web::set_theme_file(Some(file));
                            }
                            let inline = if saved && css.len() > 512 * 1024 { String::new() } else { css };
                            let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
                            let url = if saved { format!("https://nova.island/__theme.css?v={stamp}") } else { String::new() };
                            self.set_features(&json!({ "userTheme": name, "userThemeCss": inline, "userThemeUrl": url, "theme": "custom" }));
                            json!({ "ok": true, "name": name })
                        }
                        Err(e) => json!({ "error": e }),
                    },
                    None => json!({ "cancel": true }),
                });
            }
            "theme-clear" => {
                nova_web::set_theme_file(None);
                self.set_features(&json!({ "userTheme": "", "userThemeCss": "", "userThemeUrl": "", "theme": "madar" }));
                return Some(json!({ "ok": true }));
            }
            // download folders (the island's downloads service owns watching them)
            "dl-folders" => return Some(self.downloads.folder_list()),
            "dl-folder-add" => {
                return Some(match crate::files::pick(Some(self.hwnd), "Add a download folder", true, None) {
                    Some(p) => self.downloads.add_folder(&p),
                    None => self.downloads.folder_list(),
                });
            }
            "dl-folder-remove" => return Some(self.downloads.remove_folder(arg.as_str().unwrap_or(""))),
            // Windows notifications, mirrored: access is asked once, then read-only
            "notif-access" => {
                let ask = arg.get("ask").and_then(|v| v.as_bool()).unwrap_or(false);
                self.later(id, move || nova_sys::notif::access(ask));
                return None;
            }
            // what actually happens on the network, as text he can copy
            "net-diag" => {
                self.later(id, nova_services::diag::run);
                return None;
            }
            "copy-report" => {
                let f = self.features.get();
                let on = f.as_object().map(|o| o.values().filter(|v| **v == Value::Bool(true)).count()).unwrap_or(0);
                let report = nova_core::log::report(
                    &format!("Finish Island {}", env!("CARGO_PKG_VERSION")),
                    "WebView2 (Settings window)",
                    &format!("Windows build {}", nova_sys::taskbar::windows_build()),
                    &[
                        ("bridge", r#"{"state":"ok","detail":"","engine":"built-in"}"#.to_string()),
                        ("location", self.place.location_info()["mode"].as_str().unwrap_or("auto").to_string()),
                        ("features", format!("{on} on")),
                        ("calendar", if self.calendar.has_url() { "linked" } else { "none" }.to_string()),
                    ],
                );
                self.place.write_quiet(&report);
                return Some(json!(true));
            }
            // the theme-tinted taskbar: read what Windows has, apply the colour, or restore
            "taskbar-theme" => {
                let action = arg.get("action").and_then(|v| v.as_str()).unwrap_or("get");
                return Some(match action {
                    "restore" => json!({ "ok": nova_sys::taskbar_theme::restore() }),
                    "set" => {
                        let transparency = arg.get("transparency").and_then(|v| v.as_bool()).unwrap_or(true);
                        let hex = arg.get("color").and_then(|v| v.as_str()).unwrap_or("#22232b");
                        let h = hex.trim_start_matches('#');
                        let n = u32::from_str_radix(if h.len() >= 6 { &h[..6] } else { "22232b" }, 16).unwrap_or(0x22232b);
                        let rgb = (((n >> 16) & 0xff) as u8, ((n >> 8) & 0xff) as u8, (n & 0xff) as u8);
                        nova_sys::taskbar_theme::apply(transparency, rgb)
                    }
                    _ => nova_sys::taskbar_theme::current(),
                });
            }
            "open-log" => {
                let log = nova_core::log::path().filter(|p| p.exists()).or_else(|| {
                    let p = self.dir.join("nova.log");
                    p.exists().then_some(p)
                });
                if let Some(p) = log {
                    crate::files::open(&p.to_string_lossy());
                }
            }
            "open-support" => {
                if let Some(url) = arg.as_str().and_then(support_link) {
                    open_external(url);
                }
            }
            // the one link Settings may open from a release note, and the subscription page
            "open-url" => {
                if let Some(u) = arg.as_str() {
                    if u.starts_with("https://github.com/ahmedgared/finish-island/")
                        || u.starts_with("https://finish-island-accounts.finish-island.workers.dev/")
                    {
                        crate::files::open(u);
                    }
                }
            }
            // the island's own player folder
            "music-list" => return Some(self.music_list()),
            "music-pick" => {
                // the preload sends [what]; older callers sent the word itself
                let what = arg.as_str().or_else(|| arg.as_array().and_then(|a| a.first()).and_then(Value::as_str)).unwrap_or("list");
                match what {
                    "pick" => {
                        if let Some(p) = crate::files::pick(Some(self.hwnd), "Choose a folder to play", true, None) {
                            self.set_features(&json!({ "musicFolder": p }));
                        }
                    }
                    "clear" => self.set_features(&json!({ "musicFolder": "" })),
                    _ => {}
                }
                return Some(self.music_list());
            }
            _ => nova_core::log::warn(&format!("[settings] unhandled channel {channel}")),
        }
        Some(Value::Null)
    }
}

fn say(channel: &str, v: Value) {
    if let Some(p) = PAGE.with(|p| p.borrow().clone()) {
        p.event(channel, v);
    }
}

fn scale(h: HWND) -> f32 {
    unsafe { GetDpiForWindow(h).max(96) as f32 / 96.0 }
}

unsafe extern "system" fn wndproc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match m {
        // no system frame: the page draws its own title bar, the window keeps its resize edges
        WM_NCCALCSIZE if wp.0 != 0 => {
            if IsZoomed(h).as_bool() {
                let r = &mut (*(lp.0 as *mut NCCALCSIZE_PARAMS)).rgrc[0];
                let b = GetSystemMetrics(SM_CXSIZEFRAME) + GetSystemMetrics(SM_CXPADDEDBORDER);
                *r = RECT { left: r.left + b, top: r.top + b, right: r.right - b, bottom: r.bottom - b };
            }
            return LRESULT(0);
        }
        WM_NCHITTEST => {
            let (x, y) = ((lp.0 & 0xffff) as i16 as i32, (lp.0 >> 16 & 0xffff) as i16 as i32);
            let mut r = RECT::default();
            let _ = GetWindowRect(h, &mut r);
            let e = (6.0 * scale(h)) as i32;
            let col = if x < r.left + e { 0 } else if x >= r.right - e { 2 } else { 1 };
            let row = if y < r.top + e { 0 } else if y >= r.bottom - e { 2 } else { 1 };
            return LRESULT([[HTTOPLEFT, HTTOP, HTTOPRIGHT], [HTLEFT, HTCLIENT, HTRIGHT], [HTBOTTOMLEFT, HTBOTTOM, HTBOTTOMRIGHT]][row][col] as isize);
        }
        WM_GETMINMAXINFO => {
            let k = scale(h);
            (*(lp.0 as *mut MINMAXINFO)).ptMinTrackSize = POINT { x: (640.0 * k) as i32, y: (480.0 * k) as i32 };
            return LRESULT(0);
        }
        WM_SIZE => {
            if let Some(p) = PAGE.with(|p| p.borrow().clone()) {
                let mut r = RECT::default();
                let _ = GetClientRect(h, &mut r);
                let _ = p.controller.SetBounds(r);
            }
        }
        WM_DPICHANGED => {
            let r = &*(lp.0 as *const RECT);
            let _ = SetWindowPos(h, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE);
            return LRESULT(0);
        }
        WIDGETS => {
            say("widgets", desktop::panel(&crate::data_dir()));
            return LRESULT(0);
        }
        WM_DESTROY => {
            if let Some(p) = PAGE.with(|p| p.borrow_mut().take()) {
                let _ = p.controller.Close();
            }
            PostQuitMessage(0);
        }
        _ => {}
    }
    DefWindowProcW(h, m, wp, lp)
}

/// Settings, the mini player and the radio/tasks windows share one browser profile, so all
/// ask for it the same way. HardwareMediaKeyHandling off: none of them is a song playing in
/// Windows.
pub const WEB_ARGS: &str = "--autoplay-policy=no-user-gesture-required --disable-features=HardwareMediaKeyHandling";
pub fn web_folder() -> String {
    PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join(crate::app::folder()).join("EBWebView").to_string_lossy().into()
}

/// The page needs WebView2, which every Windows 11 has and some Windows 10 don't: says so, and opens
/// Microsoft's download of it if asked to.
pub fn has_webview() -> bool {
    let mut v = PWSTR::null();
    unsafe {
        if GetAvailableCoreWebView2BrowserVersionString(PCWSTR::null(), &mut v).is_ok() && !v.is_null() {
            CoTaskMemFree(Some(v.0 as *const _));
            return true;
        }
        let ask = w!("Settings needs Microsoft Edge WebView2 Runtime, which this computer doesn't have. It is free, from Microsoft.\n\nDownload it now? Then open Settings again.");
        if MessageBoxW(None, ask, w!("Finish Island"), MB_YESNO | MB_ICONINFORMATION | MB_SETFOREGROUND) == IDYES {
            ShellExecuteW(None, w!("open"), w!("https://go.microsoft.com/fwlink/p/?LinkId=2124703"), None, None, SW_SHOWNORMAL);
        }
    }
    false
}

pub fn run(island: isize, dir: PathBuf, landing: Option<&str>) -> Result<(), String> {
    // a test run: nothing on the screen
    let away = std::env::var_os("NT_PICTURES").is_some();
    if !away && !has_webview() {
        return Ok(());
    }
    let e = |e: windows::core::Error| e.to_string();
    let hwnd = unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let inst = HINSTANCE(GetModuleHandleW(None).map_err(e)?.0);
        // #0f0f15 until the page paints
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(wndproc), hInstance: inst, lpszClassName: CLASS, hCursor: LoadCursorW(None, IDC_ARROW).map_err(e)?, hbrBackground: CreateSolidBrush(COLORREF(0x00150f0f)), ..Default::default() });
        let mut work = RECT::default();
        let _ = SystemParametersInfoW(SPI_GETWORKAREA, 0, Some(&mut work as *mut _ as *mut _), Default::default());
        let k = GetDpiForSystem() as f32 / 96.0;
        let (w, h) = (((940.0 * k) as i32).min(work.right - work.left), ((680.0 * k) as i32).min(work.bottom - work.top));
        CreateWindowExW(WINDOW_EX_STYLE(0), CLASS, w!("Finish Island Settings"), WS_POPUP | WS_THICKFRAME | WS_MINIMIZEBOX | WS_SYSMENU | WS_CAPTION, if away { -4000 } else { (work.left + work.right - w) / 2 }, (work.top + work.bottom - h) / 2, w, h, None, None, Some(inst), None).map_err(e)?
    };
    let _ = crate::FOLDER.set(dir.clone());
    nova_core::log::init(dir.clone(), &format!("Finish Island {} settings", env!("CARGO_PKG_VERSION")));
    crate::adhan::apply();
    // an applied theme the island saved: this window links it too
    let theme_file = Store::new(dir.clone()).file("theme.css");
    if theme_file.exists() {
        nova_web::set_theme_file(Some(theme_file));
    }
    let store = Store::new(dir.clone());
    let features = Features::load(store);
    let lang = if features.get()["prefsLang"] == "ar" { "?lang=ar" } else { "" };
    let (later, answers) = channel();
    // what the services say goes to the page as events (plugins-list, plugin-progress,
    // update, update-check, downloads…); the island's own copies come from its process
    let (news, to) = (later.clone(), hwnd.0 as isize);
    let emit: Arc<dyn Fn(&str, Value) + Send + Sync> = Arc::new(move |channel, data| {
        let _ = news.send((EVENT, json!({ "channel": channel, "data": data })));
        let _ = unsafe { PostMessageW(Some(HWND(to as *mut _)), ANSWER, WPARAM(0), LPARAM(0)) };
    });
    let shared = Arc::new(Mutex::new(features.get()));
    let ctx = Ctx { emit: emit.clone(), dir: dir.clone(), features: shared.clone() };
    let calendar = Calendar::new(ctx.clone());
    let (news, to) = (later.clone(), hwnd.0 as isize);
    calendar.on_change(move |v| {
        // with no link there is nothing to say
        if v["updated"] != 0 || v["error"] != "" {
            let _ = news.send((CALENDAR, v));
            let _ = unsafe { PostMessageW(Some(HWND(to as *mut _)), ANSWER, WPARAM(0), LPARAM(0)) };
        }
    });
    calendar.start();
    // updates: asked here, scheduled and installed by the island (crate::update)
    crate::update::init(dir.clone(), features.get(), None, emit.clone(), false);
    let mut me = Settings {
        hwnd,
        island: HWND(island as *mut _),
        dir: dir.clone(),
        features,
        shared,
        place: System::new(ctx.clone()),
        calendar,
        plugins: Plugins::new(ctx.clone()),
        downloads: Downloads::new(ctx),
        later,
    };

    let env = nova_web::environment(&web_folder(), WEB_ARGS)?;
    let mut r = RECT::default();
    unsafe {
        let _ = SetWindowPos(hwnd, None, 0, 0, 0, 0, SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
        let _ = GetClientRect(hwnd, &mut r);
    }
    let page = Rc::new(Page::create(&env, hwnd, r.right, r.bottom, Some(Bridge::Prefs), move |msg| {
        let (channel, args, id) = match msg {
            Msg::Send { channel, args } => (channel, args, None),
            Msg::Invoke { id, channel, args } => (channel, args, Some(id)),
        };
        if let (Some(v), Some(id), Some(p)) = (me.handle(&channel, &args, id), id, PAGE.with(|p| p.borrow().clone())) {
            p.resolve(id, v);
        }
    })?);
    page.set_background(0x0f, 0x0f, 0x15, 255)?;
    unsafe {
        // the page's title bar moves the window
        if let Ok(s) = page.webview.Settings().and_then(|s| s.cast::<ICoreWebView2Settings9>()) {
            let _ = s.SetIsNonClientRegionSupportEnabled(true);
        }
        page.webview.AddScriptToExecuteOnDocumentCreated(&HSTRING::from(include_str!("settings.js").replace("CAN)", &format!("{CAN})"))), None).map_err(e)?;
    }
    PAGE.with(|p| *p.borrow_mut() = Some(page.clone()));
    page.navigate(&format!("{}prefs/index.html{lang}{}", nova_web::ORIGIN, if landing == Some("pro") { "#pro-page" } else { "" }))?;
    drop(page);
    let mut msg = MSG::default();
    unsafe {
        let _ = ShowWindow(hwnd, if away { SW_SHOWNOACTIVATE } else { SW_SHOW });
        if !away {
            let _ = SetForegroundWindow(hwnd);
        }
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            while let Ok((id, v)) = answers.try_recv() {
                if id == EVENT {
                    say(v["channel"].as_str().unwrap_or_default(), v["data"].clone());
                } else if id == CALENDAR {
                    say("calendar", v);
                } else if let Some(p) = PAGE.with(|p| p.borrow().clone()) {
                    p.resolve(id, v);
                }
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    Ok(())
}
