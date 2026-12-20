//! (3.3.50) The taskbar, tinted to match the island's theme.
//!
//! (3.3.100) Two things were wrong and are fixed here:
//!
//! - The colour came from Windows' own acrylic, not from the theme. `SetWindowCompositionAttribute`
//!   with `ACCENT_ENABLE_ACRYLICBLURBEHIND` (state 4) ignores the colour it is given: it asks the
//!   shell's acrylic material, which follows the system colour mode. So the bar went pale grey while
//!   the theme was dark. The tint is now `ACCENT_ENABLE_GRADIENT` (state 1), which paints exactly the
//!   ARGB it is handed: the theme's own surface, at an alpha the transparency switch chooses.
//! - The light/dark sense came from a CSS class on the settings page, and it was wrong for his
//!   theme, so the bar was told to be light. The sense is now computed here from the colour itself
//!   (its luminance), so the bar's colour and its mode can never disagree.
//!
//! The bar's glyphs follow the system colour mode, so the mode is set to match the theme (light
//! theme: light glyphs on a light bar; dark theme: light glyphs on a dark bar) and the original value
//! is saved and put back when the toggle goes off, when the app closes, and at the next start if it
//! closed badly. Windows' own transparency switch and accent colour are never written: transparency
//! is the alpha of our own tint, so the two cannot fight. The bar is never hidden.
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
///
/// (3.3.100) state 1 is ACCENT_ENABLE_GRADIENT: it uses the ARGB it is given. State 4 (acrylic) does
/// not, which is how a dark theme ended up with a pale grey bar.
fn paint(state: u32, argb: u32) -> bool {
    let Some(h) = tray() else { return false };
    unsafe {
        let Some(f) = swca() else { return false };
        let mut policy = AccentPolicy { state, flags: 0, gradient: argb, animation: 0 };
        let mut data = CompAttr {
            attrib: 19, // WCA_ACCENT_POLICY
            pv: &mut policy as *mut _ as *mut core::ffi::c_void,
            size: std::mem::size_of::<AccentPolicy>(),
        };
        f(h, &mut data) != 0
    }
}

/// (3.3.100) How light a colour is, 0..1, on the same scale CSS uses: the bar's mode follows its own
/// colour, so a dark surface can never be painted on a bar told to be light.
pub fn luminance(rgb: (u8, u8, u8)) -> f32 {
    let f = |c: u8| {
        let c = c as f32 / 255.0;
        if c <= 0.03928 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * f(rgb.0) + 0.7152 * f(rgb.1) + 0.0722 * f(rgb.2)
}

/// A light theme is one whose surface is light: the same test the page uses for its own text.
pub fn is_light(rgb: (u8, u8, u8)) -> bool {
    luminance(rgb) > 0.45
}

fn save_original(path: &std::path::Path) {
    if path.exists() {
        return;
    }
    let original = json!({ "SystemUsesLightTheme": reg_query("SystemUsesLightTheme") });
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(path, json!({ "original": original }).to_string());
}

/// Turn the theme's bar on: the tint itself, and the colour mode its glyphs need.
///
/// `transparency` is the alpha of our own tint (a bit of the desktop through it, or none): Windows'
/// EnableTransparency is the user's setting and is never written.
pub fn apply(transparency: bool, rgb: (u8, u8, u8)) -> Value {
    let path = state_path();
    save_original(&path);
    // what to put back on the bar after an Explorer restart, next to the originals
    if let Ok(text) = std::fs::read_to_string(&path) {
        if let Ok(mut saved) = serde_json::from_str::<Value>(&text) {
            saved["rgb"] = json!([rgb.0, rgb.1, rgb.2]);
            saved["transparency"] = json!(transparency);
            let _ = std::fs::write(&path, saved.to_string());
        }
    }
    let light = is_light(rgb);
    let ok_mode = reg_set("SystemUsesLightTheme", if light { 1 } else { 0 });
    if ok_mode {
        // the shell repaints its glyphs when it hears the colour set changed; without this the bar
        // is our colour with the old mode's text on it
        notify_colour_set();
    }
    let alpha = if transparency { 0xC8u32 } else { 0xFFu32 };
    let argb = (alpha << 24) | ((rgb.0 as u32) << 16) | ((rgb.1 as u32) << 8) | rgb.2 as u32;
    let tinted = paint(1, argb);
    json!({ "ok": ok_mode, "tint": tinted, "light": light, "registry": ok_mode })
}

/// (3.3.100) Explorer restarted: the taskbar is a new window, so the tint is gone while the mode is
/// still ours. Put the tint back (the saved originals are untouched: this is not a new apply).
pub fn reapply() -> bool {
    let Ok(text) = std::fs::read_to_string(state_path()) else { return false };
    let Ok(saved) = serde_json::from_str::<Value>(&text) else { return false };
    let Some(rgb) = saved["rgb"].as_array().and_then(|a| {
        Some((a.first()?.as_u64()? as u8, a.get(1)?.as_u64()? as u8, a.get(2)?.as_u64()? as u8))
    }) else {
        return false;
    };
    let transparency = saved["transparency"].as_bool().unwrap_or(true);
    let alpha = if transparency { 0xC8u32 } else { 0xFFu32 };
    paint(1, (alpha << 24) | ((rgb.0 as u32) << 16) | ((rgb.1 as u32) << 8) | rgb.2 as u32)
}

/// (3.3.100) Tell the shell the colour set changed, so the taskbar's text follows the mode we set.
fn notify_colour_set() {
    use windows::Win32::UI::WindowsAndMessaging::{SendMessageTimeoutW, HWND_BROADCAST, SMTO_ABORTIFHUNG, WM_SETTINGCHANGE};
    unsafe {
        let mut out = 0usize;
        let _ = SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            windows::Win32::Foundation::WPARAM(0),
            windows::Win32::Foundation::LPARAM("ImmersiveColorSet\0".as_ptr() as isize),
            SMTO_ABORTIFHUNG,
            200,
            Some(&mut out),
        );
    }
}

/// Put the taskbar back exactly as it was, and drop the marker.
pub fn restore() -> bool {
    let _ = paint(0, 0);
    let path = state_path();
    let Ok(text) = std::fs::read_to_string(&path) else { return true };
    let Ok(saved) = serde_json::from_str::<Value>(&text) else { return false };
    let original = &saved["original"];
    let mut ok = true;
    if let Some(v) = original["SystemUsesLightTheme"].as_u64() {
        ok &= reg_set("SystemUsesLightTheme", v as u32);
        if ok {
            notify_colour_set();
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
