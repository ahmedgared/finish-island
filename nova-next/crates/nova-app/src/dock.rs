// (3.4.0) The dock: one row of widgets and app tiles at the edge of the work area.
//
// Its own window, made the first time it is shown and destroyed when it is closed, so it costs
// nothing while it is off. The window is the whole work area's width and the page centres the
// three surfaces inside it, which keeps the placing in one place: the page knows what it holds,
// the app only knows which edge and how tall.
//
// It lives with the island, not against it: the island stays the glance (top edge), the dock is
// the reach (edge of the work area). When the dock sits under the island it is placed below the
// island's pill; when it sits at the bottom it is the bottom of the work area.
use std::{cell::RefCell, rc::Rc};

use nova_web::{Bridge, Page};
use serde_json::{json, Value};
use windows::{
    core::w,
    Win32::{
        Foundation::*,
        System::LibraryLoader::GetModuleHandleW,
        UI::WindowsAndMessaging::*,
    },
};

use crate::glass::Glass;
use crate::{app, screen, App};

/// Between the dock and the edge of the work area.
const GAP: f64 = 10.0;
/// Room above and below the surfaces for their shadow.
const PAD: f64 = 28.0;
/// How far below the island's own top edge a dock pinned under the island starts.
const UNDER_ISLAND: f64 = 58.0;
/// The glass capture: fresh while the dock is on screen, at the same 1/3 the island uses.
const T_GLASS: usize = 4;
const GLASS_MS: u32 = 1200;

struct Win {
    hwnd: HWND,
    page: Rc<Page>,
    shown: bool,
}

thread_local! {
    static WIN: RefCell<Option<Win>> = const { RefCell::new(None) };
    /// The dock's own capture: the island's glass takes the screen under its own window, and this
    /// one takes the screen under the dock's, so the two never fight over one frame.
    static GLASS: RefCell<Glass> = RefCell::new(Glass::new());
    /// The island is open: the dock steps out of the way and comes back when it closes.
    static ISLAND_OPEN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// It was on screen when the island opened, so it comes back when the island closes.
    static RETURN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// (3.6.0) How much room above the bar the preview popup needs right now. The window grows by
    /// this much while a popup is open and shrinks back after, so the popup is drawn inside the
    /// dock's own window and the rest of the screen is untouched.
    static PEEK: std::cell::Cell<f64> = const { std::cell::Cell::new(0.0) };
}

/// The height of the dock itself, by the size setting - and half again for two rows of tiles,
/// because the bar is as tall as what it holds.
fn height(f: &Value) -> f64 {
    let one = match f["dockSize"].as_str().unwrap_or("md") {
        "sm" => 64.0,
        "lg" => 98.0,
        _ => 80.0,
    };
    if f["dockRows"].as_str() == Some("2") {
        one * 1.5
    } else {
        one
    }
}

fn edge(f: &Value) -> &'static str {
    if f["dockEdge"].as_str() == Some("island") {
        "island"
    } else {
        "bottom"
    }
}

/// The dock's window, once it has been made.
pub fn hwnd() -> Option<HWND> {
    WIN.with(|w| w.borrow().as_ref().map(|w| w.hwnd))
}

/// (3.5.0) The strip the dock takes when it is the taskbar: the screen's own bottom edge, as tall
/// as the dock's window, in physical pixels.
fn strip(a: &Rc<RefCell<App>>) -> Option<RECT> {
    let f = a.borrow().core.features.get();
    let d = screen::primary();
    let b = d.bounds;
    let top = b.y + b.height - (height(&f) + PAD) - GAP;
    let (l, t) = d.to_phys(b.x, top);
    let (r, _) = d.to_phys(b.x + b.width, top);
    let (_, bot) = d.to_phys(b.x, b.y + b.height);
    Some(RECT { left: l, top: t, right: r, bottom: bot })
}

/// (3.5.0) The dock as the taskbar, on or off. The strip follows the settings, not the dock's
/// visibility: it stays taken while the island has the dock out of sight, so windows do not jump
/// every time the island opens.
fn sync_bar(a: &Rc<RefCell<App>>) {
    let f = a.borrow().core.features.get();
    let want = f["dockOn"].as_bool().unwrap_or(true) && f["dockTaskbar"].as_bool().unwrap_or(false) && edge(&f) == "bottom";
    if !want {
        crate::dockbar::restore();
        return;
    }
    if let Some(r) = strip(a) {
        crate::dockbar::take(r);
    }
}

/// Where the window sits, and what the page is told about it.
fn place(a: &Rc<RefCell<App>>) {
    let Some((hwnd, page)) = WIN.with(|w| w.borrow().as_ref().map(|w| (w.hwnd, w.page.clone()))) else { return };
    let f = a.borrow().core.features.get();
    // (3.5.0) when the dock is the taskbar it owns the bottom strip, and the work area it just
    // shrank is the wrong place to measure from: the screen's own edge stays put
    let d0 = screen::primary();
    let wa = if crate::dockbar::reserved() { d0.bounds } else { d0.work_area };
    // (3.6.0) a preview popup is open: the window reaches up to hold it, and the bar stays put at
    // the bottom because the extra height only goes upward
    let h = height(&f) + PAD + PEEK.with(|p| p.get());
    let e = edge(&f);
    let y = if e == "island" { wa.y + UNDER_ISLAND } else { wa.y + wa.height - h - GAP };
    let b = screen::Rect { x: wa.x, y, width: wa.width, height: h };
    let d = screen::matching(b);
    let (px, py) = d.to_phys(b.x, b.y);
    unsafe {
        let _ = SetWindowPos(hwnd, Some(HWND_TOPMOST), px, py, (b.width * d.scale).round() as i32, (b.height * d.scale).round() as i32, SWP_NOACTIVATE);
    }
    page.event("dock-layout", json!({ "edge": e, "size": f["dockSize"].clone(), "height": height(&f), "peek": PEEK.with(|p| p.get()) }));
    capture(a);
}

/// Take the screen under the dock and hand it to the dock's page, which paints it through the same
/// filters the island's glass uses. Cheap: 1/3 scale, and the frame is only posted when it changed.
fn capture(a: &Rc<RefCell<App>>) {
    let Some((hwnd, page)) = WIN.with(|w| w.borrow().as_ref().map(|w| (w.hwnd, w.page.clone()))) else { return };
    let Some(env) = a.borrow().env.clone() else { return };
    let mut r = RECT::default();
    unsafe {
        if GetWindowRect(hwnd, &mut r).is_err() {
            return;
        }
    }
    let d = screen::rect_to_dip(r.left, r.top, r.right - r.left, r.bottom - r.top);
    let display = screen::matching(d);
    GLASS.with(|g| g.borrow_mut().capture(hwnd, &display, d.width, d.height, false, &env, &page.webview));
}

extern "system" fn wndproc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match m {
            WM_SIZE => {
                // the page fills the window; a resize that lands while the page is busy is retried
                let page = match WIN.with(|w| w.try_borrow().map(|w| w.as_ref().map(|w| w.page.clone()))) {
                    Ok(p) => p,
                    Err(_) => {
                        let _ = PostMessageW(Some(h), WM_SIZE, WPARAM(0), LPARAM(0));
                        None
                    }
                };
                if let Some(p) = page {
                    let mut r = RECT::default();
                    let _ = GetClientRect(h, &mut r);
                    let _ = p.controller.SetBounds(r);
                }
            }
            WM_DPICHANGED => {
                let r = &*(lp.0 as *const RECT);
                let _ = SetWindowPos(h, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE);
                if let Some(a) = app() {
                    place(&a);
                }
                return LRESULT(0);
            }
            WM_TIMER if wp.0 == T_GLASS => {
                if let Some(a) = app() {
                    capture(&a);
                }
            }
            WM_CLOSE => {
                hide();
                return LRESULT(0);
            }
            _ => {}
        }
        DefWindowProcW(h, m, wp, lp)
    }
}

fn create(a: &Rc<RefCell<App>>) -> Result<(), String> {
    let env = a.borrow().env.clone().ok_or("no WebView2")?;
    let hwnd = unsafe {
        let inst = GetModuleHandleW(None).map_err(|e| e.to_string())?;
        let cls = WNDCLASSW {
            lpfnWndProc: Some(wndproc),
            hInstance: HINSTANCE(inst.0),
            lpszClassName: w!("NovaIslandDock"),
            hCursor: LoadCursorW(None, IDC_ARROW).map_err(|e| e.to_string())?,
            ..Default::default()
        };
        RegisterClassW(&cls);
        // frameless, no taskbar button, on top, and it never takes the focus from what he is doing
        CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOREDIRECTIONBITMAP | WS_EX_NOACTIVATE,
            w!("NovaIslandDock"),
            w!("Finish Island Dock"),
            WS_POPUP,
            0,
            0,
            1,
            1,
            None,
            None,
            Some(HINSTANCE(inst.0)),
            None,
        )
        .map_err(|e| e.to_string())?
    };
    let mut r = RECT::default();
    unsafe {
        let _ = GetClientRect(hwnd, &mut r);
    }
    let pg = Rc::new(Page::create(&env, hwnd, r.right, r.bottom, Some(Bridge::Dock), |msg| {
        if let Some(a) = app() {
            crate::router::handle(&a, msg, crate::router::Src::Dock);
        }
    })?);
    pg.on_console(|line| nova_core::log::error(&format!("[dock] {line}")))?;
    pg.navigate(&format!("{}dock/index.html", nova_web::ORIGIN))?;
    WIN.with(|w| *w.borrow_mut() = Some(Win { hwnd, page: pg, shown: false }));
    Ok(())
}

/// Show the dock (making the window the first time), unless the setting is off.
pub fn show(a: &Rc<RefCell<App>>) {
    if !a.borrow().core.features.bool("dockOn") {
        return;
    }
    if WIN.with(|w| w.borrow().is_none()) {
        if let Err(e) = create(a) {
            nova_core::log::error(&format!("[dock] can't open: {e}"));
            return;
        }
    }
    sync_bar(a);
    place(a);
    WIN.with(|w| {
        if let Some(w) = w.borrow_mut().as_mut() {
            unsafe {
                let _ = ShowWindow(w.hwnd, SW_SHOWNOACTIVATE);
                let _ = SetWindowPos(w.hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
                let _ = SetTimer(Some(w.hwnd), T_GLASS, GLASS_MS, None);
            }
            w.shown = true;
        }
    });
}

/// Hide it, keeping the window: the next show is instant.
pub fn hide() {
    WIN.with(|w| {
        if let Some(w) = w.borrow_mut().as_mut() {
            unsafe {
                let _ = KillTimer(Some(w.hwnd), T_GLASS);
                let _ = ShowWindow(w.hwnd, SW_HIDE);
            }
            w.shown = false;
        }
    });
}

pub fn visible() -> bool {
    WIN.with(|w| w.borrow().as_ref().is_some_and(|w| w.shown))
}

/// (3.6.3) The dock's own page, so the router can answer an invoke where it was asked. Without
/// this the dock's answers were computed and then dropped: the page saw every question time out,
/// so the app tiles, the prayer and the weather had nothing to draw and no error to show.
pub fn page() -> Option<Rc<Page>> {
    WIN.with(|w| w.borrow().as_ref().map(|w| w.page.clone()))
}

pub fn toggle(a: &Rc<RefCell<App>>) {
    if visible() {
        hide();
    } else {
        show(a);
    }
}

/// A setting that decides where or how big the dock is has changed.
pub fn apply(a: &Rc<RefCell<App>>) {
    if !a.borrow().core.features.bool("dockOn") {
        crate::dockbar::restore();
        hide();
        return;
    }
    sync_bar(a);
    if visible() {
        place(a);
    }
}

/// A feature changed: the dock's page hears it at once (the countdown, the theme, its own four).
pub fn features_event(f: &Value) {
    if let Some(page) = WIN.with(|w| w.borrow().as_ref().map(|w| w.page.clone())) {
        page.event("features", f.clone());
    }
}

/// The island opened or closed (renderer.js, on every mode change): the dock steps out of the way
/// while the island is open, and comes back afterwards if it was on screen.
pub fn island_mode(a: &Rc<RefCell<App>>, mode: &str) {
    let open = mode == "expanded" || mode == "peek" || mode == "compact" || mode == "toast" || mode == "reminder" || mode == "scene";
    let was = ISLAND_OPEN.with(|c| c.replace(open));
    if open == was {
        return;
    }
    if open {
        let had = visible();
        RETURN.with(|c| c.set(had));
        if had {
            hide();
        }
    } else if RETURN.with(|c| c.replace(false)) {
        show(a);
    }
}

/// Messages from the dock page (dock/preload.js).
pub fn channel(a: &Rc<RefCell<App>>, channel: &str, args: &[Value]) -> Option<Value> {
    match channel {
        // the pointer left and the auto-hide time ran out
        "dock-hide" => {
            hide();
            None
        }
        // the page has drawn itself: place it now that it knows its own height
        "dock-ready" => {
            place(a);
            None
        }
        // the page reads the same features the island does (the 12/24-hour clock, its own four)
        "features-get" => Some(a.borrow().core.features.get()),
        // (3.6.0) the bar's own readings: the battery the island already tracks, and the speaker's
        // volume and mute straight from the device, so the tray never shows a number it invented
        "dock-status" => {
            let (pct, ac) = a.borrow().glass.battery;
            let volume = nova_sys::audio::volume().ok();
            let muted = nova_sys::audio::muted().unwrap_or(false);
            Some(json!({ "battery": pct, "charging": ac, "volume": volume, "muted": muted }))
        }
        // the speaker in the tray: mute and back. The device's own volume, no second control.
        "dock-mute" => {
            let muted = nova_sys::audio::muted().unwrap_or(false);
            let ok = nova_sys::audio::set_mute(!muted).is_ok();
            Some(json!({ "ok": ok, "muted": !muted, "volume": nova_sys::audio::volume().ok() }))
        }
        // the rocket and the connection in the tray: the island comes down, where its own quick
        // actions and views are. Hidden first (the tray menu's own show), then shown.
        "dock-island" => {
            let mut s = a.borrow_mut();
            if s.core.user_hidden {
                s.core.user_hidden = false;
            }
            s.core.update_visibility();
            None
        }
        // (3.6.0) the page opens or closes a preview popup: give it the room it asks for, and take
        // the room back when it closes. Clamped so a bad number can't make a window off-screen.
        "dock-peek" => {
            let on = args.first().and_then(|v| v.get("on")).and_then(Value::as_bool).unwrap_or(false);
            let want = args.first().and_then(|v| v.get("h")).and_then(Value::as_f64).unwrap_or(0.0);
            let want = if on { want.clamp(0.0, 320.0) } else { 0.0 };
            if (PEEK.with(|p| p.get()) - want).abs() > 0.5 {
                PEEK.with(|p| p.set(want));
                place(a);
            }
            Some(json!({ "peek": PEEK.with(|p| p.get()) }))
        }
        // the page asks where it is and how big, in case it loaded after a change
        "dock-state" => {
            let f = a.borrow().core.features.get();
            Some(json!({ "edge": edge(&f), "size": f["dockSize"].clone(), "height": height(&f) }))
        }
        // (3.6.4) the tray's own two: the Downloads folder Windows knows, and the recycle bin.
        // Both open the real thing through the shell, so neither is a button that does nothing.
        "dock-downloads" => Some(json!({ "ok": open_shell(&nova_services::downloads::downloads_folder()) })),
        "dock-trash" => Some(json!({ "ok": open_shell("shell:RecycleBinFolder") })),
        _ => None,
    }
}

/// Open a folder (or a shell: target) in Explorer. True when the shell took it.
fn open_shell(target: &str) -> bool {
    !target.is_empty() && std::process::Command::new("explorer.exe").arg(target).spawn().is_ok()
}
