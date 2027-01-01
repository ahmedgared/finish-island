//! Which parts of the island are on (features.js). Edited in the Settings window, applied live by the
//! island. Same keys, defaults, ranges and choices, in the same order, so features.json is the same file.
use serde_json::{json, Map, Value};

use crate::{json::js_round, settings::Store};

/// (3.3.89) the largest theme stylesheet the settings store keeps. The shop page and the importer
/// are told the same number so a bigger pack is refused out loud, not dropped in silence.
pub const MAX_THEME_CSS: usize = 10 * 1024 * 1024;

/// (key, default), in features.js order: the order features.json is written in.
pub fn defaults() -> Map<String, Value> {
    let list: &[(&str, Value)] = &[
        // expanded tabs
        ("tabMedia", json!(true)),
        ("tabApps", json!(true)),
        ("tabPro", json!(true)), // (3.6.57) Pro inside the capsule itself
        ("tabTools", json!(true)), // (3.6.64) «أدوات»: every tool in one tab
        ("tabShelf", json!(true)),
        ("tabPrayer", json!(true)),
        ("tabTimer", json!(true)),
        ("tabSystem", json!(true)),
        ("tabDownloads", json!(false)), // (3.3.16) keep the Downloads tab in the strip
        // idle pill slides
        ("slideClock", json!(true)),
        ("slideStats", json!(true)),
        ("slidePrayer", json!(true)),
        ("slideNet", json!(false)), // (1.8.7) ↓ ↑ and the ping on the closed island
        // live activities
        ("mediaPill", json!(true)),
        ("mediaTitle", json!(true)),
        ("trackPeek", json!(true)),
        // (3.3.68) Pro: the island opens on a click only, never on hover
        ("clickOnly", json!(false)),
        // notifications
        ("kbdToast", json!(true)),
        ("capsToast", json!(true)),
        ("hudVolume", json!(true)),
        ("hudBrightness", json!(true)),
        ("battery", json!(true)),
        ("prayerAlerts", json!(true)),
        // (3.6.52) the native notch's own (Notchy): a newer version asked about once a day, and
        // what Claude Code is doing on the closed notch
        ("updateCheck", json!(true)),
        ("aiStatus", json!(true)),
        ("asrHanafi", json!(false)), // Asr by the Hanafi shadow rule
        ("adhanSound", json!(false)), // (1.8.7) the adhan plays with the prayer alert (off until turned on)
        ("hijriAdjust", json!(0)),   // days added to the Hijri date (local moon sighting)
        // (3.0) the faith settings the island and the prayer service read
        ("prayerMethod", json!("auto")),             // "auto" follows the country; else EGYPT, MAKKAH, MWL, ...
        ("hijriCalendar", json!("islamic-umalqura")), // Umm al-Qura, or the tabular "islamic-civil"
        ("hadithCard", json!(true)),                 // a short hadith on the island, once a day
        ("quranTracker", json!(true)),               // the wird card, and the week's pages
        ("quranGoalPages", json!(2)),                // pages of Qur'an a day
        ("lookJson", json!("{}")),                   // (3.2) the per-part customisation knobs
        // IDM Nova
        ("downloads", json!(true)),
        ("dlToasts", json!(true)),
        ("folderDownloads", json!(true)), // browser downloads, seen in the download folders
        // window
        ("hideFullscreen", json!(true)),
        // (3.3.69) keep the island visible over a fullscreen app, in its small form only
        ("fullscreenKeep", json!(true)),  // (3.3.84) he asked for it to show over a fullscreen app
        ("fsShown", json!(false)),        // (3.3.84) the one-time flip below has run
        // (3.3.74) show the source name and its link in the interface; the About screen always has them
        ("showSource", json!(true)),
        ("autoUpdate", json!(true)), // (3.1.0) the feed is this fork's own releases, so checking is safe again
        // take the right third of the browser's address bar (1.8.7: off Settings, and turned into
        // the thin line on load; the code stays until it's removed for good)
        ("addrIsland", json!(false)),
        ("browserLine", json!(true)),   // (1.8.7) a thin line over the browser's tabs (the default); off: stay in place
        ("taskbarStrip", json!(false)), // (1.8.7) the Nova strip on the taskbar (display only)
        // (3.3.12) where the strip sits: "clock" (beside the notification area) or "start"
        ("taskbarPlace", json!("clock")),
        // performance (the battery saver turns all three on while the battery is low)
        ("noBlur", json!(false)), // solid island, no screen capture at all
        ("noAnimations", json!(false)),
        // (3.3.38) game mode: a fullscreen window in front is a game. "gameAction" is what the
        // island does while it is on - "compact" (a small pill) or "dot" (as small as it goes).
        ("gameMode", json!(true)),
        ("gameAction", json!("compact")),
        ("gameQuiet", json!(true)),   // no island notifications while playing
        ("gameSlow", json!(true)),    // the clock and the slides update far less often
        ("gameStats", json!(true)),   // CPU and memory in the pill while playing
        ("gameOpacity", json!(92)),   // the island's opacity while playing, percent
        // (3.3.40) the island's own player: a folder the user picked, remembered across updates
        ("musicFolder", json!("")),
        ("glassFreeze", json!(false)), // capture the screen only while the island is open
        ("batterySaver", json!(false)),
        ("batterySaverAt", json!(20)), // percent
        ("news", json!(false)),        // (3.3.15) off: the cards came from the upstream repository
        ("theme", json!("madar")),     // the island's look (themes.css; 1.8.7: Madar for new users)
        // (3.6.52) the native notch's own (Notchy): the closed notch's look, whether it wears the
        // theme too (off: black under all of them), a song on it, a team's short name's look, and
        // finding the city from the internet address
        ("closedLook", json!("classic")),
        ("closedTheme", json!(false)),
        ("closedSong", json!("full")),
        ("teamName", json!("slash")),
        ("autoLocation", json!(true)),
        // (3.3.26) a theme the user imported from a file: its id, and the css it holds
        ("userTheme", json!("")),
        // (3.3.26) the accounts session: the token the service issued, and its address
        ("acctToken", json!("")),
        // (3.3.46) an address for the accounts service to try first, for a line that blocks the
        // default one. Empty means: use the built-in hosts.
        ("acctBase", json!("")),
        // (3.3.50) tint the taskbar to match the island's theme
        ("taskbarTheme", json!(false)),
        ("taskbarTint", json!("")),
        // (3.3.51) mirror Windows notifications into the island - off until he says yes
        ("notifMirror", json!(false)),
        ("notifApps", json!("telegram,whatsapp")),
        ("acctEmail", json!("")),
        // (3.3.80) what the account is: written by the settings page from /api/me, the service's
        // answer. A Pro feature is only honoured while this is true.
        ("entitled", json!(false)),
        ("userThemeCss", json!("")),
        // (3.3.90) where the pages read an applied theme from: the app's own address for the sheet
        // it saved. Empty for a theme applied before this, which still paints from userThemeCss.
        ("userThemeUrl", json!("")),
        ("prefsLang", json!("en")),    // the Settings window in English or Arabic (1.8: "en" | "ar")
        ("clock24", json!(false)),     // times in 24 hours on the island and the widgets (1.8; off: 12 hours)
        // (3.4.0) the dock: one row of widgets and app tiles at the edge of the work area
        ("dockOn", json!(true)),          // the dock is on at all
        ("dockEdge", json!("bottom")),    // "bottom" (the work area's bottom edge) or "island" (under the island)
        ("dockApps", json!("openFirst")), // "openFirst" | "open" (only the apps that are open) | "all" (every pinned app)
        ("dockAutoHide", json!(true)),    // hide when the pointer leaves it, after 2.5 s
        ("dockSize", json!("md")),        // "sm" | "md" | "lg"
        ("dockOrder", json!("")),         // the user's own order of the tiles, as comma-separated app ids
        // (3.6.7) the dock's folders: a small JSON list of {id, name, apps}. Kept as one string so
        // the store stays a flat map, cleaned here so a bad value can never reach the page.
        ("dockFolders", json!("")),
        // (3.6.0) the dock's own options panel: two rows of tiles, how solid the glass is, and which
        // widgets the bar carries. All three are his, and all three apply without a restart.
        ("dockRows", json!("1")),         // "1" | "2" rows of app tiles
        ("dockAlpha", json!(1.0)),        // 0.35 - 1: how strong the bar's own tint is
        ("dockWidgets", json!("clock,prayer,weather,timer")), // which widgets the bar shows
        // (3.5.0) the dock as the taskbar: it takes the bottom edge (the strip is reserved and the
        // Windows taskbar goes on auto-hide) instead of floating over it. Off until he asks.
        ("dockTaskbar", json!(false)),
        // (3.4.0) the countdown, owned here so the island and the dock show the same one:
        // timerEnd is the ms it ends at while it runs (0 when it is not running)
        ("timerTotal", json!(0)),   // seconds it was set to
        ("timerLeft", json!(0)),    // seconds left, while it is paused
        ("timerEnd", json!(0)),     // ms epoch it ends at, 0 when paused or idle
        ("timerPhase", json!("")),  // "" | "focus" | "break"
        // System tab
        ("clipboardHistory", json!(true)),
        // copied image / screenshot -> toast; on the Shelf by itself for a while, or "Add to Shelf"
        ("screenshotToast", json!(true)),
        ("shotAutoShelf", json!(true)),
        ("shotShelfMinutes", json!(20)),
        // mic / camera in use
        ("privacyDots", json!(true)),
        // other apps' notifications on the island (1.8; they hold messages, so off until asked)
        ("appNotify", json!(false)),
        // (3.6.52) the native notch's own (Notchy): how many are new on the closed notch, and
        // the tab that lists them
        ("notifyCount", json!(true)),
        ("notifyTab", json!(true)),
        // Apps tab: apps with a window open come first (1.8)
        ("appsRunningFirst", json!(true)),
        // companion
        ("netToasts", json!(true)),
        ("slowNetToast", json!(true)), // (1.8.7) "Internet is slow" when the ping stays over 200 ms for a minute
        ("welcomeBack", json!(true)),
        ("morningBrief", json!(true)),
        ("wellbeing", json!(true)),
        ("smartClipboard", json!(true)),
        ("novaEyes", json!(true)),
        ("novaPrayer", json!(true)), // Nova in her prayer cap at the adhan
        ("novaFocus", json!(true)),  // Nova with her headband at focus start / end
        ("water", json!(false)),     // the Drop reminds you to drink (off until turned on: 1.8.1)
        ("waterEvery", json!(60)),   // minutes at the computer between glasses
        ("waterGoal", json!(8)),     // glasses a day (~2 L)
        ("celebrate", json!(true)),
        // upcoming meetings (iCal link in calendar.json)
        ("meetings", json!(true)),
        // reminders: dhikr, du'a, Qur'an
        ("reminders", json!(true)),
        ("remindAyah", json!(true)), // (3.6.52) the native notch's ayah reminder, beside dhikr and du'a
        ("remindDhikr", json!(true)),
        ("remindDua", json!(true)),
        ("remindEvery", json!(5)), // minutes
        ("remindFor", json!(30)),  // seconds on screen
        // quiet hours for reminders (minutes after midnight; may wrap past midnight)
        ("quietHours", json!(false)),
        ("quietFrom", json!(23 * 60)),
        ("quietTo", json!(7 * 60)),
        // focus sessions (Pomodoro)
        ("focusMin", json!(25)),
        ("breakMin", json!(5)),
        ("longBreakMin", json!(15)),
    ];
    list.iter().map(|(k, v)| (k.to_string(), v.clone())).collect()
}

/// Number settings and their allowed range.
fn range(key: &str) -> Option<(f64, f64)> {
    Some(match key {
        "remindEvery" => (1.0, 240.0),
        "remindFor" => (5.0, 300.0),
        "quietFrom" | "quietTo" => (0.0, 1439.0),
        "focusMin" => (5.0, 120.0),
        "breakMin" => (1.0, 60.0),
        "longBreakMin" => (5.0, 60.0),
        "hijriAdjust" => (-2.0, 2.0),
        "quranGoalPages" => (1.0, 20.0),
        "waterEvery" => (15.0, 240.0),
        "waterGoal" => (4.0, 16.0),
        "shotShelfMinutes" => (5.0, 1440.0),
        "batterySaverAt" => (10.0, 100.0),
        _ => return None,
    })
}

/// Settings that are one of a fixed list.
/// (3.6.52) "liquid" first: the native notch's own glass look (fi-native theme.rs draws it
/// itself, and shots.rs takes THEMES[0] for it). The six at the end are its animated themes,
/// which move with the song (fi-native fx.rs, named by --th-fx in themes.css); Notchy's "neon"
/// is "fx-neon" here, because "neon" is already this app's black-and-lime theme.
pub const THEMES: &[&str] = &["liquid", "original", "custom", "bakka", "outline", "midnight", "forest", "snow", "cat", "galaxy", "aurora", "ocean", "nody", "lava", "retro", "madar", "graphite", "porcelain", "ink", "ember", "mint", "glass", "nile", "papyrus", "qamar", "turquoise", "onyx", "sand", "hibiscus", "royal", "matcha", "neon", "steel", "lg2222", "lg33", "madina", "fajr", "sahra", "zamrud", "qahwa", "layl", "ward", "cr7", "fi-navy", "fi-ivory", "fi-emerald", "electric", "chrome", "blackhole", "fx-neon", "flares", "balls", "ahmed"]; // (3.6.61) «أحمد»: real clear liquid glass, named after Ahmed
/// (3.6.52) The closed notch's looks (fi-native closed.rs).
pub const CLOSED_LOOKS: &[&str] = &["classic", "eyes", "black", "ring", "cat", "sound", "match", "smoke", "colour"];
/// (3.6.52) A song on the closed notch: over all of it, a small wave at its end, or only its cover.
pub const CLOSED_SONGS: &[&str] = &["full", "small", "none"];
/// (3.6.52) The looks of a team's short name (fi-native names.rs).
pub const TEAM_NAMES: &[&str] = &["slash", "neon", "block", "liquid", "coin", "scarf"];
/// (3.6.52) Themes that move with the song (fi-native fx.rs).
pub const LIVE_THEMES: &[&str] = &["electric", "chrome", "blackhole", "fx-neon", "flares", "balls"];
/// (3.0) The prayer calculation methods Settings offers; "auto" follows the country.
pub const PRAYER_METHODS: &[&str] = &["auto", "EGYPT", "MAKKAH", "MWL", "KARACHI", "ISNA", "TURKEY", "DUBAI"];
/// (3.0) The Hijri calendars Settings offers.
pub const HIJRI_CALENDARS: &[&str] = &["islamic-umalqura", "islamic-civil"];
/// Themes without glass: no screen capture behind them.
pub const SOLID_THEMES: &[&str] = &["bakka", "midnight", "forest", "cat", "galaxy", "aurora", "ocean", "nody", "lava", "retro", "madar", "graphite", "porcelain", "ink", "ember", "mint", "nile", "papyrus", "turquoise", "onyx", "sand", "hibiscus", "royal", "matcha", "neon", "steel", "madina", "fajr", "sahra", "zamrud", "qahwa", "layl", "ward", "cr7", "fi-navy", "fi-ivory", "fi-emerald", "electric", "chrome", "blackhole", "fx-neon", "flares", "balls"];

/// (3.3.80) the features Pro actually sells. A switch here is kept as the user set it, but it is
/// only honoured while the account is entitled: `get()` hands out the default for it otherwise, so
/// a Pro feature cannot work on a free account and comes back by itself the moment the plan does.
/// Add a key here when a feature becomes Pro; the settings page marks the same rows.
pub const PRO_KEYS: &[&str] = &["clickOnly"];

/// (3.3.81) the two Pro things that are not plain switches: the card shapes other than the
/// classic one (kept in lookJson.mode) and a theme imported from a .css file.
pub const PRO_LOOK_MODE: &str = "classic";

/// (3.6.49) the one shape that is not behind Pro: he picked the bottom dock out of the six
/// drawings, and a shape that silently falls back to the classic card would read as the update
/// having done nothing at all.
pub const FREE_LOOK_MODE: &str = "m8";

/// Keeps only known keys with values of the right type (numbers rounded and clamped to their range).
pub fn pick(obj: &Value, defaults: &Map<String, Value>) -> Map<String, Value> {
    let mut out = Map::new();
    let Some(obj) = obj.as_object() else { return out };
    for k in crate::json::js_key_order(obj) {
        let v = &obj[k];
        if !defaults.contains_key(k) {
            continue;
        }
        if k == "acctToken" {
            if v.as_str().is_some_and(|s| s.len() <= 200 && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')) {
                out.insert(k.clone(), v.clone());
            }
        } else if k == "acctEmail" {
            if v.as_str().is_some_and(|s| s.len() <= 200 && !s.contains('<') && !s.contains('>')) {
                out.insert(k.clone(), v.clone());
            }
        } else if k == "userTheme" {
            if v.as_str().is_some_and(|s| s.len() <= 24 && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')) {
                out.insert(k.clone(), v.clone());
            }
        } else if k == "userThemeCss" {
            // (3.3.54) 20 KB was too small for a theme that ships its own artwork: the pharaoh theme
            // is ~290 KB with two crops of a background image inside it, and the cap dropped the
            // whole stylesheet without a word, so the theme applied and painted nothing.
            if let Some(s) = v.as_str() {
                // (3.3.60) a pack may open with a comment or with @keyframes before the theme's own
                // block. Requiring the very first character to be [data-theme=" dropped those
                // stylesheets here without a word: the theme applied, nothing was painted, and the
                // app looked dead. The block only has to be in the file.
                let trimmed = s.trim_start();
                let looks_like_theme = s.is_empty()
                    || trimmed.starts_with("[data-theme=\"")
                    || trimmed.starts_with("body[data-theme=")
                    || s.contains("[data-theme=");
                // (3.3.89) 512 KB was the ceiling a theme with two full-size pictures walked into
                // (the CR7 pack is 6.5 MB). The store takes 10 MB now; anything larger is still
                // refused here, and the pages say so in Arabic instead of applying it and painting
                // nothing.
                if s.len() <= MAX_THEME_CSS && looks_like_theme {
                    out.insert(k.clone(), v.clone());
                }
            }
        } else if k == "userThemeUrl" {
            // only the app's own address, and only the one name it serves
            if v.as_str().is_some_and(|s| s.len() <= 96 && s.starts_with("https://nova.island/__theme.css")) {
                out.insert(k.clone(), v.clone());
            }
        } else if k == "theme" {
            if v.as_str().is_some_and(|s| THEMES.contains(&s)) {
                out.insert(k.clone(), v.clone());
            }
        } else if k == "closedLook" {
            if v.as_str().is_some_and(|s| CLOSED_LOOKS.contains(&s)) {
                out.insert(k.clone(), v.clone());
            }
        } else if k == "closedSong" {
            if v.as_str().is_some_and(|s| CLOSED_SONGS.contains(&s)) {
                out.insert(k.clone(), v.clone());
            }
        } else if k == "teamName" {
            if v.as_str().is_some_and(|s| TEAM_NAMES.contains(&s)) {
                out.insert(k.clone(), v.clone());
            }
        } else if k == "prefsLang" {
            if v.as_str().is_some_and(|s| s == "en" || s == "ar") {
                out.insert(k.clone(), v.clone());
            }
        } else if k == "taskbarPlace" {
            if v.as_str().is_some_and(|s| s == "clock" || s == "start") {
                out.insert(k.clone(), v.clone());
            }
        } else if k == "prayerMethod" {
            if v.as_str().is_some_and(|s| PRAYER_METHODS.contains(&s)) {
                out.insert(k.clone(), v.clone());
            }
        } else if k == "dockOrder" {
            // (3.6.7) app ids, folder ids and commas only: this used to be dropped here without a
            // word, so a reordered dock came back in its old order after a restart
            if v.as_str().is_some_and(|s| s.len() <= 4096 && s.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, ',' | '-' | '_' | '.' | ':'))) {
                out.insert(k.clone(), v.clone());
            }
        } else if k == "dockFolders" {
            if let Some(s) = v.as_str() {
                if s.len() <= 16384 {
                    if let Ok(parsed) = serde_json::from_str::<Value>(s) {
                        out.insert(k.clone(), json!(clean_folders(&parsed)));
                    }
                }
            }
        } else if k == "lookJson" {
            if let Some(s) = v.as_str() {
                if let Ok(parsed) = serde_json::from_str::<Value>(s) {
                    out.insert(k.clone(), json!(clean_look(&parsed)));
                }
            }
        } else if k == "hijriCalendar" {
            if v.as_str().is_some_and(|s| HIJRI_CALENDARS.contains(&s)) {
                out.insert(k.clone(), v.clone());
            }
        } else if let Some((lo, hi)) = range(k) {
            if let Some(n) = v.as_f64().filter(|n| n.is_finite()) {
                out.insert(k.clone(), json!(js_round(n).max(lo).min(hi)));
            }
        } else if v.is_boolean() {
            out.insert(k.clone(), v.clone());
        }
    }
    out
}

/// (1.8.7) The companion's features: no longer in Settings, always on.
pub const FIXED_ON: &[&str] = &["netToasts", "welcomeBack", "morningBrief", "wellbeing", "smartClipboard", "novaEyes", "novaPrayer", "novaFocus", "celebrate"];

/// (3.2) The knobs Settings › Island › Customise writes: numbers clamped to their range, and
/// colours kept only when they are a plain #rrggbb. Anything else is dropped.
const LOOK_NUMS: &[(&str, f64, f64)] = &[
    ("pillAlpha", 0.0, 1.0), ("pillR", 0.0, 40.0), ("pillH", 24.0, 56.0),
    ("expAlpha", 0.0, 1.0), ("expR", 0.0, 64.0),
    ("textScale", 0.75, 1.5), ("tabR", 0.0, 30.0), ("tabScale", 0.75, 1.4),
    ("artScale", 0.5, 1.6), ("artR", 0.0, 48.0),
    ("progH", 1.0, 12.0), ("btnR", 0.0, 24.0), ("btnH", 20.0, 44.0),
    ("x", -400.0, 400.0), ("y", -100.0, 400.0),
];
const LOOK_COLORS: &[&str] = &["pillBg", "expBg", "textColor", "accent", "tabAccent", "progColor"];
/// (3.3.5) the card shapes Settings may pick: the classic card, then the eight modes.
const LOOK_MODES: &[&str] = &["classic", "m1", "m2", "m3", "m4", "m5", "m6", "m7", "m8"];

/// (3.6.7) The dock's folders, cleaned before they are stored: at most 24 folders of 40 apps, an
/// id of plain ascii, and a name of at most 24 characters. Anything else is dropped, so a folder
/// can never carry a broken value into the page.
pub fn clean_folders(v: &Value) -> String {
    let mut out = Vec::new();
    let Some(list) = v.as_array() else { return "[]".into() };
    for f in list.iter().take(24) {
        let Some(id) = f.get("id").and_then(Value::as_str) else { continue };
        if id.is_empty() || id.len() > 32 || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
            continue;
        }
        let name: String = f.get("name").and_then(Value::as_str).unwrap_or("").chars().take(24).collect();
        let apps: Vec<Value> = f
            .get("apps")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .filter(|s| !s.is_empty() && s.len() <= 200)
                    .take(40)
                    .map(|s| json!(s))
                    .collect()
            })
            .unwrap_or_default();
        out.push(json!({ "id": id, "name": name, "apps": apps }));
    }
    serde_json::to_string(&Value::Array(out)).unwrap_or_else(|_| "[]".into())
}

fn clean_look(v: &Value) -> String {
    let mut out = Map::new();
    let Some(o) = v.as_object() else { return "{}".into() };
    for (k, lo, hi) in LOOK_NUMS {
        if let Some(n) = o.get(*k).and_then(Value::as_f64).filter(|n| n.is_finite()) {
            out.insert((*k).to_string(), json!(js_round(n.max(*lo).min(*hi))));
        }
    }
    for k in LOOK_COLORS {
        if let Some(s) = o.get(*k).and_then(Value::as_str) {
            let t = s.trim();
            let hex = t.strip_prefix('#').unwrap_or(t);
            if hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                out.insert((*k).to_string(), json!(format!("#{}", hex.to_ascii_lowercase())));
            }
        }
    }
    // (3.3.5) the card's shape: classic, or one of the seven modes (style-3.css). Anything else is
    // dropped, and an empty lookJson means the classic card the app has always had.
    if let Some(s) = o.get("mode").and_then(Value::as_str) {
        if LOOK_MODES.contains(&s) {
            out.insert("mode".to_string(), json!(s));
        }
    }
    serde_json::to_string(&Value::Object(out)).unwrap_or_else(|_| "{}".into())
}

/// What 1.8.7 settles whatever was saved: the companion on, the taskbar strip off (coming soon), and
/// Address bar (off Settings) as the thin line.
fn settle(values: &mut Map<String, Value>) {
    for k in FIXED_ON {
        values.insert(k.to_string(), json!(true));
    }
    // (3.3.15) the news cards were read from the upstream app's repository, and some of them
    // linked to its releases page. There is no source now, so a saved "true" changes nothing.
    values.insert("news".into(), json!(false));
    // (3.3.84) he asked for the island over a fullscreen window. Every install before this one
    // saved the old pair - hide in fullscreen, stay-over off - so flip it once, then leave the
    // switches alone for good.
    if values.get("fsShown") != Some(&json!(true)) {
        values.insert("hideFullscreen".into(), json!(false));
        values.insert("fullscreenKeep".into(), json!(true));
        values.insert("fsShown".into(), json!(true));
    }
    // (3.6.8) the dock is out of the product: whatever an older install saved, it stays off, so
    // nothing can bring its window back. The source is kept for the later pass he asked for.
    values.insert("dockOn".into(), json!(false));
    values.insert("dockTaskbar".into(), json!(false));
    // the taskbar strip: off until it is turned on in Settings › General
    if values.get("addrIsland") == Some(&json!(true)) {
        values.insert("addrIsland".into(), json!(false));
        values.insert("browserLine".into(), json!(true));
    }
}

pub struct Features {
    store: Store,
    defaults: Map<String, Value>,
    values: Map<String, Value>,
}

impl Features {
    /// Defaults with features.json on top (only what pick() keeps).
    pub fn load(store: Store) -> Features {
        let defaults = defaults();
        let mut values = defaults.clone();
        let saved = store.load("features.json").unwrap_or(json!({}));
        for (k, v) in pick(&saved, &defaults) {
            values.insert(k, v);
        }
        settle(&mut values);
        Features { store, defaults, values }
    }

    /// The account's plan, as the service last answered. False until it says otherwise.
    pub fn entitled(&self) -> bool {
        self.values.get("entitled").and_then(Value::as_bool).unwrap_or(false)
    }

    /// (3.3.80) everything the island reads goes through here, so this is where Pro is enforced:
    /// while the account is not entitled a Pro switch reports its default, whatever was saved.
    pub fn get(&self) -> Value {
        let mut out = self.values.clone();
        if !self.entitled() {
            for k in PRO_KEYS {
                if let Some(d) = self.defaults.get(*k) {
                    out.insert((*k).to_string(), d.clone());
                }
            }
            // the card shape: the classic card, whatever was picked
            if let Some(look) = out.get("lookJson").and_then(Value::as_str) {
                if let Ok(mut v) = serde_json::from_str::<Value>(look) {
                    if let Some(o) = v.as_object_mut() {
                        // (3.6.49) the dock survives a free account; every other shape does not
                        if o.get("mode").and_then(Value::as_str) != Some(FREE_LOOK_MODE) {
                            o.insert("mode".into(), json!(PRO_LOOK_MODE));
                        }
                    }
                    out.insert("lookJson".into(), json!(serde_json::to_string(&v).unwrap_or_else(|_| "{}".into())));
                }
            }
            // an imported theme: not applied, and the island falls back to its own
            out.insert("userTheme".into(), json!(""));
            out.insert("userThemeCss".into(), json!(""));
            out.insert("userThemeUrl".into(), json!(""));
            if out.get("theme").and_then(Value::as_str) == Some("custom") {
                if let Some(d) = self.defaults.get("theme") {
                    out.insert("theme".into(), d.clone());
                }
            }
        }
        Value::Object(out)
    }

    pub fn bool(&self, key: &str) -> bool {
        if PRO_KEYS.contains(&key) && !self.entitled() {
            return self.defaults.get(key).and_then(Value::as_bool).unwrap_or(false);
        }
        self.values.get(key).and_then(Value::as_bool).unwrap_or(false)
    }

    /// Applies a patch; saves and returns true when anything valid was in it.
    pub fn set(&mut self, patch: &Value) -> bool {
        let clean = pick(patch, &self.defaults);
        if clean.is_empty() {
            return false;
        }
        for (k, v) in clean {
            self.values.insert(k, v);
        }
        settle(&mut self.values);
        let _ = self.store.save("features.json", &Value::Object(self.values.clone()));
        true
    }

    pub fn reset(&mut self) {
        self.values = self.defaults.clone();
        let _ = self.store.save("features.json", &Value::Object(self.values.clone()));
    }
}
