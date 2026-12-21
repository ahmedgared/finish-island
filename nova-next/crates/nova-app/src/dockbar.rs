//! (3.5.0) The dock as the taskbar, the part that has to survive: the strip it reserves and the
//! real Windows taskbar it puts on auto-hide, with three ways back.
//!
//! 1. The normal one: turning the setting off, or quitting, puts both back.
//! 2. A marker file, written before the taskbar is touched. A run that finds it puts the taskbar
//!    back before it does anything else, so a crash and a restart heal themselves.
//! 3. A watchdog: this same exe, started with `--restore-taskbar <pid> <prior>`, holds a handle to
//!    this process and puts the taskbar back the moment it dies - crash, kill or update included.
//!
//! The strip is the dock's, not its window's: it stays taken while the island has the dock out of
//! sight, so windows do not jump every time the island opens and closes.
use std::{cell::Cell, path::PathBuf};

use windows::Win32::Foundation::RECT;

thread_local! {
    /// The strip is ours, and the taskbar is ours to put back.
    static TAKEN: Cell<bool> = const { Cell::new(false) };
    /// What the taskbar was doing before we touched it (auto-hide on or off).
    static PRIOR: Cell<bool> = const { Cell::new(false) };
}

fn marker() -> PathBuf {
    crate::data_dir().join("taskbar-guard.txt")
}

/// Take the strip and put the real taskbar on auto-hide. Called while the dock is on, at the
/// bottom, with the setting on - and again on every move, which only re-places the strip.
pub fn take(rect: RECT) {
    let Some(hwnd) = crate::dock::hwnd() else { return };
    if !TAKEN.with(|t| t.get()) {
        let prior = nova_sys::appbar::taskbar_autohide();
        PRIOR.with(|p| p.set(prior));
        // the marker first: if this process dies on the next line, the next run still restores
        let _ = std::fs::write(marker(), if prior { "1" } else { "0" });
        watchdog();
        TAKEN.with(|t| t.set(true));
    }
    if !nova_sys::appbar::reserve(hwnd, rect) {
        nova_core::log::write("TASKBAR", "the strip was refused; the dock floats as before");
        return;
    }
    nova_sys::appbar::set_taskbar_autohide(true);
}

/// The strip is ours right now: the dock measures from the screen's edge instead of the work area
/// it just shrank.
pub fn reserved() -> bool {
    nova_sys::appbar::reserved()
}

/// Put both back. Safe anywhere, including when nothing was taken.
pub fn restore() {
    if let Some(hwnd) = crate::dock::hwnd() {
        nova_sys::appbar::release(hwnd);
    }
    if TAKEN.with(|t| t.replace(false)) {
        nova_sys::appbar::set_taskbar_autohide(PRIOR.with(|p| p.get()));
        let _ = std::fs::remove_file(marker());
    }
}

/// A run that starts and finds the marker knows the last one did not put the taskbar back.
pub fn heal_on_start() {
    let Ok(s) = std::fs::read_to_string(marker()) else { return };
    nova_sys::appbar::set_taskbar_autohide(s.trim() == "1");
    let _ = std::fs::remove_file(marker());
    nova_core::log::write("TASKBAR", "the taskbar was put back after a run that did not finish");
}

/// The watchdog: our own exe, waiting for us to end. It reads the marker too, so a clean exit -
/// which removes it - leaves the watchdog with nothing to do.
fn watchdog() {
    let Ok(exe) = std::env::current_exe() else { return };
    let pid = std::process::id().to_string();
    let prior = if PRIOR.with(|p| p.get()) { "1" } else { "0" };
    let _ = std::process::Command::new(exe).args(["--restore-taskbar", &pid, prior]).spawn();
}

/// The watchdog's own run: wait for `pid`, then put the taskbar back if the marker is still there.
pub fn guard(pid: u32, prior: bool) -> ! {
    if pid != 0 {
        nova_sys::appbar::wait_for(pid);
    }
    if std::fs::read_to_string(marker()).is_ok() {
        nova_sys::appbar::set_taskbar_autohide(prior);
        let _ = std::fs::remove_file(marker());
    }
    std::process::exit(0)
}
