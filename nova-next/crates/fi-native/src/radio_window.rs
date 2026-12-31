//! The Quran Radio window (3.6.52): the FI radio page (pages/radio) in a WebView2 process of
//! its own, following Settings' pattern. The island is native now and has no page to play
//! through, so this process plays the station itself: nova-app's rodio player, unchanged
//! (mp3 + aac decoders, set_volume never touches the station or restarts the stream).
//! Closing the window ends the sound with the process; minimizing keeps it playing.
//!
//! Also the shared child-window harness the Tasks window uses (tasks_window.rs).
use std::{
    cell::RefCell,
    path::PathBuf,
    rc::Rc,
    sync::{
        mpsc::{channel, Sender},
        Arc, Mutex,
    },
};

use nova_core::{features::Features, settings::Store};
use nova_services::{ctx::Ctx, plugins::Plugins};
use nova_web::{Bridge, Msg, Page};
use serde_json::{json, Value};
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use windows::{
    core::{w, Interface, HSTRING, PCWSTR},
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::LibraryLoader::GetModuleHandleW,
        UI::{HiDpi::*, WindowsAndMessaging::*},
    },
};

use crate::radio_player as player;

pub const CLASS: PCWSTR = w!("FinishIslandRadio");
const ANSWER: u32 = WM_APP + 1;
/// An answer no question waits for: an event for the page, {channel, data}.
pub(crate) const EVENT: u64 = u64::MAX - 10;

thread_local! {
    static PAGE: RefCell<Option<Rc<Page>>> = const { RefCell::new(None) };
    static MIN: std::cell::Cell<(i32, i32)> = const { std::cell::Cell::new((560, 420)) };
}

pub(crate) struct Spec {
    pub class: PCWSTR,
    pub title: PCWSTR,
    pub page: &'static str,
    pub bridge: Bridge,
    pub size: (i32, i32),
    pub min: (i32, i32),
}

/// What a window's handler gets with every message: a way to answer later, to speak to the
/// page, and to tell the island (settings::TELL codes; 0 = read the settings again).
pub(crate) struct Win {
    pub hwnd: HWND,
    pub island: HWND,
    later: Sender<(u64, Value)>,
}

impl Win {
    pub fn tell(&self, what: usize) {
        unsafe {
            let _ = PostMessageW(Some(self.island), crate::settings::TELL, WPARAM(what), LPARAM(0));
        }
    }
    /// Answers the page when `f` is done, on a thread of its own.
    pub fn later(&self, id: Option<u64>, f: impl FnOnce() -> Value + Send + 'static) {
        let (later, hwnd) = (self.later.clone(), self.hwnd.0 as isize);
        std::thread::spawn(move || {
            let _ = later.send((id.unwrap_or(0), f()));
            let _ = unsafe { PostMessageW(Some(HWND(hwnd as *mut _)), ANSWER, WPARAM(0), LPARAM(0)) };
        });
    }
    pub fn event(&self, channel: &str, data: Value) {
        queue(&self.later, self.hwnd.0 as isize, channel, data);
    }
}

/// Queue an event for the page from any thread (a service's emit).
pub(crate) fn queue(later: &Sender<(u64, Value)>, hwnd: isize, channel: &str, data: Value) {
    let _ = later.send((EVENT, json!({ "channel": channel, "data": data })));
    let _ = unsafe { PostMessageW(Some(HWND(hwnd as *mut _)), ANSWER, WPARAM(0), LPARAM(0)) };
}

pub(crate) type Handler = Box<dyn FnMut(&mut Win, &str, &[Value], Option<u64>) -> Option<Value>>;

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
            let (mw, mh) = MIN.with(|m| m.get());
            (*(lp.0 as *mut MINMAXINFO)).ptMinTrackSize = POINT { x: (mw as f32 * k) as i32, y: (mh as f32 * k) as i32 };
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

/// One FI page window in this process. `make` builds the handler once the window exists, with
/// the queue services emit into; it answers invokes (None = the answer comes later).
pub(crate) fn run_window(spec: Spec, island: isize, dir: PathBuf, make: impl FnOnce(Sender<(u64, Value)>, HWND) -> Handler) -> Result<(), String> {
    let away = std::env::var_os("NT_PICTURES").is_some();
    if !away && !crate::settings::has_webview() {
        return Ok(());
    }
    let e = |e: windows::core::Error| e.to_string();
    MIN.with(|m| m.set(spec.min));
    let hwnd = unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let inst = HINSTANCE(GetModuleHandleW(None).map_err(e)?.0);
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(wndproc), hInstance: inst, lpszClassName: spec.class, hCursor: LoadCursorW(None, IDC_ARROW).map_err(e)?, hbrBackground: CreateSolidBrush(COLORREF(0x00150f0f)), ..Default::default() });
        let mut work = RECT::default();
        let _ = SystemParametersInfoW(SPI_GETWORKAREA, 0, Some(&mut work as *mut _ as *mut _), Default::default());
        let k = GetDpiForSystem() as f32 / 96.0;
        let (w, h) = (((spec.size.0 as f32 * k) as i32).min(work.right - work.left), ((spec.size.1 as f32 * k) as i32).min(work.bottom - work.top));
        CreateWindowExW(WINDOW_EX_STYLE(0), spec.class, spec.title, WS_POPUP | WS_THICKFRAME | WS_MINIMIZEBOX | WS_SYSMENU | WS_CAPTION, if away { -4000 } else { (work.left + work.right - w) / 2 }, (work.top + work.bottom - h) / 2, w, h, None, None, Some(inst), None).map_err(e)?
    };
    let _ = crate::FOLDER.set(dir.clone());
    nova_core::log::init(dir.clone(), &format!("Finish Island {} radio/tasks window", env!("CARGO_PKG_VERSION")));
    let (later, answers) = channel::<(u64, Value)>();
    let mut handler = make(later.clone(), hwnd);
    let mut win = Win { hwnd, island: HWND(island as *mut _), later };
    let env = nova_web::environment(&crate::settings::web_folder(), crate::settings::WEB_ARGS)?;
    let mut r = RECT::default();
    unsafe {
        let _ = SetWindowPos(hwnd, None, 0, 0, 0, 0, SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
        let _ = GetClientRect(hwnd, &mut r);
    }
    let page = Rc::new(Page::create(&env, hwnd, r.right, r.bottom, Some(spec.bridge), move |msg| {
        let (channel, args, id) = match msg {
            Msg::Send { channel, args } => (channel, args, None),
            Msg::Invoke { id, channel, args } => (channel, args, Some(id)),
        };
        if let (Some(v), Some(id), Some(p)) = (handler(&mut win, &channel, &args, id), id, PAGE.with(|p| p.borrow().clone())) {
            p.resolve(id, v);
        }
    })?);
    page.set_background(0x0f, 0x0f, 0x15, 255)?;
    unsafe {
        if let Ok(s) = page.webview.Settings().and_then(|s| s.cast::<ICoreWebView2Settings9>()) {
            let _ = s.SetIsNonClientRegionSupportEnabled(true);
        }
    }
    PAGE.with(|p| *p.borrow_mut() = Some(page.clone()));
    page.navigate(&format!("{}{}", nova_web::ORIGIN, spec.page))?;
    drop(page);
    let mut msg = MSG::default();
    unsafe {
        let _ = ShowWindow(hwnd, if away { SW_SHOWNOACTIVATE } else { SW_SHOW });
        if !away {
            let _ = SetForegroundWindow(hwnd);
        }
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            while let Ok((id, v)) = answers.try_recv() {
                if let Some(p) = PAGE.with(|p| p.borrow().clone()) {
                    if id == EVENT {
                        p.event(v["channel"].as_str().unwrap_or_default(), v["data"].clone());
                    } else {
                        p.resolve(id, v);
                    }
                }
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    Ok(())
}

/// The 114 surah names, in Mushaf order (mp3quran's list, as nova-app's radio.rs reads it).
fn suwar() -> Value {
    use std::sync::OnceLock;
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

struct Radio {
    dir: PathBuf,
    plugins: Arc<Plugins>,
    /// {station, surah, playing, live} — what the page shows as now
    now: Value,
}

impl Radio {
    /// The radio plugin as the island sees it: {id, stations (checked, live first), values}.
    fn plugin(&self) -> Option<Value> {
        let active = self.plugins.active();
        active.as_array()?.iter().find(|p| p["kind"] == "radio").cloned()
    }
    fn stations(&self) -> Vec<Value> {
        self.plugin().and_then(|p| p["stations"].as_array().cloned()).unwrap_or_default()
    }
    fn favorites(&self) -> Value {
        Store::new(self.dir.clone()).load("radio.json").map(|v| v["favorites"].clone()).filter(Value::is_array).unwrap_or(json!([]))
    }
    /// views/radio.js apply(): the saved station, then the one already playing, then the
    /// first — a plugin update must never move a station that is playing.
    fn chosen(&self, stations: &[Value]) -> Option<Value> {
        let saved = self.plugin().map(|p| p["values"]["station"].clone()).unwrap_or(Value::Null);
        let playing = self.now["station"].clone();
        stations.iter().find(|s| s["id"] == saved).or_else(|| stations.iter().find(|s| s["id"] == playing)).or_else(|| stations.first()).cloned()
    }
    fn data(&mut self) -> Value {
        let stations = self.stations();
        if self.now["station"].is_null() {
            if let Some(s) = self.chosen(&stations) {
                self.now = json!({ "station": s["id"], "surah": null, "playing": false, "live": false });
            }
        }
        json!({ "stations": stations, "suwar": suwar(), "now": self.now, "favorites": self.favorites() })
    }
    fn play(&mut self, win: &Win, station_id: &str, surah: Option<i64>) {
        let Some(plugin) = self.plugin() else { return };
        let stations = self.stations();
        let Some(station) = stations.iter().find(|s| s["id"] == station_id) else { return };
        // only a surah the station has
        let surah = surah.filter(|n| (1..=114).contains(n) && station["surahs"]["list"].as_array().is_none_or(|l| l.iter().any(|x| x.as_i64() == Some(*n))));
        let url = match surah {
            Some(n) => format!("{}{:03}.mp3", station["surahs"]["server"].as_str().unwrap_or_default(), n),
            None => station["url"].as_str().unwrap_or_default().to_string(),
        };
        if url.is_empty() {
            return;
        }
        let volume = (plugin["values"]["volume"].as_f64().unwrap_or(80.0) / 100.0).clamp(0.0, 1.0) as f32;
        player::play(&url, volume);
        // the choice is saved through the plugin service, which validates it against the
        // offered stations (the radio_stations invariant lives there, not here)
        if plugin["values"]["station"] != station_id {
            self.plugins.set_setting(plugin["id"].as_str().unwrap_or_default(), "station", &json!(station_id));
        }
        self.now = json!({ "station": station_id, "surah": surah, "playing": true, "live": surah.is_none() });
        win.event("radio-state", json!({ "now": self.now }));
    }
    fn handle(&mut self, win: &mut Win, channel: &str, args: &[Value], _id: Option<u64>) -> Option<Value> {
        let arg = args.first().cloned().unwrap_or(Value::Null);
        let v = match channel {
            "radio-data" => self.data(),
            "radio-play" => {
                if let Some(id) = arg["station"].as_str().filter(|s| !s.is_empty() && s.len() <= 80) {
                    let id = id.to_string();
                    self.play(win, &id, arg["surah"].as_i64());
                }
                Value::Null
            }
            "radio-fav" => {
                if let Some(id) = arg.as_str().filter(|s| s.len() <= 80) {
                    let on = args.get(1) == Some(&json!(true));
                    let mut list: Vec<Value> = self.favorites().as_array().cloned().unwrap_or_default();
                    list.retain(|x| x.as_str() != Some(id));
                    if on {
                        list.push(json!(id));
                    }
                    let _ = Store::new(self.dir.clone()).save("radio.json", &json!({ "favorites": list }));
                    win.event("radio-state", json!({ "favorites": list }));
                }
                Value::Null
            }
            "radio-window" => {
                window_action(win.hwnd, arg.as_str());
                Value::Null
            }
            // the native player's own commands (the island's radio tab sends these in the
            // WebView2 build; here they reach the player in this process)
            "radio-native-play" => {
                let url = arg["url"].as_str().unwrap_or_default();
                if url.is_empty() {
                    json!({ "ok": false, "error": "مفيش محطة" })
                } else {
                    player::play(url, arg["volume"].as_f64().unwrap_or(0.8) as f32)
                }
            }
            "radio-native-stop" | "radio-stop" => {
                player::stop();
                self.now["playing"] = json!(false);
                self.now["live"] = json!(false);
                win.event("radio-state", json!({ "now": self.now }));
                Value::Null
            }
            "radio-native-volume" | "radio-volume" => {
                // the volume is the volume: set_volume touches no station and restarts no
                // stream (the invariant in sound.rs); saving it is a settings write only
                let v = arg.as_f64().unwrap_or(0.8).clamp(0.0, 1.0);
                player::set_volume(v as f32);
                if let Some(plugin) = self.plugin() {
                    self.plugins.set_setting(plugin["id"].as_str().unwrap_or_default(), "volume", &json!((v * 100.0).round()));
                }
                Value::Null
            }
            "radio-native-state" => player::state(),
            _ => {
                nova_core::log::warn(&format!("[radio] unhandled channel {channel}"));
                Value::Null
            }
        };
        Some(v)
    }
}

pub(crate) fn window_action(hwnd: HWND, action: Option<&str>) {
    unsafe {
        match action {
            Some("close") => {
                let _ = PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
            }
            Some("minimize") => {
                let _ = ShowWindow(hwnd, SW_MINIMIZE);
            }
            _ => {}
        }
    }
}

pub fn run(island: isize, dir: PathBuf) -> Result<(), String> {
    let spec = Spec { class: CLASS, title: w!("Quran Radio"), page: "radio/index.html", bridge: Bridge::Radio, size: (760, 560), min: (560, 420) };
    let dir2 = dir.clone();
    let out = run_window(spec, island, dir, move |later, hwnd| {
        let features = Features::load(Store::new(dir2.clone())).get();
        // a plugin change in Settings reaches this window as fresh stations
        let hwnd = hwnd.0 as isize;
        let emit: Arc<dyn Fn(&str, Value) + Send + Sync> = Arc::new(move |channel, data| {
            if channel == "plugins" {
                let stations = data.as_array().and_then(|l| l.iter().find(|p| p["kind"] == "radio")).map(|p| p["stations"].clone()).unwrap_or(json!([]));
                queue(&later, hwnd, "radio-state", json!({ "stations": stations }));
            }
        });
        let ctx = Ctx { emit, dir: dir2.clone(), features: Arc::new(Mutex::new(features)) };
        let mut radio = Radio { dir: dir2, plugins: Plugins::new(ctx), now: json!({}) };
        Box::new(move |win, channel, args, id| radio.handle(win, channel, args, id))
    });
    player::stop();
    out
}
