//! (1.8.7) Where on the taskbar the Nova strip may sit (Settings › Show on the taskbar). Kept
//! apart from the drawing.
//!
//! - Windows 11 with the icons centred: from the Widgets (weather) button's right edge, or the
//!   taskbar's left, to the first centred icon (Start).
//! - Windows 10, or icons on the left: right-aligned against the notification area.
//!
//! The taskbar's buttons are found with UI Automation on a thread of their own, every few seconds
//! and only while the strip is on (WANTED).
use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    time::Duration,
};

use windows::{
    core::{BSTR, HSTRING, PCWSTR},
    Win32::{
        Foundation::RECT,
        System::{
            Com::{CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED},
            Registry::{RegGetValueW, HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_DWORD, RRF_RT_REG_SZ},
            Variant::VARIANT,
        },
        UI::{
            Accessibility::*,
            HiDpi::GetDpiForWindow,
            Shell::{SHAppBarMessage, ABM_GETSTATE, APPBARDATA},
            WindowsAndMessaging::{FindWindowExW, FindWindowW, GetWindowRect, IsWindowVisible},
        },
    },
};

/// Something needs the slot (the strip is on).
pub static WANTED: AtomicBool = AtomicBool::new(false);

/// (3.3.12) where the strip goes, from Settings › General › Taskbar strip: 0 beside the clock (the
/// notification area), 1 beside Start.
static PLACE_START: AtomicBool = AtomicBool::new(false);

pub fn set_place(start: bool) {
    PLACE_START.store(start, Ordering::Relaxed);
}

fn at_start() -> bool {
    PLACE_START.load(Ordering::Relaxed)
}


/// (3.3.65) The primary taskbar's own rect, in physical pixels, when it is there and horizontal.
/// Kept separate from `find`: `find` needs UI Automation on Windows 11 with centred icons and
/// returns None without it, and this question ("is there a taskbar at the bottom of this display")
/// must be answerable without any of that.
pub fn bar() -> Option<RECT> {
    unsafe {
        let tray = FindWindowW(&HSTRING::from("Shell_TrayWnd"), PCWSTR::null()).ok()?;
        if !IsWindowVisible(tray).as_bool() {
            return None;
        }
        let mut tb = RECT::default();
        GetWindowRect(tray, &mut tb).ok()?;
        if tb.right - tb.left <= tb.bottom - tb.top {
            return None; // a taskbar on a screen's side
        }
        Some(tb)
    }
}

/// The free part of the primary taskbar, in physical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slot {
    pub taskbar: RECT,
    /// the strip goes between these (x)
    pub x_min: i32,
    pub x_max: i32,
    /// true: against x_max (beside the tray); false: against x_min (after the weather)
    pub at_end: bool,
    /// the taskbar's DPI
    pub dpi: u32,
    /// Windows' taskbar in its light theme
    pub light: bool,
}

fn reg_dword(root: HKEY, key: &str, name: &str) -> Option<u32> {
    let mut v = 0u32;
    let mut size = 4u32;
    unsafe { RegGetValueW(root, &HSTRING::from(key), &HSTRING::from(name), RRF_RT_REG_DWORD, None, Some(&mut v as *mut u32 as *mut _), Some(&mut size)) }.ok().ok()?;
    Some(v)
}

fn windows_build() -> u32 {
    let mut buf = [0u16; 32];
    let mut size = (buf.len() * 2) as u32;
    let ok = unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, &HSTRING::from(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion"), &HSTRING::from("CurrentBuildNumber"), RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr() as *mut _), Some(&mut size)) }.is_ok();
    if !ok {
        return 0;
    }
    String::from_utf16_lossy(&buf).trim_end_matches('\0').parse().unwrap_or(0)
}

fn element_rect(uia: &IUIAutomation, root: &IUIAutomationElement, id: &str) -> Option<RECT> {
    unsafe {
        let cond = uia.CreatePropertyCondition(UIA_AutomationIdPropertyId, &VARIANT::from(BSTR::from(id))).ok()?;
        let e = root.FindFirst(TreeScope_Descendants, &cond).ok()?;
        let r = e.CurrentBoundingRectangle().ok()?;
        (r.right > r.left).then_some(r)
    }
}

fn element_rect_by_class(uia: &IUIAutomation, root: &IUIAutomationElement, class: &str) -> Option<RECT> {
    unsafe {
        let cond = uia.CreatePropertyCondition(UIA_ClassNamePropertyId, &VARIANT::from(BSTR::from(class))).ok()?;
        let e = root.FindFirst(TreeScope_Descendants, &cond).ok()?;
        let r = e.CurrentBoundingRectangle().ok()?;
        (r.right > r.left).then_some(r)
    }
}

/// The right edge of the right-most button left of `limit`: the open apps on the taskbar. A rect
/// that reaches past the tray is the task list itself (it can cover the whole bar), not a button.
fn apps_right(uia: &IUIAutomation, root: &IUIAutomationElement, limit: i32) -> Option<i32> {
    unsafe {
        let cond = uia.CreatePropertyCondition(UIA_ControlTypePropertyId, &VARIANT::from(UIA_ButtonControlTypeId.0)).ok()?;
        let list = root.FindAll(TreeScope_Descendants, &cond).ok()?;
        let n = list.Length().unwrap_or(0);
        let mut best: Option<i32> = None;
        for i in 0..n.min(80) {
            let Ok(e) = list.GetElement(i) else { continue };
            let Ok(r) = e.CurrentBoundingRectangle() else { continue };
            if r.right <= r.left || r.right >= limit {
                continue;
            }
            best = Some(best.map_or(r.right, |b: i32| b.max(r.right)));
        }
        best
    }
}

/// The slot now, or None when there's no taskbar to sit on (hidden, auto-hide, on a side).
pub fn find(uia: Option<&IUIAutomation>) -> Option<Slot> {
    unsafe {
        let tray = FindWindowW(&HSTRING::from("Shell_TrayWnd"), PCWSTR::null()).ok()?;
        if !IsWindowVisible(tray).as_bool() {
            return None;
        }
        let mut tb = RECT::default();
        GetWindowRect(tray, &mut tb).ok()?;
        // a taskbar on a screen's side: not in this version
        if tb.bottom - tb.top > tb.right - tb.left {
            return None;
        }
        // auto-hide: the strip would float over the desktop when the taskbar slides away
        let mut abd = APPBARDATA { cbSize: std::mem::size_of::<APPBARDATA>() as u32, hWnd: tray, ..Default::default() };
        if SHAppBarMessage(ABM_GETSTATE, &mut abd) & 1 != 0 {
            return None;
        }
        let dpi = GetDpiForWindow(tray).max(96);
        let light = reg_dword(HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize", "SystemUsesLightTheme") == Some(1);
        let pad = (6 * dpi / 96) as i32;
        let win11 = windows_build() >= 22000;
        let centred = win11 && reg_dword(HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced", "TaskbarAl") != Some(0);
        // (3.3.10) where the strip sits: against the notification area, on its left, as the
        // left-aligned taskbar always had it. With centred icons that is the clear stretch between
        // the last open app and the tray; when the apps have taken it, the gap left of Start (where
        // the strip used to sit) is used instead.
        let notify = FindWindowExW(Some(tray), None, &HSTRING::from("TrayNotifyWnd"), PCWSTR::null()).ok();
        let mut nr = RECT::default();
        let tray_left = match notify {
            Some(n) if GetWindowRect(n, &mut nr).is_ok() && nr.right > nr.left => Some(nr.left),
            _ => None,
        };
        // the room the strip needs to say anything at all
        let min_room = (150 * dpi / 96) as i32;
        // (3.3.11) beside the tray it is enough to show the eyes and a little: the strip itself drops
        // its text when the room is short, and it must not fall back to the left of Start for that
        let tray_min_room = (90 * dpi / 96) as i32;
        // (3.3.12) two places, and Settings › General › Taskbar strip picks which: beside the clock
        // (against the notification area) or beside Start. The other one is the fallback when the
        // chosen place has no room.
        let mut clock: Option<Slot> = None;
        let mut by_start: Option<Slot> = None;
        if centred {
            if let Some(uia) = uia {
                if let Ok(root) = uia.ElementFromHandle(tray) {
                    let start = element_rect(uia, &root, "StartButton");
                    let widgets = element_rect(uia, &root, "WidgetsButton");
                    // no weather button: a clear gap from the screen's edge, not glued to it
                    let edge = (16 * dpi / 96) as i32;
                    if let Some(tray_left) = tray_left {
                        // the open apps' buttons, so the strip keeps clear of them
                        let x_max = tray_left - pad;
                        let apps = apps_right(uia, &root, x_max)
                            .or_else(|| element_rect_by_class(uia, &root, "MSTaskListWClass").map(|t| t.right).filter(|r| *r < x_max));
                        let x_min = apps.map(|r| r + pad).or_else(|| start.map(|s| s.right + pad)).unwrap_or(tb.left + (300 * dpi / 96) as i32);
                        if x_max - x_min >= tray_min_room {
                            clock = Some(Slot { taskbar: tb, x_min, x_max, at_end: true, dpi, light });
                        }
                    }
                    if let Some(s) = start {
                        let x_min = widgets.map(|w| w.right + pad).unwrap_or(tb.left + edge);
                        if s.left - pad - x_min >= min_room {
                            by_start = Some(Slot { taskbar: tb, x_min, x_max: s.left - pad, at_end: false, dpi, light });
                        }
                    }
                }
            }
        } else {
            // icons on the left: the notification area is the clock's place, and the same stretch of
            // the bar read from its other end is Start's
            let end = tray_left.unwrap_or(tb.right - (200 * dpi / 96) as i32);
            clock = Some(Slot { taskbar: tb, x_min: tb.left + (300 * dpi / 96) as i32, x_max: end - pad, at_end: true, dpi, light });
            by_start = Some(Slot { taskbar: tb, x_min: tb.left + (300 * dpi / 96) as i32, x_max: end - pad, at_end: false, dpi, light });
        }
        if at_start() {
            by_start.or(clock)
        } else {
            clock.or(by_start)
        }
    }
}

/// (3.3.99) The slot as the strip uses it. UI Automation's answer for the taskbar wobbles: the same
/// taskbar read a second apart came back 341 wide, then 358, then empty, then 341 again, and every
/// one of those moved the strip and wrote a line to the log. A real change (an app opened, the
/// taskbar's DPI changed, the place switched) is taken at once; a few pixels of wobble is not a
/// change at all; and the taskbar disappearing is believed only after two reads say so.
pub struct Debounce {
    accepted: Option<Slot>,
    candidate: Option<Option<Slot>>,
}

/// how far a read may wander and still be the same taskbar (a px of rounding, a border)
const JITTER: i32 = 24;

impl Debounce {
    pub fn new() -> Self {
        Self { accepted: None, candidate: None }
    }

    /// One read: `Some(slot)` when the strip should move to it (and `None` inside when there is no
    /// taskbar to sit on), `None` when this read changes nothing.
    pub fn push(&mut self, read: Option<Slot>) -> Option<Option<Slot>> {
        if read == self.accepted {
            self.candidate = None;
            return None;
        }
        let material = match (&read, &self.accepted) {
            (Some(a), Some(b)) => {
                a.dpi != b.dpi
                    || a.at_end != b.at_end
                    || a.light != b.light
                    || (a.x_min - b.x_min).abs() > JITTER
                    || (a.x_max - b.x_max).abs() > JITTER
            }
            // appearing or disappearing: never on one read
            _ => false,
        };
        if material {
            self.accepted = read;
            self.candidate = None;
            return Some(read);
        }
        if self.candidate == Some(read) {
            self.accepted = read;
            self.candidate = None;
            return Some(read);
        }
        self.candidate = Some(read);
        None
    }

    pub fn accepted(&self) -> Option<Slot> {
        self.accepted
    }
}

impl Default for Debounce {
    fn default() -> Self {
        Self::new()
    }
}

/// The slot, kept current on its own thread while WANTED (every 3 s: centred icons move as apps
/// open and close; UI Automation isn't asked when the strip is off).
pub fn spawn() -> Arc<Mutex<Option<Slot>>> {
    let latest = Arc::new(Mutex::new(None));
    let out = latest.clone();
    std::thread::Builder::new()
        .name("nova-taskbar".into())
        .spawn(move || {
            unsafe {
                let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            }
            let uia: Option<IUIAutomation> = unsafe { CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER).ok() };
            if let Some(u2) = uia.as_ref().and_then(|u| windows::core::Interface::cast::<IUIAutomation2>(u).ok()) {
                unsafe {
                    let _ = u2.SetConnectionTimeout(1000);
                    let _ = u2.SetTransactionTimeout(1000);
                }
            }
            // (3.3.99) only a change the debounce accepts is published: a wobbling read never
            // reaches the strip, so it never moves it and never writes a line to the log
            let mut deb = Debounce::new();
            loop {
                if WANTED.load(std::sync::atomic::Ordering::Relaxed) {
                    if let Some(slot) = deb.push(find(uia.as_ref())) {
                        *out.lock().unwrap() = slot;
                    }
                    std::thread::sleep(Duration::from_secs(2));
                } else {
                    *out.lock().unwrap() = None;
                    deb = Debounce::new();
                    std::thread::sleep(Duration::from_secs(1));
                }
            }
        })
        .expect("nova-taskbar thread");
    latest
}

#[cfg(test)]
mod debounce_tests {
    use super::*;
    use windows::Win32::Foundation::RECT;

    fn slot(x_min: i32, x_max: i32) -> Slot {
        Slot { taskbar: RECT { left: 0, top: 1000, right: 1920, bottom: 1040 }, x_min, x_max, at_end: true, dpi: 96, light: false }
    }

    #[test]
    fn the_reported_wobble_never_moves_the_strip() {
        // what his log showed, several times a minute: 341, 358, 341, nothing, 341
        let mut d = Debounce::new();
        assert_eq!(d.push(Some(slot(164, 341))).map(|s| s.map(|v| v.x_max)), Some(Some(341)));
        assert_eq!(d.push(Some(slot(164, 358))), None, "17 px is the same taskbar");
        assert_eq!(d.push(Some(slot(164, 341))), None);
        assert_eq!(d.push(None), None, "one empty read is not the taskbar going away");
        assert_eq!(d.push(Some(slot(164, 341))), None);
        assert_eq!(d.accepted().map(|s| s.x_max), Some(341), "the strip never moved");
    }

    #[test]
    fn a_real_change_is_taken_at_once() {
        // an app opened: the apps' right edge moved 200 px
        let mut d = Debounce::new();
        assert!(d.push(Some(slot(164, 341))).is_some());
        assert_eq!(d.push(Some(slot(364, 541))).map(|s| s.map(|v| v.x_min)), Some(Some(364)));
    }

    #[test]
    fn the_taskbar_going_away_is_believed_after_two_reads() {
        let mut d = Debounce::new();
        assert!(d.push(Some(slot(164, 341))).is_some());
        assert_eq!(d.push(None), None);
        assert_eq!(d.push(None).map(|s| s.is_none()), Some(true), "two reads in a row: it really went");
    }

    #[test]
    fn the_place_and_the_dpi_are_taken_at_once() {
        let mut d = Debounce::new();
        assert!(d.push(Some(slot(164, 341))).is_some());
        let mut other = slot(164, 341);
        other.at_end = false;
        assert!(d.push(Some(other)).is_some());
    }
}
