//! (3.3.50) The taskbar, tinted to match the island's theme.
//!
//! Two layers: the composition attribute on the taskbar window itself (undocumented, live, cleared
//! by us), and the documented per-user registry values (colour mode and transparency). The original
//! values are saved before the first change and written back when the toggle goes off, when the app
//! closes, and at the next start if it closed badly. The bar is never hidden.
use serde_json::{json, Value};
use std::process::Command;
use windows::{
    core::HSTRING,
    Win32::{
        Foundation::HWND,
        System::LibraryLoader::{GetModuleHandleW, GetProcAddress},
        UI::WindowsAndMessaging::FindWindowW,
    },
};

const PERSONALIZE: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";

fn state_path() -> std::path::PathBuf {
    let base = std::env::var_os("APPDATA").map(std::path::PathBuf::from).unwrap_or_default();
    base.join("dynamic-nova").join("taskbar-theme.json")
}

fn reg_query(name: &str) -> Option<u32> {
    let out = Command::new("reg").args(["query", PERSONALIZE, "/v", name]).output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    let line = text.lines().find(|l| l.contains(name))?;
    let raw = line.split_whitespace().last()?;
    u32::from_str_radix(raw.trim_start_matches("0x"), 16).ok()
}

fn reg_set(name: &str, value: u32) -> bool {
    Command::new("reg")
        .args(["add", PERSONALIZE, "/v", name, "/t", "REG_DWORD", "/d", &value.to_string(), "/f"])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// What Windows has now, and whether a theme is applied.
pub fn current() -> Value {
    let saved: Option<Value> = std::fs::read_to_string(state_path()).ok().and_then(|s| serde_json::from_str(&s).ok());
    json!({
        "light": reg_query("SystemUsesLightTheme"),
        "transparency": reg_query("EnableTransparency"),
        "applied": saved.is_some(),
    })
}

#[repr(C)]
struct AccentPolicy {
    state: u32,
    flags: u32,
    gradient: u32,
    animation: u32,
}

#[repr(C)]
struct CompAttr {
    attrib: u32,
    pv: *mut core::ffi::c_void,
    size: usize,
}

unsafe fn swca() -> Option<unsafe extern "system" fn(HWND, *mut CompAttr) -> i32> {
    let user32 = GetModuleHandleW(&HSTRING::from("user32.dll")).ok()?;
    let proc = GetProcAddress(user32, windows::core::PCSTR(b"SetWindowCompositionAttribute\0".as_ptr()))?;
    Some(std::mem::transmute(proc))
}

fn tray() -> Option<HWND> {
    let h = unsafe { FindWindowW(&HSTRING::from("Shell_TrayWnd"), windows::core::PCWSTR::null()) }.ok()?;
    if h.0.is_null() { None } else { Some(h) }
}

/// Paint (or clear, with state 0) the tint on the taskbar window. Best-effort by design.
fn paint(state: u32, argb: u32) -> bool {
    let Some(h) = tray() else { return false };
    unsafe {
        let Some(f) = swca() else { return false };
        let mut policy = AccentPolicy { state, flags: if state == 4 { 2 } else { 0 }, gradient: argb, animation: 0 };
        let mut data = CompAttr {
            attrib: 19, // WCA_ACCENT_POLICY
            pv: &mut policy as *mut _ as *mut core::ffi::c_void,
            size: std::mem::size_of::<AccentPolicy>(),
        };
        f(h, &mut data) != 0
    }
}

/// Turn the theme's bar on: colour mode, transparency, and the tint itself.
pub fn apply(light: bool, transparency: bool, rgb: (u8, u8, u8)) -> Value {
    let path = state_path();
    if !path.exists() {
        let original = json!({
            "SystemUsesLightTheme": reg_query("SystemUsesLightTheme"),
            "EnableTransparency": reg_query("EnableTransparency"),
        });
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(&path, json!({ "original": original }).to_string());
    }
    let ok_mode = reg_set("SystemUsesLightTheme", if light { 1 } else { 0 });
    let ok_tr = reg_set("EnableTransparency", if transparency { 1 } else { 0 });
    let argb = (0x99u32 << 24) | ((rgb.2 as u32) << 16) | ((rgb.1 as u32) << 8) | rgb.0 as u32;
    let tinted = paint(4, argb);
    json!({ "ok": ok_mode && ok_tr, "tint": tinted, "registry": ok_mode && ok_tr })
}

/// Put the taskbar back exactly as it was, and drop the marker.
pub fn restore() -> bool {
    let _ = paint(0, 0);
    let path = state_path();
    let Ok(text) = std::fs::read_to_string(&path) else { return true };
    let Ok(saved) = serde_json::from_str::<Value>(&text) else { return false };
    let original = &saved["original"];
    let mut ok = true;
    for (name, value) in [
        ("SystemUsesLightTheme", original["SystemUsesLightTheme"].as_u64()),
        ("EnableTransparency", original["EnableTransparency"].as_u64()),
    ] {
        if let Some(v) = value {
            ok &= reg_set(name, v as u32);
        }
    }
    let _ = std::fs::remove_file(&path);
    ok
}

/// Called once at start: if the last run left a theme applied (a crash), put the bar back first.
pub fn restore_if_stale() -> bool {
    if state_path().exists() {
        return restore();
    }
    true
}
