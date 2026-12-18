//! (3.3.38) Game mode: a window in front that covers its whole monitor, and is not ours, is a game.
//!
//! Fullscreen is the whole signal - no game is identified by name, nothing is hooked or injected
//! into another process, and nothing reads another program's memory. The foreground window is
//! looked at twice a second from the tick the cursor poll already runs on, which is cheap enough
//! to leave running while a game has the machine: one GetForegroundWindow, one rect, one compare.
use std::time::{Duration, Instant};

#[cfg(windows)]
use windows::Win32::{
    Foundation::{HWND, RECT},
    Graphics::Gdi::{GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST},
    System::Threading::GetCurrentProcessId,
    UI::WindowsAndMessaging::{
        GetClassNameW, GetForegroundWindow, GetWindowLongW, GetWindowRect, GetWindowThreadProcessId, IsWindowVisible, GWL_EXSTYLE, WS_EX_TOOLWINDOW,
    },
};

/// How often the front window is looked at. Two seconds is the whole cost of the feature.
const EVERY_MS: u64 = 2000;

pub struct Watch {
    pub on: bool,
    last: Instant,
}

impl Watch {
    pub fn new() -> Watch {
        Watch { on: false, last: Instant::now() - Duration::from_millis(EVERY_MS) }
    }

    /// Some(new state) when it changed, so the caller only speaks when there is news.
    pub fn poll(&mut self) -> Option<bool> {
        if self.last.elapsed() < Duration::from_millis(EVERY_MS) {
            return None;
        }
        self.last = Instant::now();
        let now = fullscreen_foreground();
        if now == self.on {
            return None;
        }
        self.on = now;
        Some(now)
    }
}

#[cfg(windows)]
fn fullscreen_foreground() -> bool {
    unsafe {
        let h: HWND = GetForegroundWindow();
        if h.0.is_null() || !IsWindowVisible(h).as_bool() {
            return false;
        }
        // our own windows are never the game (the island, Settings, the mini player, a menu)
        let (mut ours, mut theirs) = (0u32, 0u32);
        GetWindowThreadProcessId(h, Some(&mut theirs));
        ours = GetCurrentProcessId();
        if ours == theirs {
            return false;
        }
        // tool windows, and the shell's own windows, are not games
        let ex = GetWindowLongW(h, GWL_EXSTYLE) as u32;
        if ex & WS_EX_TOOLWINDOW.0 != 0 {
            return false;
        }
        let mut buf = [0u16; 128];
        let n = GetClassNameW(h, &mut buf);
        let class = String::from_utf16_lossy(&buf[..n.max(0) as usize]);
        if matches!(class.as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" | "Windows.UI.Core.CoreWindow") {
            return false;
        }
        let mon = MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST);
        let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        if !GetMonitorInfoW(mon, &mut mi).as_bool() {
            return false;
        }
        let mut r = RECT::default();
        if GetWindowRect(h, &mut r).is_err() {
            return false;
        }
        // the monitor's own rectangle, with a pixel of slack for borderless windows
        let m = mi.rcMonitor;
        r.left <= m.left + 1 && r.top <= m.top + 1 && r.right >= m.right - 1 && r.bottom >= m.bottom - 1
    }
}

#[cfg(not(windows))]
fn fullscreen_foreground() -> bool {
    false
}
