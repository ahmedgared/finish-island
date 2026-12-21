//! (3.5.0) The dock as the taskbar: the strip it reserves at the edge of the work area, and the
//! real taskbar it puts out of the way while it is on.
//!
//! Reserving is the supported way to make maximised windows stop above the dock: ABM_NEW once,
//! ABM_SETPOS whenever the strip moves or changes size, ABM_REMOVE when the dock lets go. Windows
//! frees the strip when the window that owns it is destroyed, but a hung process can hold it, so
//! the app removes it on every path out and a watchdog removes it if the process dies.
//!
//! The real taskbar is put on auto-hide (ABM_SETSTATE) rather than hidden with ShowWindow: it is
//! the supported knob, and the safe one - if anything dies, the taskbar is still one pointer move
//! away instead of gone.
use std::sync::atomic::{AtomicBool, Ordering};

use windows::{
    core::{HSTRING, PCWSTR},
    Win32::{
        Foundation::{CloseHandle, HWND, LPARAM, RECT},
        System::Threading::{OpenProcess, WaitForSingleObject, INFINITE, PROCESS_SYNCHRONIZE},
        UI::{
            Shell::{SHAppBarMessage, ABE_BOTTOM, ABM_GETSTATE, ABM_NEW, ABM_REMOVE, ABM_SETPOS, ABM_SETSTATE, APPBARDATA, ABS_AUTOHIDE},
            WindowsAndMessaging::FindWindowW,
        },
    },
};

/// The strip is ours right now.
static OURS: AtomicBool = AtomicBool::new(false);

fn data(hwnd: HWND) -> APPBARDATA {
    APPBARDATA { cbSize: std::mem::size_of::<APPBARDATA>() as u32, hWnd: hwnd, ..Default::default() }
}

/// Take `rect` (physical pixels) at the bottom of the screen: the work area shrinks by it, so a
/// maximised window stops above the dock. True when Windows took it.
pub fn reserve(hwnd: HWND, rect: RECT) -> bool {
    unsafe {
        if !OURS.load(Ordering::Relaxed) {
            let mut abd = data(hwnd);
            if SHAppBarMessage(ABM_NEW, &mut abd) == 0 {
                return false;
            }
            OURS.store(true, Ordering::Relaxed);
        }
        let mut abd = data(hwnd);
        abd.uEdge = ABE_BOTTOM;
        abd.rc = rect;
        SHAppBarMessage(ABM_SETPOS, &mut abd) != 0
    }
}

/// Let the strip go: the work area goes back to what it was. Safe to call when we never took it.
pub fn release(hwnd: HWND) -> bool {
    if !OURS.swap(false, Ordering::Relaxed) {
        return true;
    }
    unsafe {
        let mut abd = data(hwnd);
        SHAppBarMessage(ABM_REMOVE, &mut abd) != 0
    }
}

pub fn reserved() -> bool {
    OURS.load(Ordering::Relaxed)
}

fn tray() -> Option<HWND> {
    unsafe { FindWindowW(&HSTRING::from("Shell_TrayWnd"), PCWSTR::null()).ok() }
}

/// Is the real taskbar on auto-hide right now?
pub fn taskbar_autohide() -> bool {
    let Some(t) = tray() else { return false };
    unsafe {
        let mut abd = data(t);
        SHAppBarMessage(ABM_GETSTATE, &mut abd) as u32 & ABS_AUTOHIDE != 0
    }
}

/// Put the real taskbar on auto-hide (`on`) or back the way it was. False when there is no taskbar
/// to ask, which is the one case the app must not treat as done.
pub fn set_taskbar_autohide(on: bool) -> bool {
    let Some(t) = tray() else { return false };
    unsafe {
        let mut abd = data(t);
        abd.lParam = LPARAM((if on { ABS_AUTOHIDE } else { 0 }) as isize);
        SHAppBarMessage(ABM_SETSTATE, &mut abd) != 0
    }
}

/// Wait for another process to end (the watchdog's whole job). False when the handle is refused.
pub fn wait_for(pid: u32) -> bool {
    unsafe {
        let Ok(h) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) else { return false };
        let _ = WaitForSingleObject(h, INFINITE);
        let _ = CloseHandle(h);
        true
    }
}
