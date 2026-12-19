//! (3.3.66) Theme Studio's shared theme file.
//!
//! Theme Studio writes %LOCALAPPDATA%\ThemeStudio\theme.json. When the preset picked there names
//! an island theme, the island takes it too, so one click changes the taskbar, the Windows accent
//! and the island together instead of the user matching them by hand.
use serde_json::Value;

fn path() -> Option<std::path::PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA").map(std::path::PathBuf::from)?;
    Some(base.join("ThemeStudio").join("theme.json"))
}

/// What Theme Studio last asked for: the island theme id, and the accent as "#RRGGBB".
pub fn wanted() -> Option<(String, String)> {
    let text = std::fs::read_to_string(path().ok()?).ok()?;
    let v: Value = serde_json::from_str(&text).ok()?;
    let theme = v.get("islandTheme").and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
    if theme.is_empty() {
        return None;
    }
    let accent = v.get("accent").and_then(|x| x.as_str()).unwrap_or("").to_string();
    Some((theme, accent))
}

/// The css for a theme this build carries, so the link works with no network and no sign-in.
pub fn css_for(theme: &str) -> Option<&'static str> {
    match theme {
        "pharaoh-royal" => Some(include_str!("../../../assets/pharaoh-royal.css")),
        _ => None,
    }
}
