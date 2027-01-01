//! What Finish Island looks like: the closed notch, the thin line, and the open island with its
//! tabs, the Qur'an radio among them (3.6.52, after Notchy's native island, GPL-3.0). Every
//! number is the page's own (style.css, style-2.css, theme "liquid"); ref/ref.mjs pictures the
//! page and `--shots` compares. Coordinates are CSS px inside the 640 x 360 window.
use windows::{core::Result, Win32::{Foundation::RECT, Graphics::Direct2D::ID2D1Bitmap}};
use windows_numerics::{Matrix3x2, Vector2};

use crate::{ai, apps_tab, pro_tab, tools_tab, fx::{self, Fx}, closed, closed::{Face, Mood}, inbox, theme, blur, card, card::Card, paint::*, lists::{self, Kind}, matches::{self, Stage}, names, prayer, qr, radio_tab, sound, system, timer::{self, Phase}};

pub const WIN_W: f32 = 640.0;
pub const WIN_H: f32 = 360.0;
pub const OPEN: (f32, f32, f32) = (500.0, 260.0, 34.0); // width, height, corner radius
// as wide on the screen as a MacBook's notch on its own (Ahmad's choice; the page's are 150 and 170)
pub const IDLE: (f32, f32, f32) = (188.0, 30.0, 12.0);
pub const COMPACT: (f32, f32, f32) = (208.0, 30.0, 12.0);
/// How much wider the closed notch is with the muted microphone's mark, and with the dots of the
/// microphone and camera in use.
/// Closed on the screen's side: idle, with a song or the timer, with an alert.
pub const SIDE_IDLE: (f32, f32, f32) = (44.0, 244.0, 22.0);
pub const SIDE_COMPACT: (f32, f32, f32) = (44.0, 136.0, 22.0);
pub const SIDE_TOAST: (f32, f32, f32) = (44.0, 168.0, 22.0);
pub fn wider(idle: bool, mark: bool, dots: bool) -> f32 {
    22.0 * if idle { mark as u8 + dots as u8 } else { (mark || dots) as u8 } as f32
}
pub const TOAST: (f32, f32, f32) = (340.0, 34.0, 17.0);
pub const CARD_R: f32 = 30.0;
pub const PEEK: (f32, f32, f32) = (400.0, 78.0, 28.0);
pub const LINE: (f32, f32, f32) = (120.0, 4.0, 2.0);

const MINT: Rgba = Rgba(126.0, 240.0, 200.0, 1.0);
const WHITE: Rgba = Rgba(255.0, 255.0, 255.0, 1.0);
const SOFT: Rgba = Rgba(255.0, 255.0, 255.0, 0.72); // --text-2 of the theme
const DIM: Rgba = Rgba(235.0, 235.0, 245.0, 0.45); // --text-3
const FILL_1: Rgba = Rgba(255.0, 255.0, 255.0, 0.16); // a chip fill; theme::paint lands it on the theme palette
const INK: Rgba = Rgba(29.0, 29.0, 31.0, 1.0); // the active tab
const PLAY_INK: Rgba = Rgba(16.0, 32.0, 27.0, 1.0);
/// The Liquid capsule shut: its own solid glass colour (themes.css --th-solid), not black.
pub const TINT_CLOSED: Rgba = Rgba(35.0, 42.0, 44.0, 1.0);
pub const TINT_OPEN: Rgba = Rgba(16.0, 18.0, 30.0, 0.52);
pub const TINT_CARD: Rgba = Rgba(10.0, 10.0, 16.0, 0.64);
const ORANGE: Rgba = Rgba(255.0, 159.0, 10.0, 1.0);
const RED: Rgba = Rgba(255.0, 107.0, 107.0, 1.0); // focus
const ALARM: Rgba = Rgba(255.0, 69.0, 58.0, 1.0); // --red
const YELLOW: Rgba = Rgba(255.0, 214.0, 10.0, 1.0);
// a number: good, not so good, bad
const GOOD: Rgba = Rgba(74.0, 222.0, 128.0, 1.0);
const FAIR: Rgba = Rgba(250.0, 204.0, 21.0, 1.0);
const BAD: Rgba = Rgba(248.0, 113.0, 113.0, 1.0);
const GREEN: Rgba = Rgba(48.0, 209.0, 88.0, 1.0);
const SKY: Rgba = Rgba(138.0, 180.0, 255.0, 1.0);
const AMBER: Rgba = Rgba(251.0, 191.0, 36.0, 1.0);
const GOLD: Rgba = Rgba(255.0, 212.0, 121.0, 1.0);
const fn white(a: f32) -> Rgba {
    Rgba(255.0, 255.0, 255.0, a)
}
const fn black(a: f32) -> Rgba {
    Rgba(0.0, 0.0, 0.0, a)
}

// the icons (index.html, views/notes.js, views/system-cc.js); circles and rects as paths
const NOTE: &[&str] = &["M9 18V5l12-2v13", "M9 18a3 3 0 1 1-6 0a3 3 0 1 1 6 0Z", "M21 16a3 3 0 1 1-6 0a3 3 0 1 1 6 0Z"];
const SUN: &[&str] = &["M16 12a4 4 0 1 1-8 0a4 4 0 1 1 8 0Z", "M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M6.3 17.7l-1.4 1.4M19.1 4.9l-1.4 1.4"];
const CAMERA: &[&str] = &["m16 13 5.2 3.1a.5.5 0 0 0 .8-.4V8.3a.5.5 0 0 0-.8-.4L16 11", "M4 6h10a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2Z"];
const PIN: &[&str] = &["M12 17v5", "M9 10.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24V16a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V7a1 1 0 0 1 1-1 2 2 0 0 0 0-4H8a2 2 0 0 0 0 4 1 1 0 0 1 1 1z"];
const PHONE: &[&str] = &["M9 2h6a2.5 2.5 0 0 1 2.5 2.5v15A2.5 2.5 0 0 1 15 22H9a2.5 2.5 0 0 1-2.5-2.5v-15A2.5 2.5 0 0 1 9 2Z", "M11 18.5h2"];
const ARRIVE: &[&str] = &["M12 4v11", "m7 10 5 5 5-5", "M5 20h14"];
const PHOTO: &[&str] = &["M6 4h12a3 3 0 0 1 3 3v10a3 3 0 0 1-3 3H6a3 3 0 0 1-3-3V7a3 3 0 0 1 3-3Z", "M10.8 10a1.8 1.8 0 1 1-3.6 0a1.8 1.8 0 1 1 3.6 0Z", "m4 18 5.5-5 4 3.5L16 14l5 4.5"];
const WHOLE: &[&str] = &["M15 3h6v6M9 21H3v-6M21 3l-7 7M3 21l7-7"];
const BACK: &[&str] = &["m15 18-6-6 6-6"];
const OPEN_IT: &[&str] = &["M7 17 17 7M8 7h9v9"];
const COPIES: &[&str] = &["M11 9h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2h-8a2 2 0 0 1-2-2v-8a2 2 0 0 1 2-2Z", "M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"];
const MIC: &[&str] = &["M12 2a3 3 0 0 1 3 3v6a3 3 0 0 1-6 0V5a3 3 0 0 1 3-3Z", "M5 10a7 7 0 0 0 14 0M12 17v4"];
const MIC_OFF: &[&str] = &["M12 2a3 3 0 0 1 3 3v6a3 3 0 0 1-6 0V5a3 3 0 0 1 3-3Z", "M5 10a7 7 0 0 0 11.5 5.4M19 10a7 7 0 0 1-.6 2.8M12 17v4", "M3 3l18 18"];
const CHEVRON: &[&str] = &["m6 9 6 6 6-6"];
const BOLT: &[&str] = &["M13 2 4 14h7l-1 8 9-12h-7z"];
const KEYS: &[&str] = &["M4 6h16a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2Z", "M6 10h.01M10 10h.01M14 10h.01M18 10h.01M7 14h10"];
const LOCK: &[&str] = &["M7 11h10a2 2 0 0 1 2 2v6a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2v-6a2 2 0 0 1 2-2Z", "M8 11V7a4 4 0 0 1 8 0v4"];
const HEART: &[&str] = &["M19.5 12.6 12 20l-7.5-7.4A5 5 0 1 1 12 6.2a5 5 0 1 1 7.5 6.4Z"];
const NET: &[&str] = &["M5 12.5a10 10 0 0 1 14 0M8.5 16a5 5 0 0 1 7 0M2 9a15 15 0 0 1 20 0", NET_DOT];
const NET_OFF: &[&str] = &["M2 2l20 20M8.5 16a5 5 0 0 1 7 0M5 12.5a10 10 0 0 1 4.2-2.4M19 12.5a10 10 0 0 0-2.6-1.8M2 9a15 15 0 0 1 4.6-2.9M22 9A15 15 0 0 0 11 5", NET_DOT];
const NET_DOT: &str = "M12.9 19.5a.9.9 0 1 1-1.8 0a.9.9 0 1 1 1.8 0Z";
const CALENDAR: &[&str] = &["M5 4h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2Z", "M16 2v4M8 2v4M3 10h18"];
const LINK: &[&str] = &["M10 13a5 5 0 0 0 7.5.5l3-3a5 5 0 0 0-7-7l-1.7 1.7", "M14 11a5 5 0 0 0-7.5-.5l-3 3a5 5 0 0 0 7 7l1.7-1.7"];
const CALC: &[&str] = &["M6 2h12a2 2 0 0 1 2 2v16a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2Z", "M8 6h8M8 11h.01M12 11h.01M16 11h.01M8 15h.01M12 15h.01M16 15h.01M8 19h8"];
const WORDS: &[&str] = &["M4 6h16M4 12h16M4 18h10"];
const BALL: &[&str] = &["M21.5 12a9.5 9.5 0 1 1-19 0a9.5 9.5 0 1 1 19 0Z", "M12 7.5l4.3 3.1-1.6 5H9.3l-1.6-5ZM12 7.5V2.6M16.3 10.6l4.8-1.5M14.7 15.6l2.9 4M9.3 15.6l-2.9 4M7.7 10.6 2.9 9.1"];
const SPARK: &[&str] = &["M12 3v18M3 12h18M5.6 5.6l12.8 12.8M18.4 5.6 5.6 18.4"];
const CLAY: Rgba = Rgba(232.0, 162.0, 124.0, 1.0);
const SWAP: &[&str] = &["M8 20V5M3.5 9.5 8 5l4.5 4.5M16 4v15M11.5 14.5 16 19l4.5-4.5"];
const MOON: &[&str] = &["M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z"];
const CLOCK: &[&str] = &["M20 13a8 8 0 1 1-16 0a8 8 0 1 1 16 0Z", "M12 9v4l2 2M10 2h4"];
const SPEAKER: &[&str] = &["M11 5 6 9H2v6h4l5 4z", "M15.5 8.5a5 5 0 0 1 0 7", "M19 5a10 10 0 0 1 0 14"];
const SPEAKER_LOW: &[&str] = &["M11 5 6 9H2v6h4l5 4z", "M15.5 8.5a5 5 0 0 1 0 7"];
const SPEAKER_MUTE: &[&str] = &["M11 5 6 9H2v6h4l5 4z", "m22 9-6 6M16 9l6 6"];
const PULSE: &[&str] = &["M22 12h-4l-3 9L9 3l-3 9H2"];
const PAGE: &[&str] = &["M15.5 3H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2V8.5z", "M15 3v6h6", "M8 13h8M8 17h5"];
const CLIP: &[&str] = &["M9 2h6a1 1 0 0 1 1 1v2a1 1 0 0 1-1 1H9a1 1 0 0 1-1-1V3a1 1 0 0 1 1-1Z", "M16 4h2a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h2"];
const GEAR: &[&str] = &["M15 12a3 3 0 1 1-6 0a3 3 0 1 1 6 0Z", "M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06A1.65 1.65 0 0 0 4.68 15a1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06A1.65 1.65 0 0 0 9 4.68a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06A1.65 1.65 0 0 0 19.4 9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1Z"];
const POPOUT: &[&str] = &["M21 10V6a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v10a2 2 0 0 0 2 2h4", "M14 13h6a2 2 0 0 1 2 2v3a2 2 0 0 1-2 2h-6a2 2 0 0 1-2-2v-3a2 2 0 0 1 2-2Z"];
const PREV: &[&str] = &["M6.5 5.5h2v13h-2zM20 6.2v11.6a.8.8 0 0 1-1.2.7l-8.6-5.8a.85.85 0 0 1 0-1.4l8.6-5.8a.8.8 0 0 1 1.2.7Z"];
const NEXT: &[&str] = &["M15.5 5.5h2v13h-2zM4 6.2v11.6a.8.8 0 0 0 1.2.7l8.6-5.8a.85.85 0 0 0 0-1.4L5.2 5.5A.8.8 0 0 0 4 6.2Z"];
const PLAY: &[&str] = &["M8 5.6v12.8a1 1 0 0 0 1.5.86l10.2-6.4a1 1 0 0 0 0-1.72L9.5 4.74A1 1 0 0 0 8 5.6Z"];
const PAUSE: &[&str] = &["M7.2 5h1.6a1.2 1.2 0 0 1 1.2 1.2v11.6a1.2 1.2 0 0 1-1.2 1.2H7.2a1.2 1.2 0 0 1-1.2-1.2V6.2a1.2 1.2 0 0 1 1.2-1.2Z", "M15.2 5h1.6a1.2 1.2 0 0 1 1.2 1.2v11.6a1.2 1.2 0 0 1-1.2 1.2h-1.6a1.2 1.2 0 0 1-1.2-1.2V6.2a1.2 1.2 0 0 1 1.2-1.2Z"];
const COVER_NOTE: &[&str] = &["M12 3v10.55A4 4 0 1 0 14 17V7h4V3h-6Z"];
const BELL: &[&str] = &["M6 8a6 6 0 0 1 12 0c0 7 3 9 3 9H3s3-2 3-9M10.3 21a1.94 1.94 0 0 0 3.4 0"];
const BELL_OFF: &[&str] = &["M6 8a6 6 0 0 1 12 0c0 7 3 9 3 9H3s3-2 3-9M10.3 21a1.94 1.94 0 0 0 3.4 0", "M3 3l18 18"];
const COPY: &[&str] = &["M10.5 8h7a2.5 2.5 0 0 1 2.5 2.5v7a2.5 2.5 0 0 1-2.5 2.5h-7a2.5 2.5 0 0 1-2.5-2.5v-7a2.5 2.5 0 0 1 2.5-2.5Z", "M16 8V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h2"];
const TICK: &[&str] = &["m5 12.5 4.5 4.5L19 7"];
const FOCUS: &[&str] = &["M20 13a8 8 0 1 1-16 0a8 8 0 1 1 16 0Z", "M12 9v4M9 2h6M17.5 6.5 19 5"];
const RESET: &[&str] = &["M3 12a9 9 0 1 0 3-6.7L3 8", "M3 3v5h5"];
const PLUS: &[&str] = &["M12 5v14M5 12h14"];
const CROSS: &[&str] = &["M18 6 6 18M6 6l12 12"];
// the prayer card's moon: a 90 px circle less the same circle 14 px up and to the left (104 px box)
const CRESCENT: &[&str] = &["M19.1633 4.8367A10.3846 10.3846 0 1 1 4.8367 19.1633A10.3846 10.3846 0 0 0 19.1633 4.8367Z"];
const S: Option<f32> = Some(1.9);
pub const TABS: usize = 13;
pub const TAB_NAMES: [&str; TABS] = ["الوسائط", "الصلاة", "المؤقت", "الصوت", "النظام", "ملاحظات", "الحافظة", "الماتشات", "التنبيهات", "راديو", "التطبيقات", "برو", "أدوات"];
/// The Matches tab: second in the row, once the matches are known.
pub const MATCHES: usize = 7;
/// Other apps' notifications: last in the row, unless Settings has it off.
pub const ALERTS: usize = 8;
/// The Qur'an radio: beside Prayer in the row, always there.
pub const RADIO: usize = 9;
/// The pinned apps: beside the radio in the row.
pub const APPS: usize = 10;
/// Pro, inside the capsule itself (3.6.57, Ahmed: «لا في الكبسولة»).
pub const PRO: usize = 11;
/// (3.6.64) «أدوات»: every tool Ahmed asked for, in one tab.
pub const TOOLS: usize = 12;
/// How many favourite chips the Radio tab shows at once (3.6.58: the station list
/// under the player is gone — the stations window has them all).
pub const RADIO_FAVS: usize = 6;
const ROW: [usize; TABS] = [0, MATCHES, 1, RADIO, APPS, TOOLS, PRO, 2, 3, 4, 5, 6, ALERTS];
const APPS_ICON: &[&str] = &["M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z"];
const TOOLS_ICON: &[&str] = &["M14.7 6.3a4.5 4.5 0 0 0-6 6L3 18l3 3 5.7-5.7a4.5 4.5 0 0 0 6-6L14 13l-3-3 3.7-3.7Z"];
const PRO_ICON: &[&str] = &["M12 2.6l2.3 6.4 6.4 2.3-6.4 2.3L12 21.4l-2.3-7.8-6.4-2.3 6.4-2.3z"];
const RADIO_ICON: &[&str] = &["M4.9 19.1a10 10 0 0 1 0-14.2M7.8 16.2a6 6 0 0 1 0-8.4M16.2 7.8a6 6 0 0 1 0 8.4M19.1 4.9a10 10 0 0 1 0 14.2", "M12 12h.01"];
/// A tab's name: one that is closing is smaller at once.
pub fn tab_font(open: bool) -> Font {
    font(if open { 14.0 } else { 12.0 }, 600)
}

/// The quiet shape's tab words, small enough for every name in one row.
fn quiet_font(open: bool) -> Font { font(if open { 12.0 } else { 11.5 }, if open { 700 } else { 500 }) }

/// The cover, ready to draw: at its size in the tab, in the notch, and its blurred glow.
#[derive(Default, Clone)]
pub struct Art {
    pub big: Pixels,
    pub small: Pixels,
    glow: Pixels,
    /// the banner's
    mid: Pixels,
}

const GLOW_M: usize = 54; // room for blur(18px) around the 132 px cover, CSS px

impl Art {
    pub fn from_bytes(kit: &Kit, bytes: &[u8], k: f32) -> Result<Art> {
        let side = |v: f32| (v * k).round() as u32;
        Ok(Self::finish(kit.decode_square(bytes, side(132.0))?, kit.decode_square(bytes, side(20.0))?, kit.decode_square(bytes, side(54.0))?, &kit.decode_square(bytes, 132)?))
    }

    /// renderer.js placeholderArt: a gradient with a note, its hue from the song's name.
    pub fn placeholder(kit: &Kit, seed: &str, k: f32) -> Result<Art> {
        let hue = seed.chars().fold(210u32, |h, c| (h * 31 + c.encode_utf16(&mut [0; 2])[0] as u32) % 360);
        let draw = |side: f32| -> Result<Pixels> {
            let s = Surface::new(kit, side as i32, side as i32, side / 160.0)?;
            s.begin();
            s.linear(Rect::new(0.0, 0.0, 160.0, 160.0), 0.0, Rect::new(0.0, 0.0, 160.0, 160.0), 135.0, &[(0.0, hsl(hue, 0.70, 0.58)), (1.0, hsl((hue + 45) % 360, 0.65, 0.28))])?;
            s.icon(kit, COVER_NOTE, Rect::new(32.0, 32.0, 96.0, 96.0), None, white(0.88))?;
            s.end()?;
            Ok(Pixels { w: side as usize, h: side as usize, px: s.pixels().to_vec() })
        };
        Ok(Self::finish(draw((132.0 * k).round())?, draw((20.0 * k).round())?, draw((54.0 * k).round())?, &draw(132.0)?))
    }

    /// .m-art-glow: the cover, its corners rounded, blur(18px) saturate(1.6)
    fn finish(big: Pixels, small: Pixels, mid: Pixels, one: &Pixels) -> Art {
        let side = one.w + 2 * GLOW_M;
        let mut f = vec![0f32; side * side * 4];
        for y in 0..one.h {
            for x in 0..one.w {
                let (dx, dy) = ((18.0 - x as f32 - 0.5).max(x as f32 + 0.5 - (one.w as f32 - 18.0)).max(0.0), (18.0 - y as f32 - 0.5).max(y as f32 + 0.5 - (one.h as f32 - 18.0)).max(0.0));
                let a = (18.5 - dx.hypot(dy)).clamp(0.0, 1.0);
                for c in 0..4 {
                    f[((y + GLOW_M) * side + x + GLOW_M) * 4 + c] = one.px[(y * one.w + x) * 4 + c] as f32 * a;
                }
            }
        }
        blur::blur::<4>(&mut f, side, side, 18.0);
        f.chunks_exact_mut(4).for_each(|p| blur::saturate(p, 1.6));
        Art { big, small, mid, glow: Pixels { w: side, h: side, px: f.iter().map(|v| v.round() as u8).collect() } }
    }
}

fn hsl(h: u32, s: f32, l: f32) -> Rgba {
    let f = |n: f32| {
        let k = (n + h as f32 / 30.0) % 12.0;
        255.0 * (l - s * l.min(1.0 - l) * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0))
    };
    Rgba(f(0.0), f(8.0), f(4.0), 1.0)
}

/// The card shape chosen in Settings › المظاهر (features.lookJson.mode, prefs-modes.js).
/// (3.6.53) The native island reads it at last: every shape changes the open card.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub enum Shape {
    #[default]
    Classic,
    /// m1: a vertical icon rail down the side instead of a tab row
    Rail,
    /// m2: the artwork fills the card and the controls float on it
    Artwork,
    /// m3: a portrait panel: artwork on top, controls under it
    Narrow,
    /// m4: one capsule: the pill and the open card are the same shape
    Capsule,
    /// m5: a hairline cuts the card in two: information, then controls
    Split,
    /// m6: two cards peek below the open one
    Stack,
    /// m7: text-only tabs, hairlines, nothing filled in
    Quiet,
    /// m8: a dock of icons along the card's bottom edge
    Dock,
}
impl Shape {
    pub fn parse(s: &str) -> Shape {
        match s {
            "m1" => Shape::Rail,
            "m2" => Shape::Artwork,
            "m3" => Shape::Narrow,
            "m4" => Shape::Capsule,
            "m5" => Shape::Split,
            "m6" => Shape::Stack,
            "m7" => Shape::Quiet,
            "m8" => Shape::Dock,
            _ => Shape::Classic,
        }
    }
    /// The open island's width, height and corner radius in this shape. The rail and the
    /// dock add their own room beside/below the classic card, so no tab's content moves;
    /// the narrow panel is the media player's portrait (other tabs keep the full card).
    pub fn size(&self, tab: usize) -> (f32, f32, f32) {
        match self {
            Shape::Rail => (OPEN.0 + 52.0, OPEN.1, OPEN.2),
            Shape::Dock => (OPEN.0, OPEN.1 + 54.0, OPEN.2),
            Shape::Narrow if tab == 0 => (380.0, 330.0, 38.0),
            Shape::Capsule => (OPEN.0, OPEN.1, 124.0),
            _ => OPEN,
        }
    }
    /// The classic card inside the open island: where tab content is laid out.
    pub fn content(&self, r: Rect, tab: usize) -> Rect {
        match self {
            Shape::Rail => Rect::new(r.x, 0.0, OPEN.0, OPEN.1),
            Shape::Dock => Rect::new(r.x, 0.0, OPEN.0, OPEN.1),
            _ => Rect::new(r.x, 0.0, r.w, if *self == Shape::Narrow && tab == 0 { r.h } else { OPEN.1.min(r.h) }),
        }
    }
}

/// The song and the small facts the open island shows.
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Facts {
    /// the card shape from Settings › المظاهر
    pub shape: Shape,
    /// tabs Settings hid (tabMedia/tabPrayer/tabTimer/tabSystem), by tab index
    pub hidden: [bool; TABS],
    /// Settings › slideClock: the clock beside the tabs
    pub hide_clock: bool,
    /// the player's name
    pub app: String,
    pub time: String,
    pub temp: Option<String>,
    /// how a song shows on the closed notch
    pub played: Played,
    pub side: Side,
    pub has: bool,
    pub title: String,
    pub artist: String,
    /// said in the artist's place for a moment, in red
    pub oops: Option<&'static str>,
    /// the user keeps the island open: its pin is lit
    pub kept: bool,
    pub playing: bool,
    pub pos: f32,
    pub dur: f32,
    pub browser: bool,
    pub lyric: Option<String>,
    pub vol: f32,
    pub muted: bool,
    /// the microphone is muted
    pub mic_off: bool,
    /// the look of the closed notch, and what some of them show
    pub face: Face,
    /// where the mouse is, to the eyes: -1, 0, 1
    pub gaze: i8,
    /// nobody has touched the computer for a while
    pub asleep: bool,
    /// the ring: how much of it, its colour, and its words (none: the time)
    pub ring: Option<(f32, Rgba, String)>,
    /// today's match of the team, and its colours
    pub today: Option<(String, [Rgba; 2])>,
    /// how loud the sound is now, for the sound line
    pub beat: f32,
    pub sound: sound::View,
    pub sys: system::View,
    pub lists: lists::View,
    /// None: not known yet, and no tab for them
    pub matches: Option<matches::View>,
    /// None: turned off, and no tab for them
    pub inbox: Option<inbox::View>,
    /// the dot of the notifications not seen yet: 0 is none, 1 is there
    pub dot: f32,
    /// the open tab, 0 Media .. 6 Clipboard, 7 Matches, 8 Alerts, 9 Radio
    pub tab: usize,
    /// the Qur'an radio: its stations, the chosen one, and whether it plays
    pub radio: radio_tab::View,
    /// the pinned apps and their picker
    pub apps: apps_tab::View,
    /// the account and plan, for the Pro tab
    pub pro: pro_tab::View,
    /// the tools tab (3.6.64)
    pub tools: tools_tab::View,
    /// None: the times are not known yet
    pub prayer: Option<prayer::View>,
    pub alerts: bool,
    pub timer: timer::View,
    pub toast: Toast,
    /// the screen is recorded: for how many seconds
    pub rec: Option<u32>,
    /// what Claude is doing, on the closed notch when nothing else has it
    pub ai: Option<ai::View>,
    /// the card's text was just copied
    pub copied: bool,
    /// it is being read: its time stands
    pub paused: bool,
}
impl Facts {
    /// The closed island is a recording's, or Barcelona's match's (a running timer comes before that).
    pub fn taken(&self) -> bool {
        self.rec.is_some() || !self.timer.notch && (self.ai.is_some() || self.matches.as_ref().is_some_and(|m| m.live()))
    }
    /// The closed notch is Claude's.
    pub fn ai_shown(&self) -> Option<ai::View> {
        self.ai.filter(|_| self.rec.is_none() && !self.timer.notch && !self.matches.as_ref().is_some_and(|m| m.live()))
    }
}

/// What an alert in the notch is about.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub enum Note {
    /// a prayer soon
    #[default]
    Soon,
    /// a prayer's time (gold)
    Prayer,
    /// the timer's end
    Done,
    Volume,
    MicOff,
    MicOn,
    Bright,
    /// an app started to use the microphone, the camera
    MicUsed,
    CamUsed,
    /// the graphics card is hot
    Hot,
    Charging,
    Battery,
    Low,
    /// the keyboard's language
    Keys,
    Caps,
    CapsOff,
    NetOn,
    NetOff,
    /// a meeting soon, and one that starts
    Meet,
    MeetNow,
    /// a copied address, colour, sum, long text, picture
    Link,
    Color,
    Math,
    Words,
    Shot,
    /// a recording was saved
    Video,
    /// the code for the phone, and what came from it
    Phone,
    /// a newer version of Finish Island
    Update,
    /// another app's notification, or how many waited while the user focused
    App,
}
/// Where the dots of the microphone and camera in use are.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub enum Dots {
    #[default]
    None,
    Closed,
    Toast,
    Open,
}
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Toast {
    pub note: Note,
    /// it stays under the cursor
    pub stays: bool,
    pub label: String,
    pub value: String,
    /// the volume's or the brightness's bar on its way, or the battery's
    pub level: f32,
    /// the copied colour, or the app's
    pub color: Option<Rgba>,
    /// a notification: who it is from, what it says, and as much of that as two lines hold
    pub title: String,
    pub body: String,
    pub short: String,
    /// its size, without an icon, and shown whole
    pub size: (f32, f32),
    pub plain: bool,
    pub full: bool,
    /// the address for the phone's camera
    pub code: Option<qr::Code>,
    /// what came from the phone
    pub kind: Kind,
}
/// How far an alert's icon is turned as it rings, `t` seconds after it came.
fn bell(t: Option<f32>) -> f32 {
    t.map(|t| t - 0.35).filter(|t| *t > 0.0).map_or(0.0, |t| (t * 26.0).sin() * 0.3 * (-3.0 * t).exp())
}
/// The code for the phone, and what came from it.
const CODE_CARD: (f32, f32, f32) = (400.0, 146.0, 30.0);
const CAME: (f32, f32, f32) = (400.0, 66.0, 26.0);
/// A notification: its size, where its words start and how far its button is from the end.
const NOTE_SIZE: (f32, f32) = (410.0, 92.0);
const NOTE_X: f32 = 90.0;
const NOTE_END: f32 = 18.0;
const NOTE_NAME: Font = Font { size: 17.0, weight: 700, spacing: -0.1, tabular: false, mono: false };
const NOTE_TEXT: Font = Font { size: 14.5, weight: 500, spacing: 0.0, tabular: false, mono: false };
const NOTE_LINE: f32 = 19.5;
/// How long the parts of a notification are on their way.
pub const COMES: f32 = 0.65;
const PILL: Font = Font { size: 13.0, weight: 700, spacing: 0.0, tabular: true, mono: false };
impl Toast {
    /// Width, height, corner radius.
    pub fn room(&self) -> (f32, f32, f32) {
        match self.note {
            Note::App => (self.size.0, self.size.1, 28.0),
            Note::Phone if self.code.is_some() => CODE_CARD,
            Note::Phone | Note::Update => CAME,
            _ => TOAST,
        }
    }
    /// Rings go out from the notch with it.
    pub fn matters(&self) -> bool {
        matches!(self.note, Note::App | Note::Low | Note::Hot | Note::MeetNow)
    }
    /// The internet is gone: a red light with it.
    pub fn lost(&self) -> bool {
        self.note == Note::NetOff && self.value.is_empty()
    }
    /// A notification is made of the open island's glass; the other alerts are black.
    pub fn clear(&self) -> bool {
        self.note == Note::App
    }
    fn arabic(&self) -> bool {
        rtl(if self.body.is_empty() { &self.title } else { &self.body })
    }
    /// All of a notification's width but its words'.
    pub fn around(&self, kit: &Kit) -> f32 {
        NOTE_X + 14.0 + self.pill(kit) + NOTE_END
    }
    fn pill(&self, kit: &Kit) -> f32 {
        kit.measure(&self.value, PILL) + 32.0
    }
    /// The size that fits its words, and the height that holds all of them.
    pub fn fit(&mut self, kit: &Kit) -> f32 {
        let around = self.around(kit);
        let lines = |w: f32| kit.lines(&self.body, NOTE_TEXT, w - around);
        let w = if lines(NOTE_SIZE.0) > 2 { NOTE_SIZE.0 + 90.0 } else { NOTE_SIZE.0 };
        self.size = (w, NOTE_SIZE.1);
        self.short = kit.cut(&self.body, NOTE_TEXT, w - around, 2);
        NOTE_SIZE.1 + (lines(w) as f32 - 2.0).clamp(0.0, 7.0) * NOTE_LINE
    }
}
/// A copied colour, as CSS writes them (what smartclip.rs lets through).
pub fn css_color(t: &str) -> Option<Rgba> {
    if let Some(h) = t.strip_prefix('#') {
        let d: Vec<f32> = h.chars().filter_map(|c| c.to_digit(16)).map(|v| v as f32).collect();
        let v: Vec<f32> = if d.len() < 6 { d.iter().map(|v| v * 17.0).collect() } else { d.chunks_exact(2).map(|p| p[0] * 16.0 + p[1]).collect() };
        return (v.len() >= 3).then(|| Rgba(v[0], v[1], v[2], v.get(3).map_or(1.0, |a| a / 255.0)));
    }
    let v: Vec<(f32, bool)> = t.split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '%')).filter(|p| !p.is_empty()).filter_map(|p| Some((p.trim_end_matches('%').parse().ok()?, p.ends_with('%')))).collect();
    let part = |(v, percent): (f32, bool), of: f32| if percent { v / 100.0 * of } else { v };
    let [a, b, c] = *v.get(..3)? else { return None };
    let o = v.get(3).map_or(1.0, |o| part(*o, 1.0)).clamp(0.0, 1.0);
    let to = if t.to_ascii_lowercase().starts_with("hsl") { hsl(a.0 as u32 % 360, (b.0 / 100.0).min(1.0), (c.0 / 100.0).min(1.0)) } else { let f = |v| part(v, 255.0).min(255.0); Rgba(f(a), f(b), f(c), 1.0) };
    Some(to.alpha(o))
}

/// A tab button on its way: the gap, the name's room and its opacity, and its colour.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct TabLook {
    pub gap: f32,
    pub room: f32,
    pub name: f32,
    pub ink: f32,
}
pub fn tab_looks(open: usize) -> [TabLook; TABS] {
    std::array::from_fn(|i| if i == open { TabLook { gap: 7.0, room: 90.0, name: 1.0, ink: 1.0 } } else { TabLook::default() })
}

/// What the island is just now: its light and its sheen follow at once.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Look {
    Closed,
    Open,
    /// a notification: the open island's glass, thicker
    Note,
    Alert,
    Card,
    /// the internet is gone
    Lost,
}

/// Under the mouse, 0..1 each (they fade as in the page).
#[derive(Clone, Copy, Debug)]
pub struct Touch {
    pub hover: [f32; TARGETS],
    pub press: [f32; TARGETS],
}
impl Default for Touch {
    fn default() -> Self {
        Self { hover: [0.0; TARGETS], press: [0.0; TARGETS] }
    }
}
pub const TARGETS: usize = 190;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Target {
    Tab(usize), // 0 Media .. 6 Clipboard, 7 Matches
    Settings,
    /// the pin beside it: the island stays open
    Keep,
    PopOut,
    Prev,
    Toggle,
    Next,
    Seek,
    Bell,
    Copy,
    Close,
    Preset(usize),
    Focus,
    Reset,
    Minus,
    Plus,
    Start,
    Add,
    /// one of the user's own days
    Drop(usize),
    Volume,
    /// the button that opens a list: 0 speakers, 1 microphones
    Pick(usize),
    /// an app's volume
    App(usize),
    /// a device in the open list
    Device(usize),
    Bright,
    Boost,
    /// the line a note is written in
    Write,
    /// a note or a clip, its button on the right, and the one that shows it whole
    Row(usize),
    RowEnd(usize),
    RowWhole(usize),
    Clear,
    /// "Send and receive", with the phone
    Phone,
    /// 0 the big match, 1 and 2 the rows in sight; in an opened one 3 back, 4 its lineups
    Game(usize),
    Back,
    FullPin,
    FullCopy,
    /// what came while the user focused, and its cross
    Missed,
    MissedClear,
    /// the new day's form: its name, a part of its date (1 to 3), the calendar and Add
    FormName,
    FormDate(usize),
    FormMonth,
    FormAdd,
    /// the Matches tab's buttons, as matches.rs numbers them
    Table(usize),
    /// a favourite chip under the Radio player, its slot in sight (0..RADIO_FAVS)
    RadioFav(usize),
    /// the Radio tab's play/stop button, and its volume line
    RadioPlay,
    RadioVol,
    /// the station before/after, and the «مغلق» chip that keeps the island open
    RadioPrev,
    RadioNext,
    RadioLock,
    /// «عرض الإذاعات»: the stations beside the island
    RadioOpen,
    /// a pinned app tile, the add and edit buttons, a picker row, its search line
    AppTile(usize),
    AppsAdd,
    AppsEdit,
    AppsPick(usize),
    AppsSearch,
    /// the Pro tab's buttons: Settings' Pro section, the accounts site, ask again
    ProSettings,
    ProSite,
    ProRefresh,
    /// the Tools tab: a category chip, a tool in the grid, a panel button, back, the input line
    ToolCat(usize),
    ToolPick(u32),
    ToolBtn(u32),
    ToolBack,
    ToolInput,
}
impl Target {
    pub fn index(self) -> usize {
        match self {
            Target::Tab(MATCHES) => 75,
            Target::Tab(ALERTS) => 93,
            Target::Tab(RADIO) => 86,
            Target::Tab(APPS) => 137,
            Target::Tab(PRO) => 138,
            Target::Tab(i) => i,
            Target::Settings => 7,
            Target::PopOut => 8,
            Target::Prev => 9,
            Target::Toggle => 10,
            Target::Next => 11,
            Target::Seek => 12,
            Target::Bell => 13,
            Target::Copy => 14,
            Target::Close => 15,
            Target::Preset(i) => 16 + i,
            Target::Focus => 20,
            Target::Reset => 21,
            Target::Minus => 22,
            Target::Plus => 23,
            Target::Start => 24,
            Target::Add => 25,
            // no more than four are in sight at once
            Target::Drop(i) => 26 + i % 6,
            Target::Volume => 32,
            Target::Pick(i) => 33 + i,
            Target::App(i) => 35 + i % 8,
            Target::Device(i) => 43 + i % 8,
            Target::Bright => 51,
            Target::Write => 52,
            Target::Row(i) => 53 + i % 4,
            Target::RowEnd(i) => 57 + i % 4,
            Target::RowWhole(i) => 61 + i % 4,
            Target::Clear => 65,
            Target::Back => 66,
            Target::FullPin => 67,
            Target::FullCopy => 68,
            Target::Missed => 69,
            Target::MissedClear => 70,
            Target::FormName => 71,
            Target::FormDate(_) => 72,
            Target::FormMonth => 73,
            Target::FormAdd => 74,
            Target::Table(i) => 76 + i.min(7),
            Target::Phone => 84,
            Target::Game(i) => 87 + i.min(4),
            Target::Boost => 85,
            Target::Keep => 92,
            Target::RadioFav(i) => 140 + i % RADIO_FAVS,
            Target::RadioPlay => 99,
            Target::RadioVol => 100,
            Target::RadioOpen => 101,
            Target::RadioPrev => 102,
            Target::RadioNext => 103,
            Target::RadioLock => 104,
            Target::AppTile(i) => 113 + i % apps_tab::SHOWN,
            Target::AppsAdd => 125,
            Target::AppsEdit => 126,
            Target::AppsPick(i) => 127 + i % apps_tab::PICK_ROWS,
            Target::AppsSearch => 135,
            Target::ProSettings => 105,
            Target::ProSite => 106,
            Target::ProRefresh => 107,
            Target::Tab(TOOLS) => 150,
            Target::ToolCat(i) => 151 + i % 5,
            Target::ToolPick(id) => 156 + (id as usize) % 16,
            Target::ToolBtn(id) => 172 + (id as usize) % 16,
            Target::ToolBack => 188,
            Target::ToolInput => 189,
        }
    }
}

/// A layer on its way in or out: opacity, blur (CSS px), scale.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Layer {
    pub opacity: f32,
    pub blur: f32,
    pub scale: f32,
}
impl Layer {
    pub const IN: Layer = Layer { opacity: 1.0, blur: 0.0, scale: 1.0 };
    pub const OUT: Layer = Layer { opacity: 0.0, blur: 6.0, scale: 0.92 };
}

/// What the island touches: its corners there are square.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub enum Pose {
    #[default]
    Top,
    /// lower on the screen: nothing
    Low,
    Left,
    Right,
}
impl Pose {
    pub fn side(self) -> bool {
        matches!(self, Pose::Left | Pose::Right)
    }
    /// The island's box, going on past the edge it touches.
    fn body(self, r: Rect) -> Rect {
        match self {
            Pose::Top => Rect { y: -60.0, h: r.y + r.h + 60.0, ..r },
            Pose::Low => r,
            Pose::Left => Rect { x: r.x - 60.0, w: r.w + 60.0, ..r },
            Pose::Right => Rect { w: r.w + 60.0, ..r },
        }
    }
}

/// What the island says closed on the screen's side, beside the time.
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Side {
    /// "24 Thu"
    pub day: String,
    pub sky: Option<&'static [&'static str]>,
    /// the processor and the memory, 0..1
    pub load: Option<(f32, f32)>,
    /// the next prayer, and how long until it
    pub next: Option<(String, String)>,
}

/// One picture of the island, every moving value already worked out.
#[derive(Clone, Debug)]
pub struct Frame {
    pub pose: Pose,
    pub cx: f32,
    pub w: f32,
    pub h: f32,
    pub r: f32,
    pub is_line: bool,
    /// closed (0) to open (1) shadows; may pass 1 on the way
    pub shadow: f32,
    pub tint: f32,
    pub look: Look,
    /// 0: the open island's tint and shadows, 1: the card's
    pub carded: f32,
    pub edge: f32,
    pub glow: f32,
    pub info: Layer,
    pub compact: Layer,
    pub toast: Layer,
    pub card: Layer,
    pub open: Layer,
    /// the next song's banner
    pub peek: Layer,
    pub tabs: [TabLook; TABS],
    /// the light box behind the open tab: from the row's left, and how wide
    pub thumb: (f32, f32),
    /// the open tab arriving: 0..1 (it springs)
    pub view: f32,
    /// how much of the card's time is left; None: left out (time_bar() puts it on top)
    pub left: Option<f32>,
    /// the cover: playing 1, paused 0
    pub art: f32,
    pub art_glow: f32,
    /// the wave's clock, seconds; None: left out (draw_wave() puts it on top)
    pub wave: Option<f32>,
    /// the gear's turn, 0..1 (it springs, so not the same as its hover)
    pub gear: f32,
    /// a screen recorder runs: the solid look
    pub solid: bool,
    /// the muted microphone's mark is on the notch
    pub mark: bool,
    pub dots: Dots,
    /// the dots growing in, 0..1 (they spring)
    pub dot: f32,
    /// seconds since a goal, or since an alert that matters
    pub party: Option<f32>,
}
/// How long they last: a goal's band and its score, an alert's rings.
pub const CHEER: f32 = 2.6;
pub const RINGS: f32 = 1.5;

impl Frame {
    pub fn rect(&self) -> Rect {
        Rect::new(self.cx - self.w / 2.0, 0.0, self.w, self.h)
    }
}

/// What lies over a moving theme's effect: where, the picture over black, and how much shows through.
pub struct Over {
    pub at: RECT,
    over: Vec<u8>,
    through: Vec<u8>,
}
impl Over {
    /// From the pixels of `at` over white and over black.
    pub fn new(at: RECT, white: &[u8], over: Vec<u8>) -> Over {
        Over { at, through: Self::through(white, &over).collect(), over }
    }
    fn through<'a>(white: &'a [u8], over: &'a [u8]) -> impl Iterator<Item = u8> + 'a {
        white.chunks_exact(4).zip(over.chunks_exact(4)).map(|(w, b)| w[1].saturating_sub(b[1]))
    }
    /// Only the box `r` of it anew (inside `at`).
    pub fn patch(&mut self, r: RECT, white: &[u8], over: &[u8]) {
        let (all, w) = ((self.at.right - self.at.left) as usize, (r.right - r.left) as usize);
        for (y, (white, over)) in white.chunks_exact(w * 4).zip(over.chunks_exact(w * 4)).enumerate() {
            let at = ((r.top - self.at.top) as usize + y) * all + (r.left - self.at.left) as usize;
            self.over[at * 4..][..w * 4].copy_from_slice(over);
            self.through[at..at + w].iter_mut().zip(Self::through(white, over)).for_each(|(to, v)| *to = v);
        }
    }
    /// The pixels of a box of the picture.
    pub fn cut(s: &Surface, r: RECT) -> Vec<u8> {
        let mut all = Vec::with_capacity(((r.right - r.left) * (r.bottom - r.top) * 4) as usize);
        Self::rows(s, r).for_each(|r| all.extend_from_slice(&s.pixels()[r]));
        all
    }
    fn rows(s: &Surface, r: RECT) -> impl Iterator<Item = std::ops::Range<usize>> {
        let w = s.w;
        (r.top..r.bottom).map(move |y| ((y * w + r.left) * 4) as usize..((y * w + r.right) * 4) as usize)
    }
    /// The effect with it on top, into the window's picture: all of it at every step, so four pixels at once.
    pub fn lay(&self, s: &Surface, fx: &Fx) {
        use std::arch::x86_64::*;
        let w = (self.at.right - self.at.left) as usize;
        let px = s.pixels_mut();
        for (((row, over), through), fx) in Self::rows(s, self.at).zip(self.over.chunks_exact(w * 4)).zip(self.through.chunks_exact(w)).zip(fx.px.chunks_exact(fx.w * 4)) {
            let row = &mut px[row];
            let mut mixed = |x: usize| {
                let (to, o, t, f) = (&mut row[x * 4..][..16], &over[x * 4..][..16], &through[x..][..4], &fx[x * 4..][..16]);
                let t = i32::from_ne_bytes([t[0], t[1], t[2], t[3]]);
                // SAFETY: SSE2 is part of every x86-64, and each slice is just sixteen bytes long.
                unsafe {
                    let o = _mm_loadu_si128(o.as_ptr() as *const _);
                    let v = if t == 0 { o } else {
                        // the effect's light through it, with the fourth byte left out: the picture has its own
                        let f = _mm_and_si128(_mm_loadu_si128(f.as_ptr() as *const _), _mm_set1_epi32(0x00ff_ffff));
                        let t = _mm_cvtsi32_si128(t);
                        let t = _mm_unpacklo_epi8(t, t);
                        let t = _mm_unpacklo_epi16(t, t);
                        let no = _mm_setzero_si128();
                        let part = |f: __m128i, t: __m128i| {
                            let v = _mm_add_epi16(_mm_mullo_epi16(f, t), _mm_set1_epi16(128));
                            _mm_srli_epi16::<8>(_mm_add_epi16(v, _mm_srli_epi16::<8>(v)))
                        };
                        let lit = _mm_packus_epi16(part(_mm_unpacklo_epi8(f, no), _mm_unpacklo_epi8(t, no)), part(_mm_unpackhi_epi8(f, no), _mm_unpackhi_epi8(t, no)));
                        _mm_adds_epu8(o, lit)
                    };
                    _mm_storeu_si128(to.as_mut_ptr() as *mut _, v);
                }
            };
            (0..w / 4).for_each(|i| mixed(i * 4));
            if w % 4 > 0 {
                mixed(w - 4);
            }
        }
    }
}

/// A song on the closed notch (Settings).
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub enum Played {
    /// light over all of it
    #[default]
    Full,
    /// a small wave at its end
    Small,
    /// only its cover, and the time
    Cover,
}
impl Played {
    pub fn parse(s: &str) -> Played {
        match s {
            "small" => Played::Small,
            "none" => Played::Cover,
            _ => Played::Full,
        }
    }
}

pub struct Scene {
    /// a moving theme's effect while the island is open, and the picture of it
    pub fx: Option<Fx>,
    /// (3.6.62) the paid/photo themes' gentle-motion clock, seconds
    pub motion_t: f32,
    pub fx_bmp: Option<ID2D1Bitmap>,
    /// this colour in the effect's place: what lies over it is taken apart from two such pictures
    pub plate: Option<Rgba>,
    glass: Option<Pixels>,
    glass_bmp: Option<ID2D1Bitmap>,
    /// a photo theme's picture (CR7, a paid figure), decoded once and named by a hash
    /// of its bytes — length alone let one theme wear another's picture (3.6.59);
    /// the bool: a transparent figure, stood at the side instead of covering
    photo: Option<(u64, Pixels, bool)>,
    photo_bmp: Option<ID2D1Bitmap>,
    art: Art,
    card: Option<Card>,
    /// the cover's bitmaps on the main surface and on the one aside
    art_bmp: [Option<[ID2D1Bitmap; 4]>; 2],
    /// the alert's picture: what was copied, or the app's icon
    pic: Option<Pixels>,
    /// a long notification's words, drawn once
    /// the clubs' pictures, in the notch and larger
    crests: std::collections::HashMap<String, [Pixels; 2]>,
    /// the icons of the apps in the Alerts tab, each once
    apps: std::collections::HashMap<String, Pixels>,
    /// where a layer on its way in or out is drawn first
    aside: Option<Surface>,
}

/// A club's picture in the notch and in a row, and the larger one, CSS px.
const CREST: f32 = 19.0;
const CREST_BIG: f32 = 48.0;
/// A row of the Matches tab, and how many are in sight.
const MATCH_ROW: f32 = 36.0;
pub const MATCH_ROWS: usize = 2;
/// The standings: the line of buttons over them, and a line of theirs.
const TABLE_HEAD: f32 = 36.0;
const TABLE_LINE: f32 = 30.0;

/// The Matches tab's buttons: the standings', and over these the way back, the league's name and
/// the leagues to choose from.
fn table_parts(kit: &Kit, x: f32, v: &matches::View) -> Vec<(Target, Rect)> {
    let wide = |t: &str| kit.measure(t, SWITCH) + 18.0;
    let Some(t) = &v.table else {
        return if v.leagues { vec![(Target::Table(1), Rect::new(x + 8.0, 62.0, wide("الجدول"), 22.0))] } else { vec![] };
    };
    let (mut l, mut at) = (vec![], x + 10.0);
    if t.back {
        for (i, name) in ["الماتشات", "الجدول"].into_iter().enumerate() {
            l.push((Target::Table(i), Rect::new(at, 61.0, wide(name), 22.0)));
            at += wide(name);
        }
        at += 6.0;
    }
    l.push((Target::Table(2), Rect::new(at, 61.0, kit.measure(t.name, LEAGUE) + if t.many { 30.0 } else { 14.0 }, 22.0)));
    let n = t.choose.as_ref().map_or(0, |c| c.len()).min(matches::LINES);
    l.extend((0..n).map(|i| (Target::Table(3 + i), Rect::new(x + 6.0, 54.0 + TABLE_HEAD + i as f32 * TABLE_LINE, OPEN.0 - 44.0, TABLE_LINE))));
    l
}
/// What opens a match, or the opened one's two buttons.
fn game_parts(kit: &Kit, x: f32, v: &matches::View) -> Vec<(Target, Rect, &'static str)> {
    let wide = |t: &str| kit.measure(t, SWITCH) + 18.0;
    let right = x + OPEN.0 - 40.0;
    let opens = |i: usize| v.opens.get(i) == Some(&true);
    if let Some(g) = &v.game {
        let said = if g.lineups { "الأحداث" } else { "التشكيلات" };
        return vec![(Target::Game(3), Rect::new(x + 8.0, 62.0, wide("الماتشات"), 22.0), "الماتشات"), (Target::Game(4), Rect::new(right - wide(said), 62.0, wide(said), 22.0), said)];
    }
    if v.table.is_some() {
        return vec![];
    }
    let mut l = vec![];
    if opens(0) {
        let said = if v.big.stage == matches::Stage::Soon { "الفرق" } else { "الأحداث" };
        l.push((Target::Game(0), Rect::new(right - wide(said) + 6.0, 62.0, wide(said) - 6.0, 22.0), said));
    }
    l.extend((0..MATCH_ROWS).filter(|i| opens(1 + v.at + i)).map(|i| (Target::Game(1 + i), Rect::new(x + 4.0, 172.0 + i as f32 * MATCH_ROW, OPEN.0 - 40.0, MATCH_ROW - 4.0), "")));
    l
}
const SWITCH: Font = font(11.5, 600);
const LEAGUE: Font = font(12.5, 600);

/// Where the open island's parts are, for drawing and for the mouse.
pub struct Places {
    pub tabs: [Rect; TABS],
    /// the classic card the tab content stands in, whatever the shape
    content: Rect,
    seg: Rect,
    gear: Rect,
    keep: Rect,
    clock: f32,
    /// how much of the time's words there is room for
    time_len: usize,
    /// None: no room for it
    temp: Option<f32>,
    art: Rect,
    title: (f32, f32),
    text_w: f32,
    eq: (f32, f32),
    pip: Option<Rect>,
    lyric_y: f32,
    progress: f32,
    pub bar: Rect,
    ctl: [Rect; 3],
    /// Ramadan's words in the Prayer tab, line by line
    ramadan: Vec<String>,
    /// the Timer tab's buttons, once it is open
    presets: Vec<(Target, Rect)>,
}

const TIME: Font = Font { size: 14.0, weight: 600, spacing: 0.0, tabular: true, mono: false };
const TITLE: Font = Font { size: 16.0, weight: 600, spacing: -0.16, tabular: false, mono: false };
const LYRIC: Font = font(13.0, 400);
const RAMADAN: Font = font(11.5, 600);
// the wave: a bar's width, the gap, the height
const BIG: (f32, f32, f32) = (3.0, 3.0, 18.0);
const SMALL: (f32, f32, f32) = (2.5, 2.0, 13.0);
const DIGITS: Font = Font { size: 12.0, weight: 500, spacing: 0.0, tabular: true, mono: false };

/// A text broken into lines no wider than width.
fn wrap(kit: &Kit, t: &str, f: Font, width: f32) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for w in t.split(' ') {
        match lines.last_mut() {
            Some(l) if kit.measure(&format!("{l} {w}"), f) <= width => *l += &format!(" {w}"),
            _ => lines.push(w.into()),
        }
    }
    lines
}

impl Places {
    /// How far a line of the song's words pushes the buttons down, and the title up.
    pub fn lower(kit: &Kit, f: &Facts) -> f32 {
        if f.lyric.is_some() { (8.0 + kit.line(LYRIC)) / 2.0 } else { 0.0 }
    }

    pub fn new(kit: &Kit, r: Rect, f: &Facts, looks: &[TabLook; TABS]) -> Places {
        // (3.6.53) the card shape: the rail and dock keep the classic card as their content,
        // the capsule insets it, the narrow panel is the media player's portrait
        let shape = f.shape;
        let content = shape.content(r, f.tab);
        let inset = if shape == Shape::Capsule { 30.0 } else { 0.0 };
        let (left, right) = (content.x + 16.0 + inset, content.x + content.w - 16.0 - inset);
        let shown: Vec<usize> = ROW.into_iter().filter(|i| !f.hidden[*i] && (f.matches.is_some() || *i != MATCHES) && (f.inbox.is_some() || *i != ALERTS)).collect();
        let mut tabs = [Rect::new(0.0, 0.0, 0.0, 0.0); TABS];
        let (more, pad) = (f.matches.is_some(), 2.0 * tab_pad(f));
        let seg;
        match shape {
            Shape::Rail => {
                // a vertical icon rail in the room beside the classic card
                let rx = r.x + OPEN.0 + 6.0;
                let step = (OPEN.1 - 20.0) / shown.len().max(1) as f32;
                for (n, i) in shown.iter().enumerate() {
                    tabs[*i] = Rect::new(rx, 10.0 + n as f32 * step, 40.0, step - 2.0);
                }
                seg = Rect::new(rx - 3.0, 7.0, 46.0, OPEN.1 - 14.0);
            }
            Shape::Dock => {
                // a dock of icons along the bottom edge, centred under the card;
                // twelve tabs stand a little closer so the dock stays inside it
                let (w, gap) = if shown.len() > 11 { (36.0, 3.0) } else { (40.0, 4.0) };
                let all = shown.len() as f32 * w + (shown.len().saturating_sub(1)) as f32 * gap;
                let mut x = r.x + (OPEN.0 - all) / 2.0;
                for i in &shown {
                    tabs[*i] = Rect::new(x, OPEN.1 + 9.0, w, 38.0);
                    x += w + gap;
                }
                seg = Rect::new(r.x + (OPEN.0 - all) / 2.0 - 8.0, OPEN.1 + 5.0, all + 16.0, 46.0);
            }
            Shape::Quiet => {
                // text-only tabs: every name, no icons, no filled pill; squeezed to fit
                let widths: Vec<f32> = shown.iter().map(|i| kit.measure(TAB_NAMES[*i], quiet_font(*i == f.tab)) + 10.0).collect();
                let total: f32 = widths.iter().sum::<f32>() + 2.0 * shown.len() as f32;
                let room = (right - 62.0 - left - 3.0).max(120.0);
                let squeeze = (room / total).min(1.0);
                let mut x = left + 3.0;
                for (i, w) in shown.iter().zip(widths) {
                    tabs[*i] = Rect::new(x, 13.0, w * squeeze, 30.0);
                    x += w * squeeze + 2.0;
                }
                seg = Rect::new(left, 10.0, x - 2.0 + 3.0 - left, 36.0);
            }
            _ => {
                // the tabs: icons, the open one with its name
                let mut x = left + 3.0;
                for i in &shown {
                    let l = looks[*i];
                    let cap = if shape == Shape::Narrow { 46.0 } else { 90.0 };
                    let name = if l.room > 0.0 { l.room.min(cap).min(kit.measure(TAB_NAMES[*i], tab_font(*i == f.tab))) } else { 0.0 };
                    let w = if *i == f.tab { 24.0 } else if shape == Shape::Narrow { 0.0 } else { pad } + 16.0 + l.gap + name;
                    tabs[*i] = Rect::new(x, 13.0, w, 30.0);
                    x += w + 2.0;
                }
                seg = Rect::new(left, 10.0, x - 2.0 + 3.0 - left, 36.0);
            }
        }
        let _ = more;
        let gear = Rect::new(right - 2.0 - 26.0, 15.0, 26.0, 26.0);
        let keep = Rect::new(gear.x - 27.0, 15.0, 26.0, 26.0);
        let hour = f.time.split(' ').next().unwrap_or_default();
        let clock_at = |t: &str| keep.x - 10.0 - kit.measure(t, TIME);
        let end = match shape {
            Shape::Rail | Shape::Dock => left,
            Shape::Quiet => seg.x + seg.w,
            // where the row ends once the open tab has its whole name
            _ => left + 3.0 + (tabs_shown(f) - 1) as f32 * (pad + 18.0) + 47.0 + kit.measure(TAB_NAMES[f.tab], tab_font(true)) + 3.0,
        };
        let time_len = if f.hide_clock || (shape == Shape::Narrow && f.tab == 0) || clock_at(hour) < end + 8.0 { 0 } else if clock_at(&f.time) >= end + 8.0 { f.time.len() } else { hour.len() };
        let clock_x = clock_at(&f.time[..time_len]);
        let temp_x = clock_x - 12.0 - f.temp.as_deref().map_or(0.0, |t| kit.measure(t, font(13.0, 600)));
        // Media, centred in what the top row leaves
        let mid = 54.0 + (content.h - 54.0 - 16.0).max(0.0) / 2.0;
        let lyric = 2.0 * Self::lower(kit, f);
        let (art, bx, bw, top, head_mid, pip, eq_x, progress, c, cx);
        if shape == Shape::Narrow && f.tab == 0 {
            // portrait: artwork on top, title and controls under it, all centred
            let cx0 = r.x + r.w / 2.0;
            art = Rect::new(cx0 - 62.0, 58.0, 124.0, 124.0);
            bx = r.x + 28.0;
            bw = r.w - 56.0;
            top = 192.0;
            head_mid = top + 19.0;
            pip = None;
            eq_x = right - 27.0;
            progress = top + 52.0 + lyric;
            c = progress + 24.0;
            cx = cx0;
        } else {
            art = Rect::new(left, mid - 66.0, 132.0, 132.0);
            bx = left + 132.0 + 16.0;
            bw = right - bx;
            top = mid - (116.875 + lyric) / 2.0;
            head_mid = top + 38.875 / 2.0;
            pip = (f.browser && !crate::startup::store()).then(|| Rect::new(right - 30.0, head_mid - 15.0, 30.0, 30.0));
            eq_x = right - 27.0 - if pip.is_some() { 42.0 } else { 0.0 };
            progress = top + 46.875 + lyric;
            c = progress + 26.0;
            cx = bx + bw / 2.0;
        }
        Places {
            content,
            presets: if f.tab == 2 { timer_parts(kit, content) } else { vec![] },
            tabs,
            seg,
            gear,
            keep,
            clock: clock_x,
            time_len,
            temp: (temp_x >= end + 10.0 && time_len > 0).then_some(temp_x),
            art,
            title: (bx, top),
            text_w: if shape == Shape::Narrow && f.tab == 0 { bw } else { eq_x - 12.0 - bx },
            eq: (eq_x, head_mid - 9.0),
            pip,
            lyric_y: top + 46.875,
            progress,
            ramadan: f.prayer.as_ref().filter(|_| f.tab == 1).and_then(|v| v.ramadan.as_deref()).map_or(vec![], |t| wrap(kit, t, RAMADAN, 162.0)),
            bar: Rect::new(bx + 44.0, progress, bw - 88.0, 18.0),
            ctl: [Rect::new(cx - 74.0, c + 4.0, 36.0, 36.0), Rect::new(cx - 22.0, c, 44.0, 44.0), Rect::new(cx + 38.0, c + 4.0, 36.0, 36.0)],
        }
    }

    /// Where the light box behind the open tab goes, from the row's left.
    pub fn thumb(&self, tab: usize) -> (f32, f32) {
        ((self.tabs[tab].x - self.seg.x).round(), self.tabs[tab].w.round())
    }

    /// How far Ramadan's lines push the rest up, and down.
    fn more(&self) -> f32 {
        if self.ramadan.is_empty() { 0.0 } else { self.ramadan.len() as f32 * 8.0 + 3.0 }
    }

    /// The prayer alerts' switch.
    fn bell(&self) -> Rect {
        Rect::new(self.art.x + 14.0, 191.4 + self.more(), 74.5, 24.0)
    }

    /// All that a button's light or press changes in the picture, by the button's index: its own place,
    /// or everything under the top row for the ones that have none here.
    pub fn area(&self, i: usize) -> Rect {
        let is = |t: Target| t.index() == i;
        let own = (0..TABS).find(|t| is(Target::Tab(*t))).map(|t| self.tabs[t].inset(-2.0));
        let own = own.or(is(Target::Settings).then(|| self.gear.inset(-2.0))).or(is(Target::Keep).then(|| self.keep.inset(-2.0)));
        let own = own.or_else(|| [Target::Prev, Target::Toggle, Target::Next].into_iter().zip(self.ctl).find(|(t, _)| is(*t)).map(|(_, b)| b.inset(-26.0)));
        own.or_else(|| self.presets.iter().find(|(t, _)| is(*t)).map(|(_, b)| b.inset(-4.0))).unwrap_or(Rect::new(self.seg.x - 16.0, 47.0, OPEN.0, OPEN.1 - 47.0))
    }

    pub fn hit(&self, kit: &Kit, f: &Facts, x: f32, y: f32) -> Option<Target> {
        if let Some(i) = self.tabs.iter().position(|t| t.has(x, y)) {
            return Some(Target::Tab(i));
        }
        if self.gear.has(x, y) {
            return Some(Target::Settings);
        }
        if self.keep.has(x, y) {
            return Some(Target::Keep);
        }
        if f.tab == MATCHES {
            let v = f.matches.as_ref()?;
            if let Some((t, ..)) = game_parts(kit, self.content.x + 16.0, v).into_iter().find(|(_, b, _)| b.has(x, y)) {
                return Some(t);
            }
            if v.game.is_some() {
                return None;
            }
            let hit = table_parts(kit, self.content.x + 16.0, v).into_iter().find(|(_, b)| b.has(x, y)).map(|(t, _)| t);
            // one league has nothing to choose from
            return hit.filter(|t| *t != Target::Table(2) || v.table.as_ref().is_some_and(|t| t.many));
        }
        if f.tab == ALERTS {
            return inbox_hit(self.content.x + 16.0, f.inbox.as_ref()?, x, y);
        }
        if f.tab == 1 {
            return (f.prayer.is_some() && self.bell().has(x, y)).then_some(Target::Bell);
        }
        if f.tab == 2 {
            let r = self.content;
            return timer_hit(kit, &self.presets, r, &f.timer, x, y);
        }
        if f.tab == 4 {
            let r = self.content;
            if boost_pill(r).has(x, y) {
                return Some(Target::Boost);
            }
            let (bx, by, w) = bright_line(r);
            return (f.sys.bright.is_some() && Rect::new(bx - 10.0, by - 14.0, w + 20.0, 28.0).has(x, y)).then_some(Target::Bright);
        }
        if f.tab == RADIO {
            return radio_hit(self.content.x + 16.0, &f.radio, x, y);
        }
        if f.tab == APPS {
            return apps_hit(self.content.x + 16.0, &f.apps, x, y);
        }
        if f.tab == PRO {
            return pro_hit(self.content.x + 16.0, x, y);
        }
        if f.tab == TOOLS {
            return tools_hit(self.content.x + 16.0, &f.tools, x, y);
        }
        if f.tab >= 5 {
            return lists_hit(kit, self.content.x + 16.0, f.tab == 6, &f.lists, x, y);
        }
        if f.tab == 3 {
            return sound_hit(self.content, &f.sound, x, y);
        }
        if !f.has {
            return None;
        }
        if self.pip.is_some_and(|p| p.has(x, y)) {
            return Some(Target::PopOut);
        }
        if f.dur > 0.0 && self.bar.has(x, y) {
            return Some(Target::Seek);
        }
        [Target::Prev, Target::Toggle, Target::Next].into_iter().zip(self.ctl).find(|(_, r)| r.has(x, y)).map(|(t, _)| t)
    }
}

/// How far a closed tab's icon is from its edges.
fn tab_pad(f: &Facts) -> f32 {
    // ten tabs now (the radio among them): they stand closer so the clock keeps its room
    match tabs_shown(f) {
        13 | 12 | 11 | 10 => 2.0,
        9 => 4.0,
        8 => 6.0,
        _ => 9.0,
    }
}
fn tabs_shown(f: &Facts) -> usize {
    ROW.into_iter().filter(|i| !f.hidden[*i] && (f.matches.is_some() || *i != MATCHES) && (f.inbox.is_some() || *i != ALERTS)).count()
}

pub const PRESETS: [u32; 4] = [1, 5, 10, 25];
const PRESET: Font = Font { size: 14.0, weight: 600, spacing: 0.0, tabular: true, mono: false };
const CHIP: f32 = 101.988; // a third of the row, as the page rounds it

/// The Timer tab's buttons: the presets and Focus, then Reset, -, + and Start, then the new day's +.
fn timer_parts(kit: &Kit, r: Rect) -> Vec<(Target, Rect)> {
    let (x, y) = (r.x + 162.0, 72.0 + (r.h - OPEN.1).max(54.0 - OPEN.1 + 16.0) / 2.0);
    let focus = 44.0 + kit.measure("تركيز", PRESET);
    let w = (322.0 - focus - 24.0) / 4.0;
    let mut v: Vec<_> = (0..4).map(|i| (Target::Preset(i), Rect::new(x + i as f32 * (w + 6.0), y, w, 34.0))).collect();
    v.push((Target::Focus, Rect::new(x + 322.0 - focus, y, focus, 34.0)));
    for (t, at, w) in [(Target::Reset, 0.0, 44.0), (Target::Minus, 50.0, 40.0), (Target::Plus, 96.0, 40.0), (Target::Start, 142.0, 180.0)] {
        v.push((t, Rect::new(x + at, y + 44.0, w, 34.0)));
    }
    v.push((Target::Add, Rect::new(x + 296.0, y + 85.0, 26.0, 22.0)));
    v
}

/// The days' row, and each day in it.
fn days_row(r: Rect, v: &timer::View) -> (Rect, Vec<Rect>) {
    let row = Rect::new(r.x + 162.0, 182.0 + (r.h - OPEN.1).max(54.0 - OPEN.1 + 16.0) / 2.0, 322.0, 44.0);
    (row, (0..v.chips.len()).map(|i| Rect { x: row.x + (i as f32 - v.scroll as f32) * (CHIP + 8.0), w: CHIP, ..row }).collect())
}

/// Whether the mouse is over the days, which the wheel then moves.
pub fn over_days(x: f32, y: f32) -> bool {
    days_row(Rect::new((WIN_W - OPEN.0) / 2.0, 0.0, OPEN.0, OPEN.1), &timer::View::default()).0.has(x, y)
}

fn drop_button(chip: Rect) -> Rect {
    Rect::new(chip.x + chip.w - 34.0, chip.y + 4.0, 30.0, 30.0)
}

/// The form's boxes in the days' row: the name, the date, Add.
fn form_boxes(row: Rect) -> [Rect; 3] {
    [(7.0, 119.7), (132.7, 128.0), (266.7, 48.3)].map(|(x, w)| Rect::new(row.x + x, row.y + 7.0, w, 30.0))
}
/// Where the date's calendar opens: under its box.
pub fn form_month(r: Rect) -> (f32, f32) {
    let b = form_boxes(days_row(r, &timer::View::default()).0)[1];
    (b.x, b.y + b.h + 2.0)
}
const FORM: Font = font(13.0, 400);
/// The date's words: where each starts, how wide it is; the slashes are the odd ones.
fn date_words(kit: &Kit, v: &timer::Form, x: f32) -> Vec<(f32, f32, String)> {
    let [m, d, y] = v.parts();
    let mut x = x + 7.0;
    [m, "/".into(), d, "/".into(), y].into_iter().map(|t| {
        let w = kit.measure(&t, FORM);
        let at = x;
        x += w + 1.0;
        (at, w, t)
    }).collect()
}

fn timer_hit(kit: &Kit, parts: &[(Target, Rect)], r: Rect, v: &timer::View, x: f32, y: f32) -> Option<Target> {
    if let Some((t, _)) = parts.iter().find(|(t, b)| b.has(x, y) && !(v.form.open && *t == Target::Add)) {
        return Some(*t).filter(|t| *t != Target::Reset || v.total > 0.0);
    }
    let (row, chips) = days_row(r, v);
    if v.form.open {
        let [name, date, add] = form_boxes(row);
        if date.has(x, y) {
            let words = date_words(kit, &v.form, date.x);
            let part = 1 + (x >= words[2].0 - 2.0) as usize + (x >= words[4].0 - 2.0) as usize;
            return Some(if x >= date.x + 102.0 { Target::FormMonth } else { Target::FormDate(part) });
        }
        return [(Target::FormName, name), (Target::FormAdd, add)].into_iter().find(|(_, b)| b.has(x, y)).map(|(t, _)| t);
    }
    let (chip, _) = v.chips.iter().zip(chips).find(|(_, b)| row.has(x, y) && drop_button(*b).has(x, y))?;
    chip.own.map(Target::Drop)
}

/// The Matches tab's card. Its words are small: over a moving theme they get a darker ground.
fn match_card(kit: &Kit, s: &Surface, b: Rect, r: f32) -> Result<()> {
    if theme::moving() {
        s.fill(b, r, black(0.5))?;
    }
    panel(kit, s, b, r)
}
/// Its faint words, a little lighter there too.
fn quiet() -> Rgba {
    if theme::moving() { Rgba(DIM.0, DIM.1, DIM.2, 0.68) } else { DIM }
}

/// A list's scrollbar: 6 px, cut to whole device pixels at 125%.
const BAR: f32 = 5.6;
/// The cards of the Sound tab: the speakers', the microphone's under it, and the apps'.
fn sound_cards(r: Rect) -> [Rect; 3] {
    let (x, h) = (r.x + 16.0, (r.h - 70.0).max(30.0));
    let half = (h - 10.0) / 2.0;
    [Rect::new(x, 54.0, 229.0, half), Rect::new(x, 64.0 + half, 229.0, half), Rect::new(x + 239.0, 54.0, 229.0, h)]
}
fn pick_button(cards: &[Rect; 3], i: usize) -> Rect {
    Rect::new(cards[i].x + 12.0, cards[i].center().1 - [2.8, 1.8][i], 205.0, 33.6)
}
/// left, middle, width
fn volume_line(cards: &[Rect; 3]) -> (f32, f32, f32) {
    (cards[0].x + 41.0, cards[0].center().1 - 21.79, 124.0)
}
/// The apps' own box, and how much further down they go than it.
fn apps_box(card: Rect, n: usize) -> (Rect, f32) {
    let b = Rect::new(card.x + 14.0, card.y + 38.0, 201.0, (card.h - 50.0).max(0.0));
    (b, (n as f32 * 30.0 - 12.0 - b.h).max(0.0))
}
/// The classic card inside the open island of this shape, where it is drawn:
/// the rail stands beside it, so the card starts further left than classic.
pub fn content_rect(shape: Shape, tab: usize) -> Rect {
    let size = shape.size(tab);
    shape.content(Rect::new((WIN_W - size.0) / 2.0, 0.0, size.0, size.1), tab)
}
/// The Radio tab's left edge in this shape, for the volume line's own maths.
pub fn radio_left(shape: Shape) -> f32 {
    content_rect(shape, RADIO).x + 16.0
}
fn still_cards(shape: Shape) -> [Rect; 3] {
    sound_cards(content_rect(shape, 3))
}
/// How far the apps can be scrolled, when the mouse is over them.
pub fn apps_over(shape: Shape, v: &sound::View, x: f32, y: f32) -> f32 {
    let card = still_cards(shape)[2];
    if card.has(x, y) { apps_box(card, v.apps.len()).1 } else { 0.0 }
}
fn app_line(b: Rect, over: f32, scroll: f32, i: usize) -> (f32, f32, f32) {
    (b.x + 72.0, b.y + 9.0 + i as f32 * 30.0 - scroll, if over > 0.0 { 83.0 - BAR } else { 83.0 })
}
fn device_row(cards: &[Rect; 3], i: usize) -> Rect {
    Rect::new(cards[0].x + 6.0, cards[0].y + 6.0 + i as f32 * 33.6, 217.0, 33.6)
}
fn sound_hit(r: Rect, v: &sound::View, x: f32, y: f32) -> Option<Target> {
    let cards = sound_cards(r);
    let on = |(lx, ly, w): (f32, f32, f32)| Rect::new(lx - 10.0, ly - 14.0, w + 20.0, 28.0).has(x, y);
    let (b, over) = apps_box(cards[2], v.apps.len());
    if b.has(x, y) {
        return (0..v.apps.len()).find(|i| on(app_line(b, over, v.scroll, *i))).map(Target::App);
    }
    if let Some(m) = v.menu {
        return (0..v.devices[m].len()).find(|i| device_row(&cards, *i).has(x, y)).map(Target::Device);
    }
    if on(volume_line(&cards)) {
        return Some(Target::Volume);
    }
    (0..2).find(|i| pick_button(&cards, *i).has(x, y)).map(Target::Pick)
}

/// The Radio tab's places, from its left edge (3.6.57, Ahmed's reference): the station
/// card on top — artwork, name, waveform, transport — and his favourites under it.
const RADIO_TOP: f32 = 154.0;
/// The station card: artwork at the left, the «الإذاعات» tile at the right.
fn radio_card(x0: f32) -> Rect {
    Rect::new(x0, 46.0, 468.0, 100.0)
}
fn radio_art(x0: f32) -> Rect {
    Rect::new(x0 + 12.0, 54.0, 64.0, 64.0)
}
/// «الإذاعات»: opens the stations beside the island (3.6.56), a tile like the reference's.
fn radio_open(x0: f32) -> Rect {
    Rect::new(x0 + 468.0 - 12.0 - 54.0, 54.0, 54.0, 64.0)
}
/// The waveform under the station's name, between the artwork and the tile.
fn radio_wave(x0: f32) -> Rect {
    Rect::new(x0 + 88.0, 94.0, 302.0, 24.0)
}
/// «مغلق»: the island stays open (the same keep-open as the pin), bottom-left of the card.
fn radio_lock(x0: f32) -> Rect {
    Rect::new(x0 + 12.0, 122.0, 78.0, 22.0)
}
fn radio_prev(x0: f32) -> Rect {
    Rect::new(x0 + 100.0, 119.0, 30.0, 28.0)
}
fn radio_play(x0: f32) -> Rect {
    Rect::new(x0 + 136.0, 116.0, 36.0, 34.0)
}
fn radio_next(x0: f32) -> Rect {
    Rect::new(x0 + 178.0, 119.0, 30.0, 28.0)
}
/// left, middle, width of the volume line
fn radio_vol(x0: f32) -> (f32, f32, f32) {
    (x0 + 244.0, 133.0, 100.0)
}
/// A favourite chip under the player (3.6.58): three across, two rows, the first
/// favourite at the right as Arabic reads.
fn radio_fav(x0: f32, i: usize) -> Rect {
    let (w, gap) = (152.0, 6.0);
    Rect::new(x0 + 468.0 - w - (i % 3) as f32 * (w + gap), RADIO_TOP + 30.0 + (i / 3) as f32 * 34.0, w, 30.0)
}
/// The empty favourites panel: pressing it opens the stations window.
fn radio_fav_empty(x0: f32) -> Rect {
    Rect::new(x0, RADIO_TOP + 30.0, 468.0, 64.0)
}
/// Where along the radio's volume line the mouse is, 0..1.
pub fn radio_along(x0: f32, x: f32) -> f32 {
    let (left, _, w) = radio_vol(x0);
    ((x - left) / w).clamp(0.0, 1.0)
}
fn radio_hit(x0: f32, v: &radio_tab::View, x: f32, y: f32) -> Option<Target> {
    if !v.enabled {
        return None;
    }
    if radio_play(x0).has(x, y) {
        return Some(Target::RadioPlay);
    }
    if radio_prev(x0).has(x, y) {
        return Some(Target::RadioPrev);
    }
    if radio_next(x0).has(x, y) {
        return Some(Target::RadioNext);
    }
    if radio_lock(x0).has(x, y) {
        return Some(Target::RadioLock);
    }
    if radio_open(x0).has(x, y) {
        return Some(Target::RadioOpen);
    }
    let (vx, vy, vw) = radio_vol(x0);
    // the whole volume row is the slider's: a press there never drags the island
    if Rect::new(vx - 28.0, vy - 15.0, vw + 38.0, 30.0).has(x, y) {
        return Some(Target::RadioVol);
    }
    let favs = v.favourite_stations();
    if favs.is_empty() && radio_fav_empty(x0).has(x, y) {
        return Some(Target::RadioOpen);
    }
    (0..RADIO_FAVS)
        .find(|i| radio_fav(x0, *i).has(x, y) && v.at + i < favs.len())
        .map(Target::RadioFav)
}

/// The Apps tab's places, from its left edge: buttons on top, a 6 x 2 grid under them,
/// and the add-picker over the whole tab when it is open.
fn apps_add(x0: f32) -> Rect { Rect::new(x0, 54.0, 92.0, 28.0) }
fn apps_edit(x0: f32) -> Rect { Rect::new(x0 + 100.0, 54.0, 72.0, 28.0) }
fn app_tile(x0: f32, i: usize) -> Rect {
    Rect::new(x0 + (i % 6) as f32 * 79.0, 90.0 + (i / 6) as f32 * 78.0, 74.0, 74.0)
}
fn apps_search(x0: f32) -> Rect { Rect::new(x0 + 12.0, 66.0, 444.0, 30.0) }
fn apps_pick_row(x0: f32, i: usize) -> Rect {
    Rect::new(x0 + 8.0, 104.0 + i as f32 * 20.0, 452.0, 20.0)
}
fn apps_hit(x0: f32, v: &apps_tab::View, x: f32, y: f32) -> Option<Target> {
    if v.picker {
        if apps_search(x0).has(x, y) {
            return Some(Target::AppsSearch);
        }
        let n = v.filtered().len();
        return (0..apps_tab::PICK_ROWS)
            .find(|i| v.at + i < n && apps_pick_row(x0, *i).has(x, y))
            .map(|i| Target::AppsPick(v.at + i));
    }
    if apps_add(x0).has(x, y) {
        return Some(Target::AppsAdd);
    }
    if apps_edit(x0).has(x, y) {
        return Some(Target::AppsEdit);
    }
    (0..v.pinned.len().min(apps_tab::SHOWN)).find(|i| app_tile(x0, *i).has(x, y)).map(Target::AppTile)
}
/// The Pro tab's places, from its left edge: the account card, then its buttons.
fn pro_settings(x0: f32) -> Rect { Rect::new(x0 + 468.0 - 196.0, 196.0, 196.0, 38.0) }
fn pro_site(x0: f32) -> Rect { Rect::new(x0 + 468.0 - 196.0 - 12.0 - 150.0, 196.0, 150.0, 38.0) }
fn pro_refresh(x0: f32) -> Rect { Rect::new(x0, 196.0, 98.0, 38.0) }

/// (3.6.64) The Tools tab's places, from its left edge: category chips, then
/// the grid of tools or one tool's panel. Draw and hit share these rects.
fn tool_cat(x0: f32, i: usize) -> Rect {
    let w = (468.0 - 4.0 * 6.0) / 5.0;
    Rect::new(x0 + i as f32 * (w + 6.0), 54.0, w, 30.0)
}
fn tool_tile(x0: f32, i: usize) -> Rect {
    let w = (468.0 - 2.0 * 8.0) / 3.0;
    Rect::new(x0 + (i % 3) as f32 * (w + 8.0), 92.0 + (i / 3) as f32 * 60.0, w, 52.0)
}
fn tool_back(x0: f32) -> Rect { Rect::new(x0, 54.0, 74.0, 30.0) }
fn tool_buttons(x0: f32, v: &tools_tab::View) -> Vec<(u32, Rect)> {
    let n = v.buttons.len();
    if n == 0 {
        return vec![];
    }
    if n > 12 {
        // the emoji/symbol wall: small squares, twelve across
        let w = (468.0 - 11.0 * 4.0) / 12.0;
        return v.buttons.iter().enumerate().map(|(i, b)| (b.id, Rect::new(x0 + (i % 12) as f32 * (w + 4.0), 96.0 + (i / 12) as f32 * 36.0, w, 32.0))).collect();
    }
    let per = if n <= 3 { n } else if n <= 8 { 4 } else { 5 };
    let rows = n.div_ceil(per);
    let w = (468.0 - (per - 1) as f32 * 6.0) / per as f32;
    let top = 248.0 - rows as f32 * 38.0;
    v.buttons.iter().enumerate().map(|(i, b)| (b.id, Rect::new(x0 + (i % per) as f32 * (w + 6.0), top + (i / per) as f32 * 38.0, w, 32.0))).collect()
}
fn tool_input(x0: f32, v: &tools_tab::View) -> Option<Rect> {
    if v.hint.is_empty() {
        return None;
    }
    let rows = if v.buttons.len() > 12 { 0 } else if v.buttons.is_empty() { 0 } else if v.buttons.len() <= 4 { 1 } else if v.buttons.len() <= 8 { 2 } else { 3 };
    Some(Rect::new(x0, 248.0 - rows as f32 * 38.0 - 42.0, 468.0, 36.0))
}
fn tools_hit(x0: f32, v: &tools_tab::View, x: f32, y: f32) -> Option<Target> {
    if v.tool == 0 {
        if let Some(i) = (0..5).find(|i| tool_cat(x0, *i).has(x, y)) {
            return Some(Target::ToolCat(i));
        }
        return tools_tab::tools(v.cat).iter().enumerate().find(|(i, _)| tool_tile(x0, *i).has(x, y)).map(|(_, t)| Target::ToolPick(t.id));
    }
    if tool_back(x0).has(x, y) {
        return Some(Target::ToolBack);
    }
    if let Some(b) = tool_input(x0, v).filter(|b| b.has(x, y)) {
        let _ = b;
        return Some(Target::ToolInput);
    }
    tool_buttons(x0, v).into_iter().find(|(_, b)| b.has(x, y)).map(|(id, _)| Target::ToolBtn(id))
}

fn pro_hit(x0: f32, x: f32, y: f32) -> Option<Target> {
    if pro_settings(x0).has(x, y) {
        Some(Target::ProSettings)
    } else if pro_site(x0).has(x, y) {
        Some(Target::ProSite)
    } else if pro_refresh(x0).has(x, y) {
        Some(Target::ProRefresh)
    } else {
        None
    }
}

/// Claude's state: its word, the mark's colour and the word's.
fn ai_look(v: ai::View) -> (&'static str, Rgba, Rgba) {
    match v.state {
        ai::State::Working => ("بيشتغل", CLAY, WHITE),
        ai::State::Waiting => ("محتاجك", YELLOW, YELLOW),
        ai::State::Done => ("خلص", MINT, MINT),
    }
}
/// The mark takes a step with each second, as a clock's hand does: a smooth turn would draw all day.
fn spark(kit: &Kit, s: &Surface, x: f32, y: f32, v: ai::View, c: Rgba) -> Result<()> {
    let was = s.turn_about(x, y, if v.state == ai::State::Working { (v.secs % 24) as f32 * 0.2618 } else { 0.0 });
    let done = s.icon(kit, SPARK, Rect::new(x - 7.5, y - 7.5, 15.0, 15.0), Some(2.4), c);
    s.back(&was);
    done
}
/// An alert's icon, its colour and its words'.
fn note_look(f: &Facts) -> (&'static [&'static str], Rgba, Rgba) {
    match f.toast.note {
        Note::Soon => (MOON, GOLD, WHITE),
        Note::Prayer => (MOON, GOLD, GOLD),
        Note::Done => (BELL, ORANGE, ORANGE),
        Note::MicOff => (MIC, ALARM, WHITE),
        Note::MicOn => (MIC, GREEN, WHITE),
        Note::Bright => (SUN, YELLOW, WHITE),
        Note::MicUsed => (MIC, ORANGE, WHITE),
        Note::CamUsed => (CAMERA, GREEN, WHITE),
        Note::Hot | Note::Color | Note::Shot | Note::App => (&[] as &[&str], WHITE, WHITE),
        Note::Charging => (BOLT, GREEN, WHITE),
        Note::Battery => (BOLT, WHITE, WHITE),
        Note::Low => (BOLT, ALARM, WHITE),
        Note::Keys => (KEYS, WHITE, WHITE),
        Note::Caps => (LOCK, YELLOW, WHITE),
        Note::CapsOff => (LOCK, WHITE, WHITE),
        Note::NetOn => (NET, GREEN, WHITE),
        Note::NetOff => (NET_OFF, ALARM, Rgba(255.0, 138.0, 128.0, 1.0)),
        Note::Link => (LINK, SKY, WHITE),
        Note::Meet | Note::MeetNow => (CALENDAR, SKY, WHITE),
        Note::Math => (CALC, AMBER, WHITE),
        Note::Words => (WORDS, SOFT, WHITE),
        Note::Phone => (kind_icon(f.toast.kind), MINT, WHITE),
        Note::Update => (ARRIVE, MINT, WHITE),
        Note::Video => (TICK, MINT, WHITE),
        Note::Volume => (if f.muted || f.vol <= 0.0 { SPEAKER_MUTE } else if f.vol < 0.4 { SPEAKER_LOW } else { SPEAKER }, WHITE, WHITE),
    }
}
/// The stop button of the closed island while the screen is recorded.
pub fn stop_button(r: Rect, side: bool) -> Rect {
    if side { Rect::new(r.x + r.w / 2.0 - 10.0, r.y + r.h - 32.0, 20.0, 20.0) } else { Rect::new(r.x + r.w - 27.0, r.y + r.h / 2.0 - 10.0, 20.0, 20.0) }
}
/// "Video saved": its two buttons, Open and Copy.
pub fn video_buttons(kit: &Kit, r: Rect) -> [Rect; 2] {
    let [open, copy] = ["افتح", "انسخ"].map(|t| kit.measure(t, PILL) + 24.0);
    let x = r.x + r.w - 7.0 - copy;
    [Rect::new(x - 6.0 - open, r.y + r.h / 2.0 - 11.0, open, 22.0), Rect::new(x, r.y + r.h / 2.0 - 11.0, copy, 22.0)]
}
/// What came from the phone: the last button is the main one (Open, or a text's Copy).
pub fn came_buttons(kit: &Kit, r: Rect, t: &Toast) -> Vec<(&'static str, Rect)> {
    let said: &[&str] = if t.note == Note::Update { &["حدّث", "لاحقًا"] } else if t.kind == Kind::Text && t.size.0 == 0.0 { &["انسخ"] } else { &["افتح", "انسخ"] };
    let mut x = r.x + r.w - 14.0;
    let mut l: Vec<_> = said.iter().map(|b| {
        let w = kit.measure(b, PILL) + 26.0;
        x -= w + 8.0;
        (*b, Rect::new(x + 8.0, r.y + r.h / 2.0 - 15.0, w, 30.0))
    }).collect();
    l.reverse();
    l
}
fn kind_icon(k: Kind) -> &'static [&'static str] {
    match k {
        Kind::Text => WORDS,
        Kind::Photo => PHOTO,
        Kind::Video => CAMERA,
        Kind::File => PAGE,
    }
}
/// The button in the Clipboard tab.
fn phone_pill(kit: &Kit, x: f32, missed: bool) -> Rect {
    let w = kit.measure(BOTH_WAYS, PHONE_FONT) + 39.0;
    Rect::new(x + 428.0 - w, if missed { 98.5 } else { 52.5 }, w, 25.0)
}
const BOTH_WAYS: &str = "إرسال واستقبال";
/// "Choose files" beside the phone's code.
pub fn choose_button(kit: &Kit, r: Rect) -> Rect {
    Rect::new(r.x + 152.0, r.y + 99.0, kit.measure(CHOOSE, PILL) + 28.0, 30.0)
}
const CHOOSE: &str = "اختر الملفات";
const PHONE_FONT: Font = font(12.0, 600);
fn stop_look(s: &Surface, b: Rect) -> Result<()> {
    s.fill(b, b.w / 2.0, ALARM)?;
    s.fill(s.snap_rect(Rect::new(b.x + 6.5, b.y + 6.5, 7.0, 7.0)), 1.5, WHITE)
}
/// The cover's colour, dark enough for white to be read on it. Grey pixels say little about it.
fn hue(art: &Pixels) -> Option<Rgba> {
    let (mut sum, mut all) = ([0.0f32; 3], 0.0);
    for p in art.px.chunks_exact(4).filter(|p| p[3] > 200) {
        let weight = 1.0 + ((p[..3].iter().max()? - p[..3].iter().min()?) as f32).powi(2);
        for i in 0..3 {
            sum[i] += p[i] as f32 * weight;
        }
        all += weight;
    }
    let [b, g, r] = sum.map(|v| v / f32::max(all, 1.0));
    let k = 78.0 / r.max(g).max(b).max(1.0);
    (all > 0.0).then_some(Rgba(r * k, g * k, b * k, 1.0))
}

/// The closed notch's room for its words, beside the mark and the dots.
/// What the song's light passes behind on the closed notch `r`, from its corner: the cover, or the cat.
fn behind(s: &Surface, r: Rect, f: &Facts) -> [f32; 4] {
    if f.face == Face::Cat { [10.0, r.h / 2.0 - 12.0, 24.0, 24.0] } else { [s.snap(10.0), r.h / 2.0 - 10.0, 20.0, 20.0] }
}
fn between(r: Rect, f: &Facts) -> Rect {
    let (left, right) = (if f.mic_off { 24.0 } else { 0.0 }, if f.sys.used.iter().any(|u| !u.is_empty()) { 22.0 } else { 0.0 });
    Rect { x: r.x + left, w: r.w - left - right, ..r }
}
/// The same while a song plays: it leaves the new notifications' dot its room as that comes and goes.
fn song_room(r: Rect, f: &Facts) -> Rect {
    let r = between(r, f);
    Rect { w: r.w - closed::DOT_ROOM * f.dot, ..r }
}
/// The sound line's room, beside the cover.
fn line_room(r: Rect) -> Rect {
    Rect { x: r.x + 26.0, w: r.w - 26.0, ..r }
}
fn score(m: &matches::Match) -> String {
    format!("{} - {}", m.sides[0].score, m.sides[1].score)
}
/// How high the System tab's two rows are.
fn system_row(r: Rect) -> f32 {
    ((r.h - 108.0) / 2.0).max(0.0)
}
/// The button at the top of the Memory card.
fn boost_pill(r: Rect) -> Rect {
    let h = system_row(r);
    Rect::new(r.x + 16.0 + 468.0 - 68.0, 62.0 + h + h.max(71.0) / 2.0 - 30.0, 56.0, 22.0)
}
fn bright_line(r: Rect) -> (f32, f32, f32) {
    (r.x + 47.0, 81.0 + 2.0 * system_row(r), 113.0)
}
/// The System tab's bars, each as full as its number: CPU, graphics card, memory, battery.
fn full_bars(s: &Surface, r: Rect, v: &system::View) -> [Rect; 4] {
    let (x, h) = (r.x + 28.0, system_row(r));
    let (y, w) = (62.0 + h + h.max(71.0) / 2.0 + 22.5, if v.gpu.is_some() { 126.663 } else { 206.0 });
    let all = [(x, y, w), (x + w + 32.0, y, if v.gpu.is_some() { w } else { 0.0 }), (x + 444.0 - w, y, w), (x + 314.663, 54.0 + h.max(77.0) / 2.0 + 22.5, 129.337)];
    std::array::from_fn(|i| {
        let (x, y, w) = all[i];
        s.snap_rect(Rect::new(x, y, w * v.bars[i].clamp(0.0, 1.0), 5.0))
    })
}
/// A list of the Notes or Clipboard tab: its box, how much longer it is, and where a row starts.
struct Rows {
    b: Rect,
    n: usize,
    /// a little more room under the pinned clips
    gap: usize,
    over: f32,
    down: f32,
}
impl Rows {
    fn new(x: f32, clips: bool, v: &lists::View) -> Rows {
        let n = if clips { v.clips.len() } else { v.notes.len() };
        let pins = if clips { v.clips.iter().filter(|c| c.pinned).count() } else { 0 };
        let gap = if pins < n { pins } else { 0 };
        let missed = clips && !v.missed.is_empty();
        let mut r = Rows { b: Rect::new(x, if missed { 128.0 } else if clips { 82.0 } else { 102.0 }, 468.0, if missed { 84.0 } else { 130.0 }), n, gap, over: 0.0, down: 0.0 };
        r.over = (r.top(n) - 8.0 - r.b.h).max(0.0);
        r.down = r.top(v.scroll[clips as usize]).min(r.over);
        r
    }
    fn top(&self, i: usize) -> f32 {
        i as f32 * 46.0 + if self.gap > 0 && i >= self.gap { 3.0 } else { 0.0 }
    }
    fn row(&self, i: usize) -> Rect {
        Rect::new(self.b.x, self.b.y + self.top(i) - self.down, self.b.w - if self.bar() { BAR } else { 0.0 }, 38.0)
    }
    /// The short list under what was missed scrolls without a bar, as in the page.
    fn bar(&self) -> bool {
        self.over > 0.0 && self.b.h > 100.0
    }
}
/// The Alerts tab: a row's box, by its place in sight.
fn inbox_row(x: f32, i: usize, bar: bool) -> Rect {
    Rect::new(x, 82.0 + i as f32 * 48.0, 468.0 - if bar { BAR + 5.0 } else { 0.0 }, 42.0)
}
fn inbox_clear(x: f32) -> Rect {
    Rect::new(x + 400.0, 50.0, 68.0, 28.0)
}
fn inbox_hit(x0: f32, v: &inbox::View, x: f32, y: f32) -> Option<Target> {
    if v.items.is_empty() {
        return None;
    }
    if inbox_clear(x0).has(x, y) {
        return Some(Target::Clear);
    }
    (v.at..v.items.len().min(v.at + inbox::ROWS)).find(|i| inbox_row(x0, i - v.at, v.last() > 0).has(x, y)).map(Target::Row)
}
/// How far a list goes, when the mouse is over it: its last first row.
pub fn rows_over(clips: bool, v: &lists::View, x: f32, y: f32) -> usize {
    let r = Rows::new((WIN_W - OPEN.0) / 2.0 + 16.0, clips, v);
    if r.b.has(x, y) { r.n.saturating_sub((r.b.h / 40.0) as usize) } else { 0 }
}
/// The whole clip's text, and how much longer it is than its box.
pub const WHOLE_TEXT: Font = font(12.0, 400);
const WHOLE_LINE: f32 = 17.4;
fn whole_box(x: f32) -> Rect {
    Rect::new(x + 10.0, 98.0, 450.0, 138.0)
}
pub fn whole_over(kit: &Kit, text: &str) -> f32 {
    (kit.lines(text, WHOLE_TEXT, 444.0 - BAR) as f32 * WHOLE_LINE + 4.0 - 138.0).max(0.0)
}
fn row_end(row: Rect, clips: bool) -> Rect {
    if clips { Rect::new(row.x + row.w - 28.0, row.y + 8.0, 22.0, 22.0) } else { Rect::new(row.x + row.w - 36.0, row.y + 4.0, 30.0, 30.0) }
}
fn missed_cross(x: f32, open: bool) -> Rect {
    if open { Rect::new(x + 426.0, 64.0, 30.0, 30.0) } else { Rect::new(x + 432.0, 58.0, 30.0, 30.0) }
}
fn lists_hit(kit: &Kit, x0: f32, clips: bool, v: &lists::View, x: f32, y: f32) -> Option<Target> {
    if clips && v.full.is_some() {
        return [(Target::Back, 10.0), (Target::FullPin, 396.0), (Target::FullCopy, 430.0)].into_iter().find(|(_, at)| Rect::new(x0 + at, 62.0, 30.0, 30.0).has(x, y)).map(|(t, _)| t);
    }
    let missed = clips && !v.missed.is_empty();
    if missed && Rect::new(x0, 54.0, 468.0, if v.missed_open { 190.0 } else { 38.0 }).has(x, y) {
        return Some(if missed_cross(x0, v.missed_open).has(x, y) { Target::MissedClear } else { Target::Missed });
    }
    if clips && Rect::new(x0 + 434.0, if missed { 96.0 } else { 50.0 }, 30.0, 30.0).has(x, y) {
        return Some(Target::Clear);
    }
    if clips && phone_pill(kit, x0, missed).has(x, y) {
        return Some(Target::Phone);
    }
    if !clips && Rect::new(x0, 54.0, 468.0, 40.0).has(x, y) {
        return Some(Target::Write);
    }
    let rows = Rows::new(x0, clips, v);
    let i = (0..rows.n).find(|i| rows.b.has(x, y) && rows.row(*i).has(x, y))?;
    let end = row_end(rows.row(i), clips);
    if end.has(x, y) {
        return Some(Target::RowEnd(i));
    }
    let whole = clips && v.clips[i].long && Rect { x: end.x - 23.0, ..end }.has(x, y);
    Some(if whole { Target::RowWhole(i) } else { Target::Row(i) })
}
/// The words being written: where they start (they move left when they are too long) and the caret.
fn written(kit: &Kit, l: &Line, f: &lists::Field) -> (f32, f32) {
    let w = kit.measure(&f.text, l.font);
    // shortcut: in a line that mixes Arabic and Latin the caret is placed as if it were all the first one
    let part = kit.measure(&f.text[..f.at], l.font);
    let at = if rtl(&f.text) { w - part } else { part };
    ((l.room - 1.0 - at).min(0.0), at)
}
const WRITTEN: Font = font(14.0, 400);
/// what is selected in it
const PICKED: Rgba = Rgba(0.0, 120.0, 215.0, 0.75);
/// A line to write in: where its words start in the island, their room, and what an empty one says.
pub struct Line {
    x: f32,
    room: f32,
    font: Font,
    hint: &'static str,
    faint: Rgba,
}
pub const WRITE: Line = Line { x: 32.0, room: 345.0, font: WRITTEN, hint: "اكتب ملاحظة", faint: DIM };
pub const DAY: Line = Line { x: 179.0, room: 99.7, font: FORM, hint: "الاسم، زي امتحان", faint: Rgba(117.0, 117.0, 117.0, 1.0) };
/// The letter of the written line at `x`.
pub fn letter_at(kit: &Kit, l: &Line, f: &lists::Field, x: f32) -> usize {
    let x = x - (WIN_W - OPEN.0) / 2.0 - l.x - written(kit, l, f).0;
    let (w, back) = (kit.measure(&f.text, l.font), rtl(&f.text));
    let off = |i: usize| {
        let p = kit.measure(&f.text[..i], l.font);
        ((if back { w - p } else { p }) - x).abs()
    };
    f.text.char_indices().map(|(i, _)| i).chain([f.text.len()]).min_by(|a, b| off(*a).total_cmp(&off(*b))).unwrap_or(0)
}
/// Where on a slider of the Sound or System tab `x` is, 0..1.
pub fn along_slider(shape: Shape, t: Target, v: &sound::View, x: f32) -> f32 {
    let cards = still_cards(shape);
    let (b, over) = apps_box(cards[2], v.apps.len());
    let (left, _, w) = match t {
        Target::App(i) => app_line(b, over, v.scroll, i),
        Target::Bright => bright_line(content_rect(shape, 4)),
        _ => volume_line(&cards),
    };
    ((x - left) / w).clamp(0.0, 1.0)
}

/// A frosted card inside the island.
fn panel(kit: &Kit, s: &Surface, b: Rect, r: f32) -> Result<()> {
    // (3.6.62) a card in the theme's own coordinated colours, strong enough
    // to carry its words over a photo — not a 10%-white wash
    let pal = theme::palette();
    s.shadow(kit, b, r, false, Shadow { y: 6.0, blur: 18.0, spread: 0.0, color: Rgba(6.0, 8.0, 24.0, 0.22) })?;
    theme::raw(|| s.linear(b, r, b, 180.0, &[(0.0, pal.chip), (1.0, pal.panel_strong)]))?;
    s.push_clip(kit, b, r)?;
    theme::raw(|| s.ring(kit, b.inset(-4.0), r + 4.0, Rect { y: b.y + 1.0, ..b }, r, pal.border.alpha(0.55)))?;
    s.pop();
    theme::raw(|| s.ring(kit, b, r, b.inset(1.0), r - 1.0, pal.border))
}

/// A list's scrollbar, if it is longer than its box.
fn scrollbar(s: &Surface, b: Rect, over: f32, down: f32) -> Result<()> {
    if over <= 0.0 {
        return Ok(());
    }
    let h = b.h * b.h / (b.h + over);
    s.fill(s.snap_rect(Rect::new(b.x + b.w - BAR, b.y + (b.h - h) * down / over, BAR, h)), 3.0, white(0.18))
}
/// 12345 -> "12,345"
pub fn thousands(n: usize) -> String {
    let d = n.to_string();
    d.char_indices().flat_map(|(i, c)| (i > 0 && (d.len() - i) % 3 == 0).then_some(',').into_iter().chain([c])).collect()
}

/// A slider's line, from `x` along `w` with its middle at `y`; it grows a knob under the mouse.
fn slider(kit: &Kit, s: &Surface, (x, y, w): (f32, f32, f32), v: f32, h: f32) -> Result<()> {
    let th = 5.0 + 3.0 * h;
    s.fill(s.snap_rect(Rect::new(x, y - th / 2.0, w, th)), 3.0, white(0.18))?;
    let fw = w * v.clamp(0.0, 1.0);
    if fw > 0.0 {
        s.fill(s.snap_rect(Rect::new(x, y - th / 2.0, fw, th)), 3.0, MINT)?;
    }
    if h > 0.0 {
        let knob = Rect::new(x + fw - 6.0 * h, y - 6.0 * h, 12.0 * h, 12.0 * h);
        s.shadow(kit, knob, 6.0 * h, false, Shadow { y: h, blur: 4.0 * h, spread: 0.0, color: black(0.4) })?;
        s.fill(knob, 6.0 * h, MINT)?;
    }
    Ok(())
}

fn phase_color(p: Option<Phase>) -> Rgba {
    match p {
        Some(Phase::Focus) => RED,
        Some(Phase::Break) => GREEN,
        None => ORANGE,
    }
}

/// m:ss, or h:mm:ss (renderer.js fmt)
pub fn fmt(sec: f32) -> String {
    let s = sec.max(0.0) as u32;
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}

/// cubic-bezier(x1, y1, x2, y2) at t
pub fn bezier(p: [f32; 4], t: f32) -> f32 {
    if t <= 0.0 || t >= 1.0 {
        return t.clamp(0.0, 1.0);
    }
    let f = |a: f32, b: f32, u: f32| 3.0 * a * u * (1.0 - u) * (1.0 - u) + 3.0 * b * u * u * (1.0 - u) + u * u * u;
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..22 {
        let m = (lo + hi) / 2.0;
        if f(p[0], p[2], m) < t { lo = m } else { hi = m }
    }
    f(p[1], p[3], (lo + hi) / 2.0)
}

/// How tall each of the wave's five bars is at `t` seconds (@keyframes eq); None: paused.
fn wave(t: Option<f32>) -> [f32; 5] {
    let Some(t) = t else { return [0.22; 5] };
    [(0.9, 0.0), (0.7, 0.3), (1.1, 0.6), (0.8, 0.15), (0.95, 0.45)].map(|(dur, ahead)| {
        let p = ((t + ahead) / dur).fract();
        let e = bezier([0.42, 0.0, 0.58, 1.0], if p < 0.5 { p * 2.0 } else { 2.0 - p * 2.0 });
        // the way back eases from the top again: the same curve, mirrored
        let e = if p < 0.5 { e } else { 1.0 - bezier([0.42, 0.0, 0.58, 1.0], p * 2.0 - 1.0) };
        0.28 + 0.72 * e
    })
}

/// Where the wave is on the screen's side: four bars there, under the cover.
fn side_eq(r: Rect) -> (f32, f32) {
    (r.x + (r.w - 16.0) / 2.0, r.y + r.h / 2.0 + 7.5)
}

/// The wave's bars at full height, and how much of it each has at `t`.
fn bars(s: &Surface, x: f32, y: f32, (w, gap, h): (f32, f32, f32), t: Option<f32>) -> [(Rect, f32); 5] {
    let tall = wave(t);
    // each bar as wide as the others, wherever it starts
    std::array::from_fn(|i| (Rect { x: s.snap(x + i as f32 * (w + gap)), w: s.snap(w), ..s.snap_rect(Rect::new(x, y, w, h)) }, tall[i]))
}

fn about(x: f32, y: f32, sx: f32, sy: f32) -> Matrix3x2 {
    Matrix3x2 { M11: sx, M12: 0.0, M21: 0.0, M22: sy, M31: x - x * sx, M32: y - y * sy }
}

impl Scene {
    pub fn new() -> Scene {
        Scene { fx: None, fx_bmp: None, motion_t: 0.0, plate: None, crests: Default::default(), apps: Default::default(), glass: None, glass_bmp: None, photo: None, photo_bmp: None, art: Art::default(), card: None, art_bmp: [None, None], pic: None, aside: None }
    }
    /// What belongs to a surface that is gone is made again.
    pub fn renew(&mut self) {
        (self.glass_bmp, self.art_bmp, self.aside, self.photo_bmp) = (None, [None, None], None, None);
    }
    pub fn set_glass(&mut self, g: Option<Vec<u8>>) {
        self.glass = g.map(|px| Pixels { w: blur::GLASS_W, h: blur::GLASS_H, px });
        self.glass_bmp = None;
    }
    pub fn has_crest(&self, id: &str) -> bool {
        self.crests.contains_key(id)
    }
    /// A club's picture; one that can't be read is left out.
    pub fn set_crest(&mut self, kit: &Kit, id: &str, bytes: &[u8], k: f32) {
        let at = |side: f32| kit.decode_square(bytes, (side * k).round() as u32).unwrap_or_default();
        self.crests.insert(id.into(), [at(CREST), at(CREST_BIG)]);
    }
    /// A team's short name in the look the user chose, where its crest may not be shown.
    pub fn set_name(&mut self, id: &str, b: &matches::Badge, k: f32) {
        let at = |side: f32| {
            let (n, px) = names::draw(names::chosen(), &b.short, b.colors.map(|c| [c.0, c.1, c.2]), side * k);
            Pixels { w: n, h: n, px }
        };
        self.crests.insert(id.into(), [at(CREST), at(CREST_BIG)]);
    }
    /// The names are drawn again, in another look.
    pub fn forget_names(&mut self) {
        self.crests.clear();
    }
    fn crest(&self, s: &Surface, id: &str, x: f32, y: f32, big: bool) -> Result<()> {
        let side = if big { CREST_BIG } else { CREST };
        // a name's drawing reaches past its place
        let past = if cfg!(feature = "store") { side * (names::WIDE - 1.0) / 2.0 } else { 0.0 };
        let (x, y, side) = (x - past, y - past, side + 2.0 * past);
        match self.crests.get(id).map(|c| &c[big as usize]).filter(|p| !p.px.is_empty()) {
            Some(p) => {
                s.image(&s.bitmap(p)?, s.snap_rect(Rect::new(x, y, side, side)), 1.0);
                Ok(())
            }
            None => Ok(()),
        }
    }
    pub fn has_app(&self, app: &str) -> bool {
        self.apps.contains_key(app)
    }
    pub fn set_app(&mut self, app: &str, p: Pixels) {
        self.apps.insert(app.into(), p);
    }
    /// Only the icons of the apps still in the list are kept.
    pub fn keep_apps(&mut self, v: &inbox::View) {
        self.apps.retain(|a, _| v.items.iter().any(|i| i.app == *a));
    }
    pub fn set_pic(&mut self, p: Option<Pixels>) {
        self.pic = p;
    }
    pub fn set_card(&mut self, c: Option<Card>) {
        self.card = c;
    }
    pub fn take_card(&mut self) -> Option<Card> {
        self.card.take()
    }
    /// The card's words as plain text, and where they are from.
    pub fn card_text(&self) -> String {
        self.card.as_ref().map_or(String::new(), |c| if c.item.from.is_empty() { c.plain.clone() } else { format!("{}\n{}", c.plain, c.item.from) })
    }
    pub fn set_art(&mut self, a: Art) {
        self.art = a;
        self.art_bmp = [None, None];
    }
    /// Once nothing moves: what only a moving layer needs is given back.
    pub fn settle(&mut self, closed: bool) {
        self.aside = None;
        if closed {
            self.glass_bmp = None;
            (self.fx, self.fx_bmp) = (None, None);
        }
        self.art_bmp[1] = None;
    }

    pub fn draw(&mut self, kit: &Kit, s: &Surface, fr: &Frame, f: &Facts, t: &Touch) -> Result<()> {
        self.draw_in(kit, s, fr, f, t, None)
    }

    /// What a running timer changes in a still picture, or Claude's time.
    pub fn timer_box(&self, fr: &Frame, f: &Facts) -> Rect {
        let r = fr.rect();
        if fr.compact == Layer::IN && f.ai_shown().is_some() {
            return Rect::new(r.x + 8.0, 4.0, r.w - 16.0, 22.0);
        }
        let r = if fr.open == Layer::IN { r } else { between(r, f) };
        if fr.pose.side() && fr.open != Layer::IN {
            return fr.rect();
        }
        if fr.open == Layer::IN { Rect::new(r.x + 16.0, 85.0, 129.0, 129.0) } else { Rect::new(r.x + r.w - 70.0, 4.0, 60.0, 22.0) }
    }

    /// Where the effect's picture starts: it hangs in the middle of the island, or from the screen's edge.
    pub fn fx_at(s: &Surface, fr: &Frame) -> (f32, f32) {
        let r = fr.rect();
        let x = match fr.pose {
            Pose::Left => r.x,
            Pose::Right => r.x + r.w - OPEN.0,
            _ => r.x + (r.w - OPEN.0) / 2.0,
        };
        (s.snap(x), r.y)
    }
    /// The effect at this moment, made when there is none; false when nothing changed.
    pub fn stage(&mut self, kind: fx::Kind, k: f32, pose: Pose, n: fx::Now) -> bool {
        if !self.fx.as_ref().is_some_and(|f| f.is(kind, k)) {
            self.fx = Some(Self::first(kind, k, pose, n));
            self.fx_bmp = None;
        }
        let new = self.fx.as_mut().unwrap().draw(n);
        if new {
            self.fx_bmp = None;
        }
        new
    }

    /// The effect with its first picture.
    pub fn first(kind: fx::Kind, k: f32, pose: Pose, n: fx::Now) -> Fx {
        let b = pose.body(Rect::new(0.0, 0.0, OPEN.0, OPEN.1));
        let mut fx = Fx::new(kind, k, [b.x, b.y, b.w, b.h]);
        fx.draw(n);
        fx
    }
    /// Where a moving theme's effect is in the window's picture; None when it doesn't fit in it.
    pub fn over_box(&self, s: &Surface, fr: &Frame) -> Option<RECT> {
        let (w, h) = self.fx.as_ref().map(|f| (f.w as i32, f.h as i32))?;
        let ((ax, ay), at) = (Self::fx_at(s, fr), s.at.get());
        let (x, y) = (at.0 + (ax * s.k).round() as i32, at.1 + (ay * s.k).round() as i32);
        let r = RECT { left: x, top: y, right: (x + w).min(s.w), bottom: (y + h).min(s.h) };
        (x >= 0 && y >= 0 && r.right > x + 4 && r.bottom > y).then_some(r)
    }
    /// The picture, or a box of it, with one grey (0 .. 255) in the effect's place: from white and from
    /// black comes what lies over the effect (Over), and then only the effect is drawn.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_on(&mut self, grey: f32, kit: &Kit, s: &Surface, fr: &Frame, f: &Facts, t: &Touch, only: Option<Rect>) -> Result<()> {
        self.plate = Some(Rgba(grey, grey, grey, 1.0));
        let done = self.draw_in(kit, s, fr, f, t, only);
        self.plate = None;
        done
    }
    /// All of the picture taken apart, at once.
    pub fn lift(&mut self, kit: &Kit, s: &Surface, fr: &Frame, f: &Facts, t: &Touch) -> Result<Option<Over>> {
        let Some(at) = self.over_box(s, fr) else { return Ok(None) };
        self.draw_on(255.0, kit, s, fr, f, t, None)?;
        let white = Over::cut(s, at);
        self.draw_on(0.0, kit, s, fr, f, t, None)?;
        Ok(Some(Over::new(at, &white, Over::cut(s, at))))
    }
    /// What the seconds change in the still open island: the song's line, or the timer.
    pub fn ticking(&self, kit: &Kit, fr: &Frame, f: &Facts) -> Option<Rect> {
        match f.tab {
            0 if f.dur > 0.0 => {
                let p = Places::new(kit, fr.rect(), f, &fr.tabs);
                let at = p.title.0 - 2.0;
                Some(Rect::new(at, p.progress - 1.0, p.bar.x + p.bar.w + 46.0 - at, 20.0))
            }
            2 => Some(self.timer_box(fr, f)),
            _ => None,
        }
    }

    /// The picture, or only what is in the box only of it.
    pub fn draw_in(&mut self, kit: &Kit, s: &Surface, fr: &Frame, f: &Facts, t: &Touch, only: Option<Rect>) -> Result<()> {
        let look = theme::now();
        let fr = &Frame { r: if f.shape == Shape::Capsule && fr.open.opacity > 0.0 { fr.r } else { look.as_ref().and_then(|t| t.radius).map_or(fr.r, |r| r.min(fr.r)) }, ..fr.clone() };
        // the island stands on a whole device pixel, and everything in it is placed from there
        let r = Rect { x: s.snap(fr.rect().x), ..fr.rect() };
        let sr = s.snap_rect(fr.rect());
        // how closed it is, for the looks that change its paint
        let closed = (fr.info.opacity + fr.compact.opacity).min(1.0) * if fr.pose.side() || fr.is_line { 0.0 } else { 1.0 };
        let shape = fr.pose.body(sr);
        match only {
            Some(b) => s.begin_in(b),
            None => s.begin(),
        }
        // (a box taken apart is inside the island: nothing around it)
        if only.is_none() || self.plate.is_none() {
            if f.shape == Shape::Stack && fr.open.opacity > 0.0 {
                for (inset, drop, a) in [(26.0, 16.0, 0.35), (13.0, 8.0, 0.5)] {
                    let layer = Rect::new(shape.x + inset, shape.y + drop, shape.w - inset * 2.0, shape.h);
                    s.fill(layer, fr.r, black(a * fr.open.opacity))?;
                    s.ring(kit, layer, fr.r, layer.inset(0.5), fr.r - 0.5, white(0.10 * fr.open.opacity))?;
                }
            }
            self.shadows(kit, s, sr, shape, fr)?;
        }
        if let Some(t) = fr.party.filter(|_| fr.peek.opacity <= 0.0 && !(f.toast.clear() && fr.toast.opacity > 0.0)) {
            self.rings(kit, s, shape, fr.r, f, fr.toast, t)?;
        }
        if fr.pose == Pose::Low && !fr.is_line && look.is_some_and(|t| t.ears) {
            for x in [sr.x + sr.w * 0.16, sr.x + sr.w * 0.84 - 16.0] {
                theme::raw(|| s.icon(kit, &["M0 24 12 0 24 24Z"], Rect::new(x, sr.y - 9.0, 16.0, 11.0), None, theme::tone().unwrap_or(Rgba(43.0, 43.0, 51.0, 1.0))))?;
            }
        }
        if fr.is_line {
            s.fill(shape, fr.r, match &f.sys.used {
                [_, cam] if !cam.is_empty() => GREEN,
                [mic, _] if !mic.is_empty() => ORANGE,
                _ if f.mic_off => ALARM,
                _ => MINT.alpha(0.95),
            })?;
        } else {
            let smoke = if f.face == Face::Smoke { closed } else { 0.0 };
            // a song's own colour, while it has the closed notch
            let hue = (f.face == Face::Colour && !f.taken() && !f.timer.notch && !fr.pose.side()).then(|| hue(&self.art.small)).flatten().map(|c| (c, fr.compact.opacity.min(1.0)));
            self.surface(kit, s, sr, shape, fr, (smoke, hue))?;
        }
        if f.toast.clear() && fr.toast.opacity > 0.0 && theme::now().is_none() && !fr.pose.side() {
            Self::note_glass(kit, s, sr, shape, fr.r, &f.toast, fr.toast.opacity.min(1.0))?;
        }
        s.push_clip(kit, shape, fr.r)?;
        for (layer, which) in [(fr.info, 0), (fr.compact, 1), (fr.toast, 2), (fr.card, 3), (fr.open, 4), (fr.peek, 5)] {
            if layer.opacity <= 0.0 {
                continue;
            }
            let black = which < 3 && theme::black_closed() && !(which == 2 && f.toast.clear());
            if layer == Layer::IN {
                theme::on_black(black, || self.layer(kit, s, which, r, fr, f, t))?;
                continue;
            }
            // on its way: drawn aside, blurred, then faded and scaled about the island's middle
            let (w, h) = (((r.x + r.w).min(WIN_W) * s.k).ceil() as i32, ((r.y + r.h) * s.k).ceil() as i32);
            if w <= 0 || h <= 0 {
                continue;
            }
            let aside = match self.aside.take() {
                Some(a) => a,
                None => Surface::new(kit, s.w, s.h, s.k)?,
            };
            aside.begin();
            theme::on_black(black, || self.layer(kit, &aside, which, r, fr, f, t))?;
            aside.end()?;
            let (w, h) = (w.min(s.w) as usize, h.min(s.h) as usize);
            let row = s.w as usize * 4;
            let rows = aside.pixels().chunks_exact(row).take(h).flat_map(|r| &r[..w * 4]);
            // blurred, half the pixels show the same picture at a quarter of the work
            let step = if layer.blur > 0.8 { 2 } else { 1 };
            let (mut w, mut h) = (w, h);
            let px = if step == 2 {
                let mut p;
                (p, w, h) = blur::half(aside.pixels(), row, w, h);
                blur::blur::<4>(&mut p, w, h, layer.blur * s.k / 2.0);
                p.iter().map(|v| (v + 0.5) as u8).collect()
            } else if layer.blur > 0.05 {
                let mut p: Vec<f32> = rows.map(|v| *v as f32).collect();
                blur::blur::<4>(&mut p, w, h, layer.blur * s.k);
                p.iter().map(|v| (v + 0.5) as u8).collect()
            } else {
                rows.copied().collect()
            };
            let b = s.bitmap(&Pixels { w, h, px })?;
            self.aside = Some(aside);
            let (cx, cy) = r.center();
            s.transform(&about(cx, cy, layer.scale, layer.scale));
            s.image(&b, Rect::new(0.0, 0.0, (w * step) as f32 / s.k, (h * step) as f32 / s.k), layer.opacity);
            s.transform(&Matrix3x2::identity());
        }
        if fr.mark {
            s.icon(kit, MIC_OFF, Rect::new(s.snap(r.x + 11.9), s.snap(r.y + r.h / 2.0) - 7.5, 15.0, 15.0), Some(2.2), ALARM)?;
        }
        // orange: the microphone is used; green: the camera
        let (d, gap) = match fr.dots { Dots::Closed => (7.0, 4.0), Dots::Toast => (5.0, 3.0), _ => (6.0, 4.0) };
        let on: Vec<Rgba> = f.sys.used.iter().zip([ORANGE, GREEN]).filter(|(u, _)| !u.is_empty() && fr.dots != Dots::None).map(|(_, c)| c).collect();
        let run = on.len() as f32 * (d + gap) - gap;
        for (i, c) in on.into_iter().enumerate() {
            let along = i as f32 * (d + gap);
            let (x, y) = match fr.dots {
                _ if fr.pose.side() && fr.open == Layer::OUT => (r.x + (r.w - run) / 2.0 + along, r.y + 10.0),
                Dots::Closed => (r.x + r.w - 12.0 - run + along, r.y + (r.h - d) / 2.0),
                Dots::Toast => (r.x + r.w - 6.0 - d, r.y + (r.h - run) / 2.0 + along),
                _ => (r.x + r.w - 26.0 - run + along, r.y + 12.0),
            };
            let b = Rect::new(x, y, d, d).inset(d / 2.0 * (1.0 - fr.dot));
            s.shadow(kit, b, b.w / 2.0, false, Shadow { y: 0.0, blur: 6.0, spread: 0.0, color: c })?;
            if c == GREEN && fr.dots == Dots::Closed {
                // a small camera: the green dot there is the notifications'
                s.fill(Rect { y: b.y + b.h * 0.07, h: b.h * 0.86, ..b }, b.w * 0.26, c)?;
                s.fill(Rect::new(b.x + b.w * 1.13, b.y + b.h * 0.24, b.w * 0.3, b.h * 0.52), b.w * 0.12, c)?;
                continue;
            }
            s.fill(b, b.w / 2.0, c)?;
        }
        s.pop();
        if only.is_some() {
            s.pop_box();
        }
        s.end()
    }

    /// Behind the island: rings in the app's colour, after an alert that matters.
    #[allow(clippy::too_many_arguments)]
    fn rings(&self, kit: &Kit, s: &Surface, shape: Rect, round: f32, f: &Facts, toast: Layer, t: f32) -> Result<()> {
        let ai = f.ai_shown().filter(|_| toast.opacity <= 0.0).map(|v| ai_look(v).1);
        let c = ai.or(f.toast.color).unwrap_or(if f.toast.note == Note::Hot { ORANGE } else { note_look(f).1 });
        for p in [t - 0.3, t - 0.7].map(|t| t / 0.8).into_iter().filter(|p| *p > 0.0 && *p < 1.0) {
            let (far, wide) = (18.0 * p, 0.5 + 2.5 * (1.0 - p));
            s.ring(kit, shape.inset(-far - wide), round + far + wide, shape.inset(-far), round + far, c.alpha(0.75 * (1.0 - p)))?;
        }
        Ok(())
    }

    /// The team's colours go across the banner; the score comes after them, and its new number turns over.
    fn cheer(&self, kit: &Kit, s: &Surface, r: Rect, team: &matches::Side, t: f32) -> Result<()> {
        let colors = if team.colors.len() == 2 { [team.colors[0], team.colors[1]] } else { [MINT, WHITE] };
        let x = r.x - 260.0 + (r.w + 300.0) * ((t - 0.3) / 1.3).clamp(0.0, 1.0);
        for i in 0..6 {
            s.icon(kit, &["M10.4 0H24L13.6 24H0Z"], Rect::new(x + i as f32 * 34.0, r.y - 1.0, 60.0, r.h + 2.0), None, colors[i % 2])?;
        }
        let shown = ((t - 0.55) / 0.2).clamp(0.0, 1.0) * ((1.8 - t) / 0.25).clamp(0.0, 1.0);
        let big = Font { size: 38.0, weight: 800, ..TIME };
        s.text(kit, "GOOOAL!", big, r.x + (r.w - kit.measure("GOOOAL!", big)) / 2.0, r.y + (r.h - kit.line(big)) / 2.0, 0.0, 1000.0, false, WHITE.alpha(shown))
    }

    fn shadows(&self, kit: &Kit, s: &Surface, r: Rect, shape: Rect, fr: &Frame) -> Result<()> {
        let t = fr.shadow;
        // the shadow of a box on the side goes on with it past the edge
        let (r, top) = (if fr.pose == Pose::Top { r } else { shape }, fr.pose == Pose::Top);
        let m = |a: f32, b: f32| a + (b - a) * t;
        // the open island's numbers, or the card's
        let to = |open: f32, card: f32| open + (card - open) * fr.carded;
        // last in the list is lowest
        if t > 0.0 {
            let spread = 0.5 * t;
            s.ring(kit, shape.inset(-spread), fr.r + spread, shape, fr.r, black(to(0.35, 0.4) * t.min(1.0)))?;
            s.shadow(kit, r, fr.r, top, Shadow { y: to(8.0, 24.0) * t, blur: to(14.0, 60.0) * t, spread: to(-6.0, -12.0) * t, color: black(to(0.45, 0.6) * t.min(1.0)) })?;
        }
        // a moving theme shines around it
        if let Some(c) = theme::now().filter(|n| n.live.is_some() && t > 0.0).map(|n| n.glow) {
            s.halo(Rect::new(shape.x - 1.0, shape.y + 2.0, shape.w + 2.0, shape.h + 2.0), fr.r + 1.0, 13.0, c.alpha(0.55 * t.min(1.0)))?;
        }
        s.shadow(kit, r, fr.r, top, Shadow { y: m(6.0, to(1.0, 2.0)), blur: m(18.0, to(3.0, 4.0)), spread: m(-6.0, 0.0), color: black(m(0.45, to(0.18, 0.2))) })
    }

    fn surface(&mut self, kit: &Kit, s: &Surface, r: Rect, shape: Rect, fr: &Frame, paint: (f32, Option<(Rgba, f32)>)) -> Result<()> {
        let look = theme::now();
        // every coat has its own soft edge, as in the page: together they make the corners fuller
        let (smoke, hue) = paint;
        s.fill(shape, fr.r, Rgba(20.0, 20.0, 26.0, 0.6 * (1.0 - smoke)))?;
        let shut = TINT_CLOSED.mix(Rgba(11.0, 14.0, 22.0, 0.55), smoke);
        let shut = hue.map_or(shut, |(c, much)| shut.mix(c, much));
        let tint = shut.mix(TINT_OPEN.mix(TINT_CARD, fr.carded), fr.tint.clamp(0.0, 1.0));
        let opened = fr.tint.clamp(0.0, 1.0);
        // (an alert stands still: the effect is the open island's)
        let live = look.as_ref().is_some_and(|t| t.live.is_some()) && self.fx.is_some() && fr.look != Look::Note;
        if let Some(c) = self.plate.filter(|_| live) {
            return s.fill(shape, fr.r, c);
        }
        if live {
            let fx = self.fx.as_ref().unwrap();
            if self.fx_bmp.is_none() {
                self.fx_bmp = Some(s.bitmap_of(&fx.px, fx.w, fx.h)?);
            }
            let (x, y) = Self::fx_at(s, fr);
            s.image_in(self.fx_bmp.as_ref().unwrap(), Rect::new(x, y, fx.w as f32 / s.k, fx.h as f32 / s.k), shape, fr.r)?;
            if theme::black_closed() {
                theme::on_black(true, || s.fill(shape, fr.r, black(1.0 - opened)))?;
            }
            return Ok(());
        }
        if let Some(t) = look.as_ref().filter(|t| fr.solid || !t.glass || t.photo().is_some()) {
            // (3.6.59) a photo theme's picture, fitted to the island. Before, it was
            // square-cropped from its middle and buried under the full gradient: the
            // closed capsule showed a dark slice with no one in it, and the paid
            // themes' WebP figures never decoded at all on a Windows without the
            // WebP codec pack. Now: an opaque photo covers with its subject in frame
            // under a thinned veil; a transparent figure stands whole at the left
            // over the theme's own background, as its preview card places it.
            let mut veiled = false;
            if let Some(bytes) = t.photo() {
                let name = bytes.iter().fold(0xcbf29ce484222325u64, |h, b| (h ^ *b as u64).wrapping_mul(0x100000001b3));
                if self.photo.as_ref().map(|(n, _, _)| *n) != Some(name) {
                    self.photo = kit.decode_image(bytes, 900).ok().map(|mut px| {
                        // a figure is known by its transparency; it is also softened,
                        // as its preview draws it at half strength, so words over it read
                        let clear = px.px.chunks_exact(4).filter(|p| p[3] < 24).count();
                        let figure = clear * 100 > px.w * px.h * 3;
                        if figure {
                            for p in px.px.iter_mut() {
                                *p = (*p as u32 * 150 / 255) as u8;
                            }
                        }
                        (name, px, figure)
                    });
                    self.photo_bmp = None;
                }
                if let Some((_, px, figure)) = &self.photo {
                    if self.photo_bmp.is_none() {
                        self.photo_bmp = s.bitmap(px).ok();
                    }
                    if let Some(b) = &self.photo_bmp {
                        let aspect = px.w as f32 / px.h.max(1) as f32;
                        if *figure {
                            t.surface(s, shape, fr.r, r)?;
                            // fitted to the visible island (r), not shape: shape reaches 60px
                            // past the screen edge, and fitting to it hid the face up there.
                            // (3.6.62) he breathes: the preview sheets bob the figure
                            // (fi-cr7-pose/fi-messi-pose), the island now does too, and
                            // a touch smaller so he stands beside the content panels
                            // instead of fighting the artwork tile and the tabs
                            let bob = (self.motion_t * 0.9).sin();
                            let mut fig = theme::photo_figure(r, aspect);
                            fig = Rect::new(fig.x, fig.y + fig.h * 0.06 - bob * 1.5, fig.w, fig.h * 0.94);
                            s.image_in_alpha(b, fig, shape, fr.r, 0.92 + 0.08 * bob)?;
                            veiled = true; // the background is already down
                        } else {
                            s.image_in(b, theme::photo_cover(r, aspect, t.photo_at()), shape, fr.r)?;
                            t.veil(s, shape, fr.r, r)?;
                            veiled = true;
                        }
                    }
                }
            }
            if !veiled {
                t.surface(s, shape, fr.r, r)?;
            }
        } else if fr.solid {
                s.linear(shape, fr.r, r, 180.0, &[(0.0, Rgba(44.0, 53.0, 55.0, 1.0)), (1.0, Rgba(27.0, 32.0, 34.0, 1.0))])?;
            } else if let Some(g) = &self.glass {
                if self.glass_bmp.is_none() {
                    self.glass_bmp = Some(s.bitmap(g)?);
                }
                // it lies still in the window, wherever the island is drawn in it
                let at = s.at.get();
                let (b, all) = (self.glass_bmp.as_ref().unwrap(), Rect::new(-at.0 as f32 / s.k, -at.1 as f32 / s.k, WIN_W, WIN_H));
                s.image_in(b, all, shape, fr.r)?;
                // thick glass: towards its edge it bends what is behind more and more
                // (3.6.61) the lensing rim in every state, not notifications only
                for (width, by) in [(11.0, 1.12), (7.5, 1.3), (4.0, 1.6)] {
                    s.rim_bent(kit, b, all, shape, fr.r, width, by)?;
                }
            }
        match &look {
            None => s.fill(shape, fr.r, tint)?,
            Some(t) if t.glass && !fr.solid => s.fill(shape, fr.r, t.tint[0].mix(t.tint[1], fr.tint.clamp(0.0, 1.0)))?,
            _ => {}
        }
        let dark = theme::black_closed().then(|| black(1.0 - opened));
        let warn = matches!(fr.look, Look::Alert | Look::Lost);
        if let Some(c) = dark.filter(|_| warn) {
            theme::on_black(true, || s.fill(shape, fr.r, c))?;
        }
        if fr.glow > 0.0 {
            let light = |at: (f32, f32), size: (f32, f32), c: Rgba, end: f32| s.radial(shape, fr.r, (r.x + r.w * at.0, r.y + r.h * at.1), (r.w * size.0, r.h * size.1), &[(0.0, c), (end, c.alpha(0.0))], fr.glow);
            // the first in the page's list is on top
            match fr.look {
                Look::Alert => light((0.5, 0.0), (1.2, 1.2), GOLD.alpha(0.35), 0.65)?,
                Look::Lost => light((0.0, 0.5), (1.2, 1.4), ALARM.alpha(0.3), 0.65)?,
                // the page means one here too, but its rule doesn't hold and none shows
                Look::Card => {}
                _ => {
                    light((0.0, 1.0), (1.2, 0.9), MINT.alpha(0.30), 0.6)?;
                    light((1.0, 0.0), (0.8, 0.7), MINT.alpha(0.14), 0.6)?;
                }
            }
        }
        if let Some(t) = &look {
            if dark.is_some() && opened <= 0.0 && warn {
                return Ok(());
            }
            t.deco(s, shape, fr.r, r)?;
            // (3.6.62) a paid/photo theme's gentle motion, under the content
            // panels: a slow light sweep in its own colours and gold dust
            // drifting up, as its preview card animates. Cheap: one gradient
            // band and a few dozen dots, only while the island is open.
            if let Some([c1, c2]) = t.motion.filter(|_| opened > 0.0) {
                let phase = (self.motion_t % 7.0) / 7.0;
                let band = Rect::new(shape.x - shape.w * 0.35 + phase * shape.w * 1.7, shape.y, shape.w * 0.42, shape.h);
                s.linear(shape, fr.r, band, 100.0, &[(0.0, c1.alpha(0.0)), (0.5, c1.alpha(0.15 * opened)), (1.0, c1.alpha(0.0))])?;
                for i in 0..26 {
                    let h1 = ((i * 37 + 11) % 101) as f32 / 101.0;
                    let h2 = ((i * 53 + 7) % 103) as f32 / 103.0;
                    let rise = (self.motion_t * (0.014 + h2 * 0.02) + h1).fract();
                    let x = shape.x + h2 * shape.w + (self.motion_t * 0.35 + h1 * 6.28).sin() * 4.0;
                    let y = shape.y + shape.h - rise * shape.h;
                    let a = (rise * std::f32::consts::PI).sin() * 0.5 * opened;
                    if a > 0.02 {
                        let d = 1.6 + h1 * 1.8;
                        s.fill(Rect::new(x, y, d, d), d / 2.0, if i % 3 == 0 { c2.alpha(a) } else { c1.alpha(a) })?;
                    }
                }
            }
            if !t.light && !t.mono {
                s.linear(shape, fr.r, r, 180.0, &[(0.0, white(0.06)), (0.45, white(0.0))])?;
            }
            if let Some(c) = dark.filter(|_| !warn) {
                theme::on_black(true, || s.fill(shape, fr.r, c))?;
            }
            return self.edge(kit, s, r, shape, fr, t.line_w, if dark.is_some() { t.line.alpha(opened) } else { t.line }, None);
        }
        let (a, end) = if matches!(fr.look, Look::Open | Look::Note | Look::Card) { (0.16, 0.38) } else { (0.06, 0.45) };
        s.linear(shape, fr.r, r, 180.0, &[(0.0, white(a)), (end, white(0.0))])?;
        let e = fr.edge;
        self.edge(kit, s, r, shape, fr, e, white(0.22 * e), Some(white(0.55 * e)))
    }

    /// The line just inside the island's edge, `e` wide, and the light on its top.
    #[allow(clippy::too_many_arguments)]
    fn edge(&self, kit: &Kit, s: &Surface, r: Rect, shape: Rect, fr: &Frame, e: f32, line: Rgba, light: Option<Rgba>) -> Result<()> {
        if e > 0.0 {
            let inner = Rect::new(r.x + e, r.y + e, r.w - 2.0 * e, r.h - 2.0 * e);
            // the top corners are square: the inner edge's top is drawn above the box and cut
            let open_in = match fr.pose {
                Pose::Top => Rect::new(inner.x, shape.y, inner.w, inner.y + inner.h - shape.y),
                p => p.body(inner),
            };
            s.ring(kit, shape, fr.r, open_in, (fr.r - e).max(0.0), line)?;
            if fr.pose == Pose::Top {
                s.fill(Rect::new(inner.x, r.y, inner.w, e), 0.0, line)?;
                if let Some(c) = light {
                    s.fill(Rect::new(r.x, r.y, r.w, e), 0.0, c)?;
                }
            } else {
                match fr.pose {
                    Pose::Left => s.fill(Rect { x: r.x, w: e, ..inner }, 0.0, line)?,
                    Pose::Right => s.fill(Rect { x: r.x + r.w - e, w: e, ..inner }, 0.0, line)?,
                    _ => {}
                }
                // the light on its top edge follows the round corners
                if let Some(c) = light {
                    s.push_box(Rect { h: r.h / 2.0, ..shape });
                    s.ring(kit, shape, fr.r, Rect { y: shape.y + e, ..shape }, fr.r, c)?;
                    s.pop_box();
                }
            }
        }
        Ok(())
    }

    fn arts(&mut self, s: &Surface, moving: bool) -> Result<[ID2D1Bitmap; 4]> {
        let at = &mut self.art_bmp[moving as usize];
        if at.is_none() {
            *at = Some([s.bitmap(&self.art.big)?, s.bitmap(&self.art.small)?, s.bitmap(&self.art.glow)?, s.bitmap(&self.art.mid)?]);
        }
        Ok(at.clone().unwrap())
    }

    #[allow(clippy::too_many_arguments)]
    fn layer(&mut self, kit: &Kit, s: &Surface, which: usize, r: Rect, fr: &Frame, f: &Facts, t: &Touch) -> Result<()> {
        let side = fr.pose.side();
        let r = if which < 2 && !side { between(r, f) } else { r };
        match which {
            0 if side => {
                closed::dot(s, r.x + r.w / 2.0, r.y + r.h - 13.0, f.dot)?;
                self.side_idle(kit, s, r, f)
            }
            1 if side => self.side_compact(kit, s, r, fr, f),
            2 if matches!(f.toast.note, Note::Phone | Note::Update) => self.from_phone(kit, s, r, &f.toast),
            2 if side => self.side_toast(kit, s, r, f),
            0 => {
                closed::dot(s, r.x + r.w - closed::DOT_IN, r.y + r.h / 2.0, f.dot)?;
                self.idle(kit, s, r, f)
            }
            1 => self.compact(kit, s, r, fr, f),
            2 if f.toast.note == Note::App => self.notification(kit, s, r, &f.toast, fr.party),
            2 => {
                if f.toast.note == Note::MeetNow {
                    s.radial(fr.pose.body(s.snap_rect(r)), fr.r, (r.x + r.w, r.y + r.h / 2.0), (r.w * 1.2, r.h * 1.4), &[(0.0, GREEN.alpha(0.32)), (0.65, GREEN.alpha(0.0))], 1.0)?;
                }
                self.toast(kit, s, r, f, bell(fr.party))
            }
            5 => self.peek(kit, s, r, fr, f),
            3 => self.reminder(kit, s, r, fr, f, t),
            _ => self.open(kit, s, r, fr, f, t),
        }
    }

    /// The wave of a still frame drawn without it: where it is, and its bars at `t` when asked to.
    /// They go straight into the pixels: Direct2D keeps its helper threads awake after each drawing,
    /// and for five bars 60 times a second that was most of a core.
    pub fn wave(&self, kit: &Kit, s: &Surface, fr: &Frame, f: &Facts, t: Option<f32>) -> Rect {
        let r = Rect { x: s.snap(fr.rect().x), ..fr.rect() };
        if f.taken() && fr.compact == Layer::IN {
            return Rect::new(r.x, r.y, 0.0, 0.0);
        }
        if fr.compact == Layer::IN && !fr.pose.side() && f.radio.on() && !f.playing {
            // the radio's bars, where compact() leaves their room; no song's flow over them
            let r = song_room(r, f);
            let (x, y) = (r.x + r.w - 14.0 - 20.5, r.y + r.h / 2.0 - 6.5);
            if t.is_some() {
                for (b, k) in bars(s, x, y, SMALL, t) {
                    s.pill(Rect { y: b.y + b.h / 2.0 * (1.0 - k), h: b.h * k, ..b }, (b.w / 2.0, 2.0 * k), MINT);
                }
            }
            return Rect::new(x, y, 20.5, SMALL.2);
        }
        if f.face == Face::Sound && fr.compact == Layer::IN && !fr.pose.side() {
            let r = line_room(song_room(r, f));
            if let Some(t) = t {
                closed::line_over(s, r, f.beat, t);
            }
            return closed::line_box(r);
        }
        if fr.compact == Layer::IN && !fr.pose.side() && f.face.has_room() {
            if f.played == Played::Cover {
                return Rect::new(r.x, r.y, 0.0, 0.0);
            }
            if f.played == Played::Full {
                let r = song_room(r, f);
                if let Some(t) = t {
                    let (x, y) = ((r.x * s.k).round() as i32 + s.at.get().0, (r.y * s.k).round() as i32 + s.at.get().1);
                    let (w, h) = (((r.w * s.k).round() as i32).min(s.w - x), ((r.h * s.k).round() as i32).min(s.h - y));
                    if x >= 0 && y >= 0 && w > 0 && h > 0 {
                        fx::flow(&mut s.pixels_mut()[((y * s.w + x) * 4) as usize..], (w as usize, h as usize, s.w as usize * 4), s.k, behind(s, r, f), f.beat, t, theme::flow_colors());
                    }
                }
                return r;
            }
        }
        // the Radio tab's waveform, dancing while a station plays (3.6.57)
        if fr.open == Layer::IN && f.tab == RADIO {
            let w = radio_wave(r.x + 16.0);
            if let Some(t) = t.filter(|_| f.radio.on()) {
                radio_bars(s, w, Some(t), MINT);
            }
            return w;
        }
        let n = if fr.pose.side() && fr.open != Layer::IN && fr.peek != Layer::IN { 4 } else { 5 };
        let ((x, y), size) = if n == 4 { (side_eq(r), SMALL) } else if fr.open == Layer::IN { (Places::new(kit, r, f, &fr.tabs).eq, BIG) } else if fr.peek == Layer::IN { ((r.x + r.w - 49.0, 29.0), BIG) } else { let r = song_room(r, f); ((r.x + r.w - 14.0 - 20.5, r.y + r.h / 2.0 - 6.5), SMALL) };
        if t.is_some() {
            for (b, k) in bars(s, x, y, size, t).into_iter().take(n) {
                s.pill(Rect { y: b.y + b.h / 2.0 * (1.0 - k), h: b.h * k, ..b }, (b.w / 2.0, 2.0 * k), MINT);
            }
        }
        Rect::new(x, y, 5.0 * size.0 + 4.0 * size.1, size.2)
    }

    /// The System tab's bars over a still picture drawn without them, straight into the pixels as
    /// the wave is. Gives back the part they are in.
    pub fn bars(&self, s: &Surface, fr: &Frame, f: &Facts) -> Rect {
        let r = Rect { x: s.snap(fr.rect().x), ..fr.rect() };
        for b in full_bars(s, r, &f.sys).into_iter().filter(|b| b.w > 0.0) {
            s.pill(b, (3f32.min(b.w / 2.0), 2.5), MINT);
        }
        Rect::new(r.x + 16.0, 112.0, 468.0, 96.0)
    }

    fn eq(&self, s: &Surface, x: f32, y: f32, size: (f32, f32, f32), t: Option<f32>, n: usize) -> Result<()> {
        for (b, k) in bars(s, x, y, size, t).into_iter().take(n) {
            s.transform(&about(0.0, b.y + size.2 / 2.0, 1.0, k));
            s.fill(b, 2.0, MINT)?;
        }
        s.transform(&Matrix3x2::identity());
        Ok(())
    }

    /// Closed with nothing going on.
    fn idle(&self, kit: &Kit, s: &Surface, r: Rect, f: &Facts) -> Result<()> {
        let mid = r.y + r.h / 2.0;
        // the wheel's volume is said in every look
        let face = if f.temp.as_deref() == Some("Volume") { Face::Classic } else { f.face };
        let mood = if f.asleep { Mood::Asleep } else { Mood::Awake };
        match face {
            Face::Black => Ok(()),
            Face::Eyes => closed::eyes(kit, s, r, mood, f.gaze),
            Face::Cat => {
                closed::cat(kit, s, r.x + 12.0, mid, mood)?;
                closed::words(kit, s, r, &f.time, WHITE)
            }
            Face::Sound => closed::line(s, r, 0.0, 0.0),
            Face::Ring => match &f.ring {
                Some((part, c, said)) => {
                    closed::ring(s, r.x + 22.0, mid, *part, *c)?;
                    closed::words(kit, s, r, if said.is_empty() { &f.time } else { said }, WHITE)
                }
                None => closed::words(kit, s, r, &f.time, WHITE),
            },
            Face::Match => match &f.today {
                Some((said, colors)) => {
                    closed::ball(kit, s, r.x + 12.0, mid)?;
                    for (i, c) in colors.iter().enumerate().filter(|_| f.dot <= 0.0) {
                        s.fill(Rect::new(r.x + r.w - 20.0 + i as f32 * 4.0, mid - 6.0, 4.0, 12.0), 0.0, *c)?;
                    }
                    closed::words(kit, s, r, said, WHITE)
                }
                None => {
                    closed::ball(kit, s, r.x + 12.0, mid)?;
                    closed::words(kit, s, r, &f.time, WHITE)
                }
            },
            _ => closed::words(kit, s, r, &f.time, WHITE),
        }
    }

    /// Closed while a song plays: its cover and the wave.
    fn compact(&mut self, kit: &Kit, s: &Surface, r: Rect, fr: &Frame, f: &Facts) -> Result<()> {
        if let Some(t) = f.rec {
            let (mid, font) = (r.y + r.h / 2.0, Font { size: 13.5, ..TIME });
            s.fill(Rect::new(r.x + 12.0, mid - 4.5, 9.0, 9.0), 4.5, ALARM)?;
            s.text(kit, &fmt(t as f32), font, r.x + 28.0, mid - kit.line(font) / 2.0, 0.0, 1000.0, false, WHITE)?;
            return stop_look(s, stop_button(r, false));
        }
        if f.timer.notch {
            let (c, font) = (phase_color(f.timer.phase), Font { size: 13.5, ..TIME });
            let t = fmt(f.timer.left.ceil());
            if f.face == Face::Ring {
                closed::ring(s, r.x + 18.0, r.y + r.h / 2.0, f.timer.part, c)?;
            } else {
                s.icon(kit, CLOCK, Rect::new(r.x + 4.0, r.y + r.h / 2.0 - 9.0, 18.0, 18.0), S, c)?;
            }
            return s.text(kit, &t, font, r.x + r.w - 14.0 - kit.measure(&t, font), r.y + (r.h - kit.line(font)) / 2.0, 0.0, 1000.0, false, c);
        }
        if let Some(m) = f.matches.as_ref().filter(|m| m.live()).map(|m| &m.big) {
            // the crests around the score, and the minute
            let (mid, big, small) = (r.y + r.h / 2.0, Font { size: 15.0, ..TIME }, Font { size: 13.0, ..TIME });
            let (score, y) = (score(m), mid - CREST / 2.0);
            let (x, w) = (r.x + 11.0, kit.measure(&score, big));
            self.crest(s, &m.sides[0].id, x, y, false)?;
            s.text(kit, &score, big, x + CREST + 7.0, mid - kit.line(big) / 2.0, 0.0, 1000.0, false, WHITE)?;
            self.crest(s, &m.sides[1].id, x + CREST + 14.0 + w, y, false)?;
            let end = r.x + r.w - 12.0;
            s.fill(Rect::new(end - kit.measure(&m.clock, small) - 13.0, mid - 3.0, 6.0, 6.0), 3.0, MINT)?;
            return self.to_right(kit, s, &m.clock, small, end, mid - kit.line(small) / 2.0, 0.0, MINT);
        }
        if let Some(v) = f.ai_shown() {
            let (said, c, ink) = ai_look(v);
            let (mid, face, small) = (r.y + r.h / 2.0, Font { size: 13.0, ..TIME }, Font { size: 12.5, weight: 500, ..TIME });
            spark(kit, s, r.x + 20.0, mid, v, c)?;
            self.text_left(kit, s, said, face, r.x + 36.0, mid - kit.line(face) / 2.0, 0.0, ink)?;
            return if v.state == ai::State::Waiting { Ok(()) } else { self.to_right(kit, s, &fmt(v.secs as f32), small, r.x + r.w - 14.0, mid - kit.line(small) / 2.0, 0.0, DIM) };
        }
        if f.radio.on() && !f.playing {
            // the radio is on: its mark, the station's name, and the bars (wave() moves them)
            let mid = r.y + r.h / 2.0;
            closed::dot(s, r.x + r.w - closed::DOT_IN, mid, f.dot)?;
            let r = song_room(r, &Facts { dot: f.dot, ..Default::default() });
            s.icon(kit, RADIO_ICON, Rect::new(r.x + 10.0, mid - 9.0, 18.0, 18.0), S, MINT)?;
            if let Some(st) = f.radio.station() {
                let face = font(12.5, 600);
                let name = kit.cut(&st.name, face, r.w - 78.0, 1);
                self.to_right(kit, s, &name, face, r.x + r.w - 42.0, mid - kit.line(face) / 2.0, 0.0, WHITE)?;
            }
            return match fr.wave {
                Some(_) => Ok(()),
                None => self.eq(s, r.x + r.w - 14.0 - 20.5, mid - 6.5, SMALL, None, 5),
            };
        }
        let mid = r.y + r.h / 2.0;
        closed::dot(s, r.x + r.w - closed::DOT_IN, mid, f.dot)?;
        // (`r` is without the dots already)
        let r = song_room(r, &Facts { dot: f.dot, ..Default::default() });
        match f.face {
            Face::Cat => closed::cat(kit, s, r.x + 10.0, mid, Mood::Happy)?,
            Face::Eyes => closed::eyes(kit, s, r, Mood::Happy, 0)?,
            _ => {}
        }
        let a = s.snap_rect(Rect::new(r.x + 10.0, mid - 10.0, 20.0, 20.0));
        if f.face != Face::Cat && !self.art.small.px.is_empty() {
            let [_, small, ..] = self.arts(s, fr.compact != Layer::IN)?;
            s.ring(kit, a.inset(-0.5), 6.5, a, 6.0, white(0.15))?;
            s.image_rounded(&small, a, 6.0)?;
        }
        if f.face == Face::Sound {
            return fr.wave.map_or(Ok(()), |t| closed::line(s, line_room(r), f.beat, t));
        }
        if f.face.has_room() && f.played != Played::Small {
            if f.played == Played::Cover {
                let w = kit.measure(&f.time, TIME);
                return s.text(kit, &f.time, TIME, r.x + r.w - 14.0 - w, r.y + (r.h - kit.line(TIME)) / 2.0, 0.0, 1000.0, false, WHITE);
            }
            // on its way in or out: the same light as a picture
            if let Some(t) = fr.wave {
                let (w, h) = ((r.w * s.k).round() as usize, (r.h * s.k).round() as usize);
                let mut px = [0, 0, 0, 255].repeat(w * h);
                fx::flow(&mut px, (w, h, w * 4), s.k, behind(s, r, f), f.beat, t, theme::flow_colors());
                for p in px.chunks_exact_mut(4) {
                    p[3] = p[0].max(p[1]).max(p[2]);
                }
                let b = s.bitmap(&Pixels { w, h, px })?;
                s.image(&b, Rect::new(r.x, r.y, w as f32 / s.k, h as f32 / s.k), 1.0);
            }
            return Ok(());
        }
        match (fr.wave, f.playing) {
            (None, true) => Ok(()),
            (t, p) => self.eq(s, r.x + r.w - 14.0 - 20.5, r.y + r.h / 2.0 - 6.5, SMALL, t.filter(|_| p), 5),
        }
    }

    /// Barcelona's match, on or coming, over the rest of the day's and the next ones.
    fn matches(&self, kit: &Kit, s: &Surface, r: Rect, v: &matches::View, t: &Touch) -> Result<()> {
        let (x, w) = (r.x + 16.0, r.w - 32.0);
        let b = s.snap_rect(Rect::new(x, 54.0, w, 106.0));
        match_card(kit, s, b, 16.0)?;
        for (at, b) in table_parts(kit, x, v) {
            let h = t.hover[at.index()];
            s.fill(s.snap_rect(b), 9.0, black(0.24).mix(white(0.17), h))?;
            self.middle(kit, s, b, "الجدول", SWITCH, b.y + (b.h - kit.line(SWITCH)) / 2.0, SOFT.mix(WHITE, h))?;
        }
        let parts = game_parts(kit, x, v);
        for (at, b, said) in parts.iter().filter(|p| !p.2.is_empty()) {
            self.switch(kit, s, *b, said, t.hover[at.index()])?;
        }
        let m = &v.big;
        let name = font(12.5, 600);
        for (i, side) in m.sides.iter().enumerate() {
            let c = Rect::new(if i == 0 { b.x } else { b.x + b.w - 156.0 }, b.y, 156.0, b.h);
            // a name is lower than a crest, and stays clear of the buttons in the corners
            let y = b.y + if cfg!(feature = "store") { 26.0 } else { 16.0 };
            self.crest(s, &side.id, c.x + (c.w - CREST_BIG) / 2.0, y, true)?;
            let room = kit.measure(&side.name, name).min(c.w - 16.0);
            s.text(kit, &side.name, name, c.x + (c.w - room) / 2.0, b.y + 72.0, 0.0, room + 0.5, false, WHITE)?;
        }
        let (small, big) = (font(12.5, 600), Font { size: if m.stage == Stage::Soon { 22.0 } else { 36.0 }, weight: 700, ..TIME });
        // before it, the hour stands where the score will be
        let (said, under, c) = match m.stage {
            Stage::Soon if v.when.1.is_empty() => (v.when.0.clone(), "", SOFT),
            Stage::Soon => (v.when.1.clone(), v.when.0.as_str(), SOFT),
            Stage::Live => (score(m), m.clock.as_str(), MINT),
            Stage::Over => (score(m), "انتهت المباراة", SOFT),
        };
        self.middle(kit, s, b, &m.league, font(10.5, 500), b.y + 14.0, quiet())?;
        self.middle(kit, s, b, &said, big, b.y + 50.0 - kit.line(big) / 2.0, WHITE)?;
        self.middle(kit, s, b, under, small, b.y + 74.0, c)?;
        if v.rows.is_empty() {
            return Ok(());
        }
        let rows = &v.rows[v.at..(v.at + MATCH_ROWS).min(v.rows.len())];
        let b = s.snap_rect(Rect::new(x, 168.0, w, 76.0));
        match_card(kit, s, b, 16.0)?;
        for (at, b, _) in parts.iter().filter(|p| p.2.is_empty()) {
            s.fill(s.snap_rect(*b), 12.0, white(0.08 * t.hover[at.index()]))?;
        }
        let f = font(13.0, 500);
        for (i, (m, when)) in rows.iter().enumerate() {
            let y = b.y + 2.0 + i as f32 * MATCH_ROW;
            if i > 0 {
                s.fill(s.snap_rect(Rect::new(b.x + 14.0, y, b.w - 28.0, 1.0)), 0.0, white(0.08))?;
            }
            let (top, line) = (y + (MATCH_ROW - CREST) / 2.0, y + (MATCH_ROW - kit.line(f)) / 2.0);
            let names = format!("{} - {}", m.sides[0].name, m.sides[1].name);
            let room = kit.measure(&names, f).min(b.w - 200.0);
            self.crest(s, &m.sides[0].id, b.x + 14.0, top, false)?;
            s.text(kit, &names, f, b.x + 41.0, line, 0.0, room + 0.5, false, WHITE)?;
            self.crest(s, &m.sides[1].id, b.x + 49.0 + room, top, false)?;
            let (said, c) = match m.stage {
                Stage::Soon => (when.clone(), SOFT),
                Stage::Live => (format!("{}   {}", score(m), m.clock), MINT),
                Stage::Over => (format!("{}   FT", score(m)), SOFT),
            };
            self.to_right(kit, s, &said, Font { tabular: true, ..f }, b.x + b.w - 14.0, line, 0.0, c)?;
        }
        let over = v.rows.len().saturating_sub(MATCH_ROWS) as f32 * MATCH_ROW;
        scrollbar(s, Rect::new(b.x, b.y + 12.0, b.w - 4.0, b.h - 24.0), over, v.at as f32 * MATCH_ROW)
    }

    fn switch(&self, kit: &Kit, s: &Surface, b: Rect, said: &str, hover: f32) -> Result<()> {
        s.fill(s.snap_rect(b), 9.0, black(0.24).mix(white(0.17), hover))?;
        self.middle(kit, s, b, said, SWITCH, b.y + (b.h - kit.line(SWITCH)) / 2.0, SOFT.mix(WHITE, hover))
    }

    /// One match: what happened by the minute, home on the left, or the two elevens.
    fn game(&self, kit: &Kit, s: &Surface, r: Rect, v: &matches::View, g: &matches::Game, t: &Touch) -> Result<()> {
        let (x, w) = (r.x + 16.0, r.w - 32.0);
        let b = s.snap_rect(Rect::new(x, 54.0, w, 190.0));
        match_card(kit, s, b, 16.0)?;
        for (at, b, said) in game_parts(kit, x, v) {
            self.switch(kit, s, b, said, t.hover[at.index()])?;
        }
        let (m, mid, top) = (&g.of, b.x + b.w / 2.0, b.y + TABLE_HEAD);
        let total = Font { size: 16.0, weight: 700, ..TIME };
        let small = font(11.0, 500);
        let said = if m.stage == matches::Stage::Soon { "vs".into() } else { score(m) };
        let half = kit.measure(&said, total) / 2.0;
        let clock = match m.stage { matches::Stage::Live => m.clock.as_str(), matches::Stage::Over => "FT", _ => "" };
        self.middle(kit, s, b, &said, total, b.y + 19.0 - kit.line(total) / 2.0, WHITE)?;
        self.crest(s, &m.sides[0].id, mid - half - 10.0 - CREST, b.y + 9.5, false)?;
        self.crest(s, &m.sides[1].id, mid + half + 10.0, b.y + 9.5, false)?;
        s.text(kit, clock, small, mid + half + 38.0, b.y + 19.0 - kit.line(small) / 2.0, 0.0, 100.0, false, if m.stage == matches::Stage::Live { MINT } else { quiet() })?;
        let f = font(12.5, 600);
        let line = |i: usize, f: Font| top + i as f32 * TABLE_LINE + (TABLE_LINE - kit.line(f)) / 2.0;
        let Some(d) = &g.detail else { return self.middle(kit, s, b, "جاري التحميل", f, line(2, f), quiet()) };
        let card = |x: f32, y: f32, red: bool| s.fill(s.snap_rect(Rect::new(x, y - 5.5, 8.0, 11.0)), 2.0, if red { ALARM } else { YELLOW });
        if g.lineups {
            if d.teams.iter().all(|t| t.1.is_empty()) {
                return self.middle(kit, s, b, "مفيش تشكيلات لسه", f, line(2, f), quiet());
            }
            s.fill(s.snap_rect(Rect::new(mid, top + 4.0, 1.0, b.h - TABLE_HEAD - 14.0)), 0.0, white(0.08))?;
            for (i, (shape, l)) in d.teams.iter().enumerate() {
                let left = b.x + 14.0 + i as f32 * (b.w / 2.0);
                s.text(kit, shape, small, left, top + 1.0, 0.0, 100.0, false, quiet())?;
                // six and five, under each other
                for (n, p) in l.iter().take(11).enumerate() {
                    let (px, y) = (left + (n / 6) as f32 * 110.0, top + 28.0 + (n % 6) as f32 * 21.5);
                    let face = font(12.0, 500);
                    s.text(kit, &p.number, Font { tabular: true, ..small }, px, y - kit.line(small) / 2.0, 0.0, 18.0, false, quiet())?;
                    let room = if p.yellow || p.red { 70.0 } else { 84.0 };
                    s.text(kit, &p.name, face, px + 19.0, y - kit.line(face) / 2.0, 0.0, room, false, WHITE)?;
                    if p.yellow || p.red {
                        card(px + 23.0 + kit.measure(&p.name, face).min(room), y, p.red)?;
                    }
                }
            }
            return Ok(());
        }
        if d.moments.is_empty() {
            return self.middle(kit, s, b, "مفيش حاجة لسه", f, line(2, f), quiet());
        }
        let faint = font(11.5, 400);
        for (i, e) in d.moments.iter().skip(g.at).take(matches::LINES).enumerate() {
            let (y, home) = (top + (i as f32 + 0.5) * TABLE_LINE, e.side == 0);
            let minute = Font { tabular: true, ..font(12.0, 600) };
            self.middle(kit, s, b, &e.at, minute, line(i, minute), MINT)?;
            // away from the minute: the sign, the name, the other name
            let icon = Rect::new(if home { mid - 48.0 } else { mid + 34.0 }, y - 7.0, 14.0, 14.0);
            match e.what {
                matches::What::Goal => s.icon(kit, BALL, icon, S, WHITE)?,
                matches::What::Change => s.icon(kit, SWAP, icon, S, GREEN)?,
                w => card(icon.x + 3.0, y, w == matches::What::Red)?,
            }
            let who = kit.measure(&e.who, f).min(150.0);
            let with = kit.measure(&e.with, faint).min(172.0 - who - 8.0);
            let (a, z) = if home { (mid - 58.0 - who, mid - 66.0 - who - with) } else { (mid + 58.0, mid + 66.0 + who) };
            s.text(kit, &e.who, f, a, line(i, f), 0.0, who + 0.5, false, WHITE)?;
            if with > 20.0 {
                s.text(kit, &e.with, faint, z, line(i, faint), 0.0, with + 0.5, false, quiet())?;
            }
        }
        let over = d.moments.len().saturating_sub(matches::LINES) as f32 * TABLE_LINE;
        scrollbar(s, Rect::new(b.x, top + 6.0, b.w - 4.0, b.h - TABLE_HEAD - 16.0), over, g.at as f32 * TABLE_LINE)
    }

    /// A league's standings, or the leagues to choose from.
    fn standings(&self, kit: &Kit, s: &Surface, r: Rect, v: &matches::View, table: &matches::Table, t: &Touch) -> Result<()> {
        let (x, w) = (r.x + 16.0, r.w - 32.0);
        let b = s.snap_rect(Rect::new(x, 54.0, w, 190.0));
        match_card(kit, s, b, 16.0)?;
        let parts = table_parts(kit, x, v);
        let part = |i: usize| parts.iter().find(|p| p.0 == Target::Table(i)).map(|p| p.1);
        let hover = |i: usize| t.hover[Target::Table(i).index()];
        if let (Some(a), Some(z)) = (part(0), part(1)) {
            s.fill(s.snap_rect(Rect { w: a.w + z.w, ..a }.inset(-2.0)), 10.0, black(0.24))?;
            s.fill(s.snap_rect(z), 8.0, white(0.17))?;
            for (i, (name, b)) in [("الماتشات", a), ("الجدول", z)].into_iter().enumerate() {
                self.middle(kit, s, b, name, SWITCH, b.y + (b.h - kit.line(SWITCH)) / 2.0, if i == 1 { WHITE } else { SOFT.mix(WHITE, hover(0)) })?;
            }
        }
        if let Some(l) = part(2) {
            s.fill(s.snap_rect(l), 8.0, white(0.1 * if table.many { hover(2) } else { 0.0 }))?;
            s.text(kit, table.name, LEAGUE, l.x + 7.0, l.y + (l.h - kit.line(LEAGUE)) / 2.0, 0.0, l.w, false, WHITE)?;
            if table.many {
                s.icon(kit, CHEVRON, Rect::new(l.x + l.w - 20.0, l.y + 4.5, 13.0, 13.0), S, SOFT)?;
            }
        }
        let (f, top) = (font(12.5, 500), b.y + TABLE_HEAD);
        let line = |i: usize| top + i as f32 * TABLE_LINE;
        let text = |i: usize, f: Font| line(i) + (TABLE_LINE - kit.line(f)) / 2.0;
        let over = table.len().saturating_sub(matches::LINES) as f32 * TABLE_LINE;
        let bar = |s: &Surface| scrollbar(s, Rect::new(b.x, top + 6.0, b.w - 4.0, b.h - TABLE_HEAD - 16.0), over, table.at as f32 * TABLE_LINE);
        if let Some(l) = &table.choose {
            for (i, name) in l.iter().skip(table.at).take(matches::LINES).enumerate() {
                let row = part(3 + i).unwrap_or_default();
                s.fill(s.snap_rect(row), 9.0, white(0.08 * hover(3 + i)))?;
                s.text(kit, name, f, row.x + 10.0, text(i, f), 0.0, row.w - 20.0, false, if *name == table.name { MINT } else { WHITE })?;
            }
            return bar(s);
        }
        // each number stands in the middle of its column
        let right = b.x + b.w - 12.0;
        let column = |i: usize| if i == 5 { Rect::new(right - 34.0, 0.0, 34.0, 0.0) } else { Rect::new(right - 34.0 - 30.0 * (5 - i) as f32, 0.0, 30.0, 0.0) };
        let small = font(11.0, 500);
        for (i, name) in ["P", "W", "D", "L", "GD", "Pts"].into_iter().enumerate() {
            self.middle(kit, s, column(i), name, small, b.y + (TABLE_HEAD - kit.line(small)) / 2.0, quiet())?;
        }
        let lines = match &table.lines {
            Some(l) if !l.is_empty() => &l[table.at..(table.at + matches::LINES).min(l.len())],
            none => return self.middle(kit, s, b, if none.is_some() { "مفيش جدول لسه" } else { "جاري التحميل" }, f, line(2), quiet()),
        };
        s.push_clip(kit, b, 16.0)?;
        for (i, l) in lines.iter().enumerate() {
            let y = line(i);
            s.fill(s.snap_rect(Rect::new(b.x, y, b.w, 1.0)), 0.0, white(0.08))?;
            let p = match l {
                matches::Line::Group(name) => {
                    s.text(kit, name, small, b.x + 12.0, text(i, small), 0.0, 200.0, false, SOFT)?;
                    continue;
                }
                matches::Line::Place(p) => p,
            };
            let own = p.id == table.team;
            if own {
                s.fill(s.snap_rect(Rect::new(b.x, y, b.w, TABLE_LINE)), 0.0, Rgba(MINT.0, MINT.1, MINT.2, 0.12))?;
            }
            let bold = Font { tabular: true, ..font(12.5, 700) };
            s.text(kit, &p.rank.to_string(), Font { weight: 600, ..bold }, b.x + 12.0, text(i, bold), 0.0, 22.0, false, if own { MINT } else { quiet() })?;
            self.crest(s, &p.id, b.x + 34.0, y + (TABLE_LINE - CREST) / 2.0, false)?;
            s.text(kit, &p.name, f, b.x + 61.0, text(i, f), 0.0, column(0).x - b.x - 66.0, false, WHITE)?;
            for (n, v) in p.of.iter().enumerate() {
                let (font, c) = if n == 5 { (bold, if own { MINT } else { WHITE }) } else { (Font { tabular: true, ..f }, SOFT) };
                self.middle(kit, s, column(n), v, font, text(i, font), c)?;
            }
        }
        s.pop();
        bar(s)
    }

    /// Words in the middle of the island on the screen's side.
    fn middle(&self, kit: &Kit, s: &Surface, r: Rect, t: &str, font: Font, y: f32, c: Rgba) -> Result<()> {
        self.to_right(kit, s, t, font, r.x + (r.w + kit.measure(t, font)) / 2.0, y, 0.0, c)
    }

    /// Closed on the screen's side: the time, the day, the weather, the computer and the next prayer.
    fn side_idle(&self, kit: &Kit, s: &Surface, r: Rect, f: &Facts) -> Result<()> {
        let (big, small) = (Font { size: 12.0, ..TIME }, font(10.0, 400));
        let pair = 29.8;
        let v = &f.side;
        let sky = v.sky.zip(f.temp.as_ref());
        let rows = 45.8 + sky.map_or(0.0, |_| 39.0) + v.load.map_or(0.0, |_| 2.0 * (pair + 6.0)) + v.next.as_ref().map_or(0.0, |_| pair + 6.0);
        let mut y = r.y + (r.h - rows) / 2.0;
        self.middle(kit, s, r, f.time.split(' ').next().unwrap_or(""), big, y, WHITE)?;
        self.middle(kit, s, r, &v.day, small, y + 22.0, SOFT)?;
        s.fill(s.snap_rect(Rect::new(r.x + 13.0, y + 42.8, 18.0, 1.0)), 0.0, white(0.16))?;
        y += 51.8;
        if let Some((icon, temp)) = sky {
            s.icon(kit, icon, Rect::new(r.x + 14.0, y, 16.0, 16.0), S, YELLOW)?;
            self.middle(kit, s, r, temp, big, y + 17.0, WHITE)?;
            y += 39.0;
        }
        let pct = |v: f32| format!("{}%", (v * 100.0).round());
        let load = v.load.map(|(c, m)| [("CPU", pct(c), SOFT), ("RAM", pct(m), SOFT)]);
        let next = v.next.as_ref().map(|(n, l)| (n.as_str(), l.clone(), GOLD));
        for (name, value, c) in load.into_iter().flatten().chain(next) {
            self.middle(kit, s, r, name, small, y, c)?;
            self.middle(kit, s, r, &value, big, y + 13.8, WHITE)?;
            y += pair + 6.0;
        }
        Ok(())
    }

    fn side_compact(&mut self, kit: &Kit, s: &Surface, r: Rect, fr: &Frame, f: &Facts) -> Result<()> {
        let mid = r.y + r.h / 2.0;
        if let Some(t) = f.rec {
            let font = Font { size: 11.5, ..TIME };
            s.fill(Rect::new(r.x + r.w / 2.0 - 4.5, r.y + 22.0, 9.0, 9.0), 4.5, ALARM)?;
            self.middle(kit, s, r, &fmt(t as f32), font, mid - 12.0 - kit.line(font) / 2.0, WHITE)?;
            return stop_look(s, stop_button(r, true));
        }
        if f.timer.notch {
            let c = phase_color(f.timer.phase);
            s.icon(kit, CLOCK, Rect::new(r.x + 15.0, mid - 26.0, 18.0, 18.0), S, c)?;
            return self.middle(kit, s, r, &fmt(f.timer.left.ceil()), Font { size: 11.5, ..TIME }, mid + 10.0, c);
        }
        if let Some(m) = f.matches.as_ref().filter(|m| m.live()).map(|m| &m.big) {
            let (big, small) = (Font { size: 13.0, ..TIME }, Font { size: 11.0, ..TIME });
            let x = r.x + (r.w - CREST) / 2.0;
            self.crest(s, &m.sides[0].id, x, mid - 47.0, false)?;
            self.middle(kit, s, r, &score(m), big, mid - 19.0 - kit.line(big) / 2.0 + 4.0, WHITE)?;
            self.crest(s, &m.sides[1].id, x, mid - 2.0, false)?;
            return self.middle(kit, s, r, &m.clock, small, mid + 26.0, MINT);
        }
        if let Some(v) = f.ai_shown() {
            let (_, c, ink) = ai_look(v);
            spark(kit, s, r.x + r.w / 2.0, mid - 14.0, v, c)?;
            return if v.state == ai::State::Waiting { Ok(()) } else { self.middle(kit, s, r, &fmt(v.secs as f32), Font { size: 11.5, ..TIME }, mid + 6.0, ink) };
        }
        closed::dot(s, r.x + r.w / 2.0, r.y + r.h - 13.0, f.dot)?;
        if f.radio.on() && !f.playing {
            s.icon(kit, RADIO_ICON, Rect::new(r.x + 13.0, mid - 29.0, 18.0, 18.0), S, MINT)?;
            let (x, y) = side_eq(r);
            return match fr.wave {
                Some(_) => Ok(()),
                None => self.eq(s, x, y, SMALL, None, 4),
            };
        }
        let a = s.snap_rect(Rect::new(r.x + 12.0, mid - 20.5, 20.0, 20.0));
        if !self.art.small.px.is_empty() {
            let [_, small, ..] = self.arts(s, fr.compact != Layer::IN)?;
            s.ring(kit, a.inset(-0.5), 6.5, a, 6.0, white(0.15))?;
            s.image_rounded(&small, a, 6.0)?;
        }
        let (x, y) = side_eq(r);
        match (fr.wave, f.playing) {
            (None, true) => Ok(()),
            (t, p) => self.eq(s, x, y, SMALL, t.filter(|_| p), 4),
        }
    }

    /// An alert on the screen's side: its icon, how much of it there is, and its value.
    fn side_toast(&self, kit: &Kit, s: &Surface, r: Rect, f: &Facts) -> Result<()> {
        let (t, face) = (&f.toast, Font { size: 11.0, ..TIME });
        let bar = matches!(t.note, Note::Volume | Note::Bright | Note::Charging | Note::Battery | Note::Low);
        let value = if t.note == Note::Done { "انتهى" } else { &t.value };
        let mut y = r.y + (r.h - 39.4 - if bar { 92.0 } else { 0.0 }) / 2.0;
        let b = Rect::new(r.x + 13.5, y, 17.0, 17.0);
        let (icon, tint, _) = note_look(f);
        match t.note {
            Note::Color => s.fill(s.snap_rect(b), 5.0, t.color.unwrap_or(WHITE))?,
            Note::App | Note::Shot if self.pic.is_some() && !t.plain => s.image_rounded(&s.bitmap(self.pic.as_ref().unwrap())?, s.snap_rect(b.inset(-4.0)), 6.0)?,
            Note::App | Note::Shot | Note::Hot => s.icon(kit, BELL, b, S, t.color.unwrap_or(WHITE))?,
            _ => s.icon(kit, icon, b, S, tint)?,
        }
        y += 25.0;
        if bar {
            let b = s.snap_rect(Rect::new(r.x + 19.0, y, 6.0, 84.0));
            s.fill(b, 3.0, white(0.18))?;
            let h = b.h * t.level.clamp(0.0, 1.0);
            s.fill(s.snap_rect(Rect { y: b.y + b.h - h, h, ..b }), 3.0, match t.note { Note::Charging => GREEN, Note::Low => ALARM, _ => WHITE })?;
            y += 92.0;
        }
        s.push_box(r);
        let done = self.middle(kit, s, r, value, face, y, WHITE);
        s.pop_box();
        done
    }

    fn open(&mut self, kit: &Kit, s: &Surface, r: Rect, fr: &Frame, f: &Facts, t: &Touch) -> Result<()> {
        let p = Places::new(kit, r, f, &fr.tabs);
        let shape = f.shape;
        let content = shape.content(r, f.tab);
        // the artwork behind everything, when it is the card (m2)
        if shape == Shape::Artwork {
            let [big, ..] = self.arts(s, fr.open != Layer::IN)?;
            s.image_rounded(&big, s.snap_rect(content), fr.r.min(34.0))?;
            theme::raw(|| s.fill(s.snap_rect(content), fr.r.min(34.0), black(0.55)))?;
        }
        // (3.6.62) the coordinated ground every element stands on: a header
        // strip behind the tabs/clock and a body panel behind the tab's
        // content, both in the theme's own colours. The photo/effect/glass
        // still shows around them and through their translucency, but no
        // widget is left reading straight off a busy background.
        let pal = theme::palette();
        let inset = if shape == Shape::Capsule { 22.0 } else { 8.0 };
        let header = Rect::new(content.x + inset, 6.0, content.w - inset * 2.0, 40.0);
        theme::raw(|| s.fill(s.snap_rect(header), 18.0, pal.panel.alpha(pal.panel.3 * 0.82)))?;
        theme::raw(|| s.ring(kit, header, 18.0, header.inset(1.0), 17.0, pal.border.alpha(0.55)))?;
        let body = Rect::new(content.x + inset, 50.0, content.w - inset * 2.0, (content.h - 58.0).max(0.0));
        let body_a = if shape == Shape::Artwork { pal.panel.3 * 0.78 } else { pal.panel.3 };
        theme::raw(|| s.fill(s.snap_rect(body), 24.0, pal.panel.alpha(body_a)))?;
        theme::raw(|| s.ring(kit, body, 24.0, body.inset(1.0), 23.0, pal.border.alpha(0.60)))?;
        // (3.6.63) the paid figure stands over the body panel too, softened, or
        // the panel buries him and the theme loses its player; the words and
        // cards still draw after him, on the panel beneath
        if let (Some((_, px, true)), Some(b)) = (&self.photo, &self.photo_bmp) {
            let aspect = px.w as f32 / px.h.max(1) as f32;
            let bob = (self.motion_t * 0.9).sin();
            let mut fig = theme::photo_figure(r, aspect);
            fig = Rect::new(fig.x, fig.y + fig.h * 0.06 - bob * 1.5, fig.w, fig.h * 0.94);
            s.image_in_alpha(b, fig, body, 24.0, 0.50 + 0.06 * bob)?;
        }
        // the tab chrome: a pill row, a side rail, a bottom dock, or quiet words
        let seg = s.snap_rect(p.seg);
        let live = theme::now().filter(|t| t.live.is_some());
        if shape != Shape::Quiet {
            let rad = if shape == Shape::Rail { 20.0 } else { 14.0 };
            theme::raw(|| s.fill(seg, rad, pal.panel_strong))?;
            theme::raw(|| s.ring(kit, seg, rad, seg.inset(0.5), rad - 0.5, pal.border))?;
        } else {
            // a hairline under the words, on the header strip
            theme::raw(|| s.fill(Rect::new(content.x + 16.0, 47.0, content.w - 32.0, 1.0), 0.5, pal.border))?;
        }
        if live.is_some() && !matches!(shape, Shape::Rail | Shape::Dock) {
            let x = if f.temp.is_some() { p.temp.unwrap_or(p.clock) } else { p.clock } - 11.0;
            theme::raw(|| s.fill(s.snap_rect(Rect::new(x, 14.0, p.gear.x + p.gear.w + 3.0 - x, 28.0)), 14.0, pal.panel_strong))?;
        }
        if matches!(shape, Shape::Rail | Shape::Dock) {
            // the open tab's light box sits in the rail/dock itself
            let th = s.snap_rect(p.tabs[f.tab].inset(2.0));
            s.shadow(kit, th, 11.0, false, Shadow { y: 2.0, blur: 8.0, spread: 0.0, color: black(0.25) })?;
            s.fill(th, 11.0, white(0.92))?;
        } else if shape != Shape::Quiet {
            // it slides (a transform), so it is not on whole pixels itself
            let th = s.snap_rect(Rect::new(p.seg.x, 13.0, fr.thumb.1, 30.0));
            let th = Rect { x: th.x + fr.thumb.0, ..th };
            s.shadow(kit, th, 11.0, false, Shadow { y: 2.0, blur: 8.0, spread: 0.0, color: black(0.25) })?;
            s.fill(th, 11.0, white(0.92))?;
        }
        for (i, icon) in [NOTE, MOON, CLOCK, SPEAKER, PULSE, PAGE, CLIP, BALL, BELL, RADIO_ICON, APPS_ICON, PRO_ICON, TOOLS_ICON].into_iter().enumerate().filter(|(i, _)| p.tabs[*i].w > 0.0) {
            let b = p.tabs[i];
            let l = fr.tabs[i];
            let c = SOFT.mix(WHITE, t.hover[Target::Tab(i).index()] * (1.0 - l.ink)).mix(INK, l.ink);
            if shape == Shape::Quiet {
                // the name alone, centred in its place; the open one underlined
                let fnt = quiet_font(i == f.tab);
                let w = kit.measure(TAB_NAMES[i], fnt);
                self.to_right(kit, s, TAB_NAMES[i], fnt, b.x + (b.w + w) / 2.0, 28.0 - kit.line(fnt) / 2.0, 0.0, if i == f.tab { WHITE } else { c })?;
                if i == f.tab {
                    s.fill(Rect::new(b.x + 7.0, 43.0, b.w - 14.0, 2.0), 1.0, MINT)?;
                }
                continue;
            }
            if matches!(shape, Shape::Rail | Shape::Dock) {
                s.icon(kit, icon, Rect::new(b.x + (b.w - 16.0) / 2.0, b.y + (b.h - 16.0) / 2.0, 16.0, 16.0), S, c)?;
                continue;
            }
            let x = b.x + if i == f.tab { 11.0 } else { tab_pad(f) };
            s.icon(kit, icon, Rect::new(x, 20.0, 16.0, 16.0), S, c)?;
            if l.name > 0.0 && l.room > 0.0 {
                let fnt = tab_font(i == f.tab);
                let room = l.room.min(if shape == Shape::Narrow { 46.0 } else { 90.0 }).min(kit.measure(TAB_NAMES[i], fnt));
                let (x, h) = (x + 16.0 + l.gap, kit.line(fnt));
                s.push_box(Rect::new(x, 28.0 - h / 2.0, room + 0.5, h));
                self.to_right(kit, s, TAB_NAMES[i], fnt, x + room, 28.0 - h / 2.0, 0.0, c.alpha(l.name))?;
                s.pop_box();
            }
        }
        let f13 = font(13.0, 600);
        if let Some((d, x)) = f.temp.as_ref().zip(p.temp) {
            s.text(kit, d, f13, x, 28.0 - kit.line(f13) / 2.0, 0.0, 1000.0, false, WHITE)?;
        }
        if p.time_len > 0 {
            s.text(kit, &f.time[..p.time_len], TIME, p.clock, 20.3, 15.4, 1000.0, false, WHITE)?;
        }
        let g = t.hover[Target::Settings.index()];
        theme::raw(|| s.fill(p.gear, 13.0, pal.chip.alpha(0.62 + 0.38 * g)))?;
        let (gx, gy) = p.gear.center();
        s.transform(&Matrix3x2::rotation_around(60f32.to_radians() * fr.gear, Vector2 { X: gx, Y: gy }));
        s.icon(kit, GEAR, Rect::new(p.gear.x + 5.5, p.gear.y + 5.5, 15.0, 15.0), S, DIM.mix(WHITE, g))?;
        s.transform(&Matrix3x2::identity());
        let g = t.hover[Target::Keep.index()];
        if f.kept {
            s.fill(p.keep, 13.0, MINT.alpha(0.30 + 0.10 * g))?;
        } else {
            theme::raw(|| s.fill(p.keep, 13.0, pal.chip.alpha(0.62 + 0.38 * g)))?;
        }
        s.icon(kit, PIN, Rect::new(p.keep.x + 5.5, p.keep.y + 5.5, 15.0, 15.0), S, if f.kept { MINT } else { DIM.mix(WHITE, g) })?;
        // the split card's hairline: information on one side, controls on the other
        if shape == Shape::Split {
            let x = content.x + 176.0;
            s.fill(Rect::new(content.x + 16.0, 54.0, x - content.x - 24.0, content.h - 70.0), 16.0, white(0.05))?;
            s.fill(Rect::new(x, 62.0, 1.0, content.h - 86.0), 0.5, white(0.16))?;
        }

        if fr.view == 1.0 {
            return self.tab(kit, s, content, &p, fr, f, t);
        }
        // the tab arrives: @keyframes viewin
        let (cx, cy) = (r.x + r.w / 2.0, 54.0 + (r.h - 70.0) / 2.0);
        let k = 0.98 + 0.02 * fr.view;
        s.push_opacity(Rect::new(0.0, 0.0, WIN_W, WIN_H), fr.view);
        let m = about(cx, cy, k, k);
        s.transform(&Matrix3x2 { M32: m.M32 + 8.0 * (1.0 - fr.view), ..m });
        let done = self.tab(kit, s, content, &p, fr, f, t);
        s.transform(&Matrix3x2::identity());
        s.pop();
        done
    }

    #[allow(clippy::too_many_arguments)]
    fn tab(&mut self, kit: &Kit, s: &Surface, r: Rect, p: &Places, fr: &Frame, f: &Facts, t: &Touch) -> Result<()> {
        if f.tab == MATCHES {
            return f.matches.as_ref().map_or(Ok(()), |v| if let Some(g) = &v.game { self.game(kit, s, r, v, g, t) } else if let Some(t_) = &v.table { self.standings(kit, s, r, v, t_, t) } else { self.matches(kit, s, r, v, t) });
        }
        if f.tab == 1 {
            return self.prayer(kit, s, r, p, f);
        }
        if f.tab == 2 {
            return self.timer(kit, s, r, p, &f.timer, (f.lists.typing, f.lists.caret), t);
        }
        if f.tab == 3 {
            return self.sound(kit, s, r, f, t);
        }
        if f.tab == ALERTS {
            return f.inbox.as_ref().map_or(Ok(()), |v| self.inbox(kit, s, r, v, t));
        }
        if f.tab == RADIO {
            return self.radio(kit, s, r, &f.radio, t, f.kept, fr.wave);
        }
        if f.tab == APPS {
            return self.apps_tab(kit, s, r, &f.apps, t);
        }
        if f.tab == PRO {
            return self.pro(kit, s, r, &f.pro, t);
        }
        if f.tab == TOOLS {
            return self.tools(kit, s, r, f, t);
        }
        if f.tab >= 5 {
            return self.lists(kit, s, r, f.tab == 6, &f.lists, t);
        }
        if f.tab == 4 {
            return self.system(kit, s, r, &f.sys, t, fr.wave.is_some());
        }
        if !f.has {
            return self.empty(kit, s, r);
        }
        // the cover and its glow (m2: the cover already fills the card behind everything)
        let [big, _, glow, _] = self.arts(s, fr.open != Layer::IN)?;
        if f.shape != Shape::Artwork {
        let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
        let (ax, ay) = p.art.center();
        let gs = mix(0.8, 0.92, fr.art);
        let side = (132.0 + 2.0 * GLOW_M as f32) * gs;
        s.image(&glow, Rect::new(ax - side / 2.0, ay + mix(4.0, 8.0, fr.art) - side / 2.0, side, side), mix(0.35, 0.65, fr.art_glow));
        let k = mix(0.88, 1.0, fr.art);
        s.transform(&about(ax, ay, k, k));
        let a = s.snap_rect(p.art);
        s.ring(kit, a.inset(-0.5), 18.5, a, 18.0, white(0.16))?;
        s.image_rounded(&big, a, 18.0)?;
        s.transform(&Matrix3x2::identity());
        }

        // the song
        let (bx, top) = p.title;
        s.text(kit, &f.title, TITLE, bx, top, 20.0, p.text_w, false, WHITE)?;
        s.text(kit, f.oops.unwrap_or(&f.artist), font(12.5, 400), bx, top + 22.0, 16.875, p.text_w, false, if f.oops.is_some() { Rgba(255.0, 69.0, 58.0, 1.0) } else { SOFT })?;
        if fr.wave.is_some() || !f.playing {
            self.eq(s, p.eq.0, p.eq.1, BIG, fr.wave.filter(|_| f.playing), 5)?;
        }
        if let Some(b) = p.pip {
            let h = t.hover[Target::PopOut.index()];
            s.fill(s.snap_rect(b), 15.0, FILL_1)?;
            s.icon(kit, POPOUT, b.inset(6.5), S, SOFT.mix(WHITE, h))?;
        }
        if let Some(l) = &f.lyric {
            s.text(kit, l, LYRIC, bx, p.lyric_y, 0.0, p.bar.w + 88.0, false, MINT)?;
        }

        // the bar
        if f.dur > 0.0 {
            let (y, b) = (p.progress, p.bar);
            let ty = y + 9.0 - kit.line(DIGITS) / 2.0;
            s.text(kit, &fmt(f.pos), DIGITS, bx, ty, 0.0, 1000.0, false, DIM)?;
            let left = format!("-{}", fmt(f.dur - f.pos));
            s.text(kit, &left, DIGITS, b.x + b.w + 44.0 - kit.measure(&left, DIGITS), ty, 0.0, 1000.0, false, DIM)?;
            slider(kit, s, (b.x, y + 9.0, b.w), f.pos / f.dur, t.hover[Target::Seek.index()])?;
        }

        // the buttons
        for (i, target) in [Target::Prev, Target::Toggle, Target::Next].into_iter().enumerate() {
            let b = p.ctl[i];
            let (x, y) = b.center();
            let k = 1.0 - 0.14 * t.press[target.index()];
            let h = t.hover[target.index()];
            s.transform(&about(x, y, k, k));
            let box_ = s.snap_rect(b);
            let live = theme::now().filter(|t| t.live.is_some());
            if let Some(v) = live.as_ref().filter(|_| i == 1) {
                s.shadow(kit, box_, 22.0, false, Shadow { y: 0.0, blur: 16.0, spread: 1.0, color: v.glow.alpha(0.7) })?;
                s.fill(box_, 22.0, v.play[0].mix(WHITE, 0.25 * h))?;
                s.icon(kit, if f.playing { PAUSE } else { PLAY }, b.inset(11.0), None, v.play[1])?;
            } else if i == 1 && f.shape == Shape::Quiet {
                s.ring(kit, box_, 22.0, box_.inset(1.0), 21.0, white(0.35))?;
                s.icon(kit, if f.playing { PAUSE } else { PLAY }, b.inset(11.0), None, WHITE)?;
            } else if i == 1 {
                s.shadow(kit, box_, 22.0, false, Shadow { y: 4.0, blur: 14.0, spread: 0.0, color: black(0.25) })?;
                // :hover keeps style.css's own rule (a fainter white fill) over the mint
                s.fill(box_, 22.0, MINT.mix(white(0.20), h))?;
                s.push_clip(kit, box_, 22.0)?;
                s.ring(kit, box_.inset(-4.0), 26.0, Rect::new(box_.x, box_.y + 0.5, box_.w, box_.h), 22.0, white(0.3))?;
                s.pop();
                s.icon(kit, if f.playing { PAUSE } else { PLAY }, b.inset(11.0), None, PLAY_INK)?;
            } else {
                if live.is_some() {
                    s.fill(box_, 18.0, black(0.55))?;
                }
                s.fill(box_, 18.0, FILL_1.alpha(h))?;
                s.icon(kit, if i == 0 { PREV } else { NEXT }, b.inset(8.0), None, WHITE)?;
            }
            s.transform(&Matrix3x2::identity());
        }
        Ok(())
    }

    /// Text whose right end is at `right`, whichever way it reads.
    #[allow(clippy::too_many_arguments)]
    fn to_right(&self, kit: &Kit, s: &Surface, t: &str, f: Font, right: f32, y: f32, line: f32, c: Rgba) -> Result<()> {
        let x = right - if rtl(t) { 1000.0 } else { kit.measure(t, f) };
        s.text(kit, t, f, x, y, line, 1000.0, false, c)
    }

    /// Text whose left end is at `x`, whichever way it reads: an Arabic label drawn where a
    /// Latin one stood would otherwise land a thousand pixels to the right (rtl text is
    /// right-aligned inside its box).
    #[allow(clippy::too_many_arguments)]
    fn text_left(&self, kit: &Kit, s: &Surface, t: &str, f: Font, x: f32, y: f32, line: f32, c: Rgba) -> Result<()> {
        self.to_right(kit, s, t, f, x + kit.measure(t, f), y, line, c)
    }

    /// The Qur'an radio (3.6.57, Ahmed's reference): the station card — artwork tile,
    /// name and where it stands, a waveform while it plays, transport, volume, the
    /// «مغلق» keep-open chip and the «الإذاعات» tile — over his favourite stations
    /// (3.6.58), right-aligned as Arabic reads. A favourite is a press; the playing
    /// one pressed again stops.
    #[allow(clippy::too_many_arguments)]
    fn radio(&self, kit: &Kit, s: &Surface, r: Rect, v: &radio_tab::View, t: &Touch, kept: bool, wave: Option<f32>) -> Result<()> {
        let (left, right) = (r.x + 16.0, r.x + r.w - 16.0);
        let card = radio_card(left);
        panel(kit, s, card, 20.0)?;
        if !v.enabled || v.stations.is_empty() {
            return self.middle(kit, s, card, "الراديو مقفول من الإعدادات", font(13.5, 600), card.y + card.h / 2.0 - kit.line(font(13.5, 600)) / 2.0, SOFT);
        }
        let on = v.on();
        // the artwork: a mosque at night, drawn here — no borrowed picture, no fake logo
        mosque_tile(kit, s, radio_art(left))?;
        // «الإذاعات»: the stations in a panel beside the island, not a far window
        let ob = radio_open(left);
        let oh = t.hover[Target::RadioOpen.index()];
        s.fill(s.snap_rect(ob), 16.0, MINT.alpha(0.20 + 0.14 * oh))?;
        s.ring(kit, ob, 16.0, ob.inset(1.0), 15.0, MINT.alpha(0.55))?;
        s.icon(kit, RADIO_ICON, Rect::new(ob.x + 13.0, ob.y + 8.0, 28.0, 28.0), S, MINT)?;
        let of = font(11.5, 700);
        self.to_right(kit, s, "الإذاعات", of, ob.x + (ob.w + kit.measure("الإذاعات", of)) / 2.0, ob.y + 40.0, 0.0, WHITE)?;
        // the station and where it stands, from the right
        let name_f = font(15.5, 700);
        let room = ob.x - 12.0 - (left + 88.0);
        if let Some(st) = v.station() {
            let name = kit.cut(&st.name, name_f, room, 1);
            self.to_right(kit, s, &name, name_f, ob.x - 12.0, 54.0, 0.0, WHITE)?;
        }
        let (said, c) = if let Some(e) = &v.error {
            (e.clone(), RED)
        } else if v.connecting {
            ("بيتصل بالمحطة…".to_string(), GOLD)
        } else if v.playing.is_some() {
            let group = v.station().map(|st| st.group.clone()).unwrap_or_default();
            (if group.is_empty() { "شغالة دلوقتي".to_string() } else { format!("{group} · شغالة دلوقتي") }, MINT)
        } else {
            let group = v.station().map(|st| st.group.clone()).unwrap_or_default();
            (if group.is_empty() { "اختار محطة واضغط تشغيل".to_string() } else { format!("{group} · اختار واضغط تشغيل") }, SOFT)
        };
        let said = kit.cut(&said, font(12.0, 500), room, 1);
        self.to_right(kit, s, &said, font(12.0, 500), ob.x - 12.0, 54.0 + kit.line(name_f) + 1.0, 0.0, c)?;
        // the waveform: dancing while it plays, quiet bars while it waits
        radio_bars(s, radio_wave(left), wave.filter(|_| on), if on { MINT } else { DIM.alpha(0.5) });
        // «مغلق»: the island stays open, the same keep-open as the pin in the top row
        let lb = radio_lock(left);
        let lh = t.hover[Target::RadioLock.index()];
        s.fill(s.snap_rect(lb), 11.0, if kept { MINT.alpha(0.24 + 0.08 * lh) } else { FILL_1.alpha(0.7 + 0.3 * lh) })?;
        s.ring(kit, lb, 11.0, lb.inset(1.0), 10.0, if kept { MINT.alpha(0.6) } else { white(0.14) })?;
        s.icon(kit, LOCK, Rect::new(lb.x + 8.0, lb.y + 4.0, 14.0, 14.0), S, if kept { MINT } else { SOFT })?;
        let lf = font(12.0, 700);
        self.to_right(kit, s, "مغلق", lf, lb.x + lb.w - 10.0, lb.y + (lb.h - kit.line(lf)) / 2.0, 0.0, if kept { MINT } else { SOFT })?;
        // transport: the station before, play/stop, the station after
        for (b, icon, target) in [(radio_prev(left), PREV, Target::RadioPrev), (radio_next(left), NEXT, Target::RadioNext)] {
            let h = t.hover[target.index()];
            s.fill(s.snap_rect(b), 14.0, FILL_1.alpha(0.6 + 0.4 * h))?;
            s.icon(kit, icon, b.inset(7.0), None, WHITE)?;
        }
        let b = radio_play(left);
        let h = t.hover[Target::RadioPlay.index()];
        s.shadow(kit, b, 17.0, false, Shadow { y: 4.0, blur: 14.0, spread: 0.0, color: black(0.25) })?;
        s.fill(b, 17.0, if on { MINT.mix(white(0.20), h) } else { MINT.alpha(0.22 + 0.14 * h) })?;
        s.icon(kit, if on { PAUSE } else { PLAY }, b.inset(9.0), None, if on { PLAY_INK } else { MINT })?;
        // the volume: its speaker, then the line (the volume only, never the stream)
        let (vx, vy, vw) = radio_vol(left);
        s.icon(kit, if v.volume <= 0.0 { SPEAKER_MUTE } else if v.volume < 0.5 { SPEAKER_LOW } else { SPEAKER }, Rect::new(vx - 24.0, vy - 8.0, 16.0, 16.0), S, SOFT)?;
        slider(kit, s, (vx, vy, vw), v.volume, t.hover[Target::RadioVol.index()])?;
        // a live chip while it plays, where the reference says «مباشر»
        if on {
            let f = font(11.5, 700);
            let w = kit.measure("مباشر", f) + 30.0;
            let chip = Rect::new(right - 12.0 - w, 122.0, w, 22.0);
            s.fill(s.snap_rect(chip), 11.0, MINT.alpha(0.18))?;
            s.fill(Rect::new(chip.x + chip.w - 18.0, chip.y + 8.0, 6.0, 6.0), 3.0, MINT)?;
            self.to_right(kit, s, "مباشر", f, chip.x + chip.w - 28.0, chip.y + (chip.h - kit.line(f)) / 2.0, 0.0, MINT)?;
        }
        // (3.6.58) under the player: his favourites for one-tap playing, not the
        // station list again — «ما أنا بدوس المحطات وبيجي كل حاجة»
        let favs = v.favourite_stations();
        let hf = font(12.5, 700);
        s.icon(kit, HEART, Rect::new(right - 18.0, RADIO_TOP + 4.0, 16.0, 16.0), None, RED)?;
        self.to_right(kit, s, "المفضلة", hf, right - 26.0, RADIO_TOP + 4.0 + (16.0 - kit.line(hf)) / 2.0, 0.0, WHITE)?;
        let hint = if favs.len() > RADIO_FAVS {
            format!("{} محطة · مرّر للمزيد", favs.len())
        } else if favs.is_empty() {
            "دوسة واحدة تشغّلها".to_string()
        } else {
            format!("{} محطة · دوسة واحدة تشغّلها", favs.len())
        };
        self.text_left(kit, s, &hint, font(11.5, 500), left + 2.0, RADIO_TOP + 4.0 + (16.0 - kit.line(font(11.5, 500))) / 2.0, 0.0, SOFT)?;
        if favs.is_empty() {
            let b = radio_fav_empty(left);
            let h = t.hover[Target::RadioOpen.index()];
            s.fill(s.snap_rect(b), 16.0, FILL_1.alpha(0.45 + 0.35 * h))?;
            s.ring(kit, b, 16.0, b.inset(1.0), 15.0, MINT.alpha(0.35 + 0.3 * h))?;
            let f1 = font(13.5, 700);
            self.middle(kit, s, b, "لسه مفيش محطات مفضلة", f1, b.y + 12.0, WHITE)?;
            let f2 = font(12.0, 500);
            self.middle(kit, s, b, "دوس هنا وعلّم قلب أي محطة في نافذة الإذاعات، وهتظهر هنا", f2, b.y + 12.0 + kit.line(f1) + 3.0, SOFT)
        } else {
            for i in 0..RADIO_FAVS {
                let Some(n) = favs.get(v.at + i).copied() else { break };
                let st = &v.stations[n];
                let b = radio_fav(left, i);
                let hover = t.hover[Target::RadioFav(i).index()];
                let picked = n == v.picked;
                let playing = v.playing == Some(n) && v.error.is_none();
                s.fill(s.snap_rect(b), 15.0, if picked { MINT.alpha(0.18 + 0.10 * hover) } else { FILL_1.alpha(0.55 + 0.45 * hover) })?;
                if picked {
                    s.ring(kit, b, 15.0, b.inset(1.0), 14.0, MINT.alpha(0.55))?;
                }
                if playing {
                    self.eq(s, b.x + 12.0, b.y + (b.h - 13.0) / 2.0, SMALL, wave, 5)?;
                } else {
                    s.icon(kit, HEART, Rect::new(b.x + 10.0, b.y + (b.h - 14.0) / 2.0, 14.0, 14.0), None, RED.alpha(0.9))?;
                }
                let f = font(12.5, if picked { 700 } else { 600 });
                let name = kit.cut(&st.name, f, b.w - 40.0, 1);
                self.to_right(kit, s, &name, f, b.x + b.w - 12.0, b.y + (b.h - kit.line(f)) / 2.0, 0.0, if playing { MINT } else if picked { WHITE } else { SOFT })?;
            }
            let over = (favs.len() as f32 - RADIO_FAVS as f32).max(0.0) * 34.0 / 3.0;
            scrollbar(s, Rect::new(left - 8.0, RADIO_TOP + 30.0, 8.0, 64.0), over, v.at as f32 * 34.0 / 3.0)
        }
    }

    /// One app's icon, decoded once; a letter in a mint box when it has none.
    fn app_icon(&mut self, kit: &Kit, s: &Surface, a: &apps_tab::App, b: Rect) -> Result<()> {
        if !self.apps.contains_key(&a.id) && !a.icon.is_empty() {
            let raw = a.icon.split(',').nth(1).unwrap_or_default();
            let px = kit.decode_square(&crate::song::unbase64(raw), 72).unwrap_or_default();
            self.apps.insert(a.id.clone(), px);
        }
        match self.apps.get(&a.id).filter(|p| !p.px.is_empty()) {
            Some(p) => s.image_rounded(&s.bitmap(p)?, s.snap_rect(b), b.w * 0.24),
            None => {
                s.fill(s.snap_rect(b), b.w * 0.24, MINT.alpha(0.18))?;
                let f = font(b.w * 0.44, 700);
                let letter: String = a.name.chars().take(1).collect();
                self.to_right(kit, s, &letter, f, b.x + (b.w + kit.measure(&letter, f)) / 2.0, b.y + (b.h - kit.line(f)) / 2.0, 0.0, MINT)
            }
        }
    }

    /// The pinned apps: press to open or bring forward, right-press for a fresh one,
    /// «إضافة» picks from everything installed, «تعديل» puts a cross on every tile.
    fn apps_tab(&mut self, kit: &Kit, s: &Surface, r: Rect, v: &apps_tab::View, t: &Touch) -> Result<()> {
        let (left, right) = (r.x + 16.0, r.x + r.w - 16.0);
        if v.picker {
            let all = Rect::new(left, 54.0, right - left, 190.0);
            s.shadow(kit, all, 16.0, false, Shadow { y: 10.0, blur: 26.0, spread: 0.0, color: black(0.35) })?;
            theme::raw(|| s.fill(s.snap_rect(all), 16.0, theme::tone().unwrap_or(Rgba(24.0, 28.0, 30.0, 0.985))))?;
            s.ring(kit, all, 16.0, all.inset(1.0), 15.0, white(0.12))?;
            let box_ = apps_search(left);
            s.fill(s.snap_rect(box_), 10.0, white(0.08))?;
            let (said, c) = if v.query.is_empty() { ("ابحث عن تطبيق…", DIM) } else { (v.query.as_str(), WHITE) };
            let f = font(13.0, 500);
            self.to_right(kit, s, said, f, box_.x + box_.w - 12.0, box_.y + (box_.h - kit.line(f)) / 2.0, 0.0, c)?;
            let rows = v.filtered();
            if rows.is_empty() {
                let f = font(12.5, 500);
                self.to_right(kit, s, if v.ready { "مفيش تطبيق بالاسم ده" } else { "لسه بنجمع تطبيقاتك…" }, f, left + (right - left + kit.measure("مفيش تطبيق بالاسم ده", f)) / 2.0, 150.0, 0.0, DIM)?;
            }
            for i in 0..apps_tab::PICK_ROWS {
                let Some(a) = rows.get(v.at + i) else { break };
                let b = apps_pick_row(left, i);
                let hover = t.hover[Target::AppsPick(v.at + i).index()];
                if hover > 0.0 {
                    s.fill(s.snap_rect(b), 7.0, FILL_1.alpha(hover))?;
                }
                self.app_icon(kit, s, a, Rect::new(b.x + 4.0, b.y + 2.0, 16.0, 16.0))?;
                let f = font(12.5, 500);
                let name = kit.cut(&a.name, f, 380.0, 1);
                s.text(kit, &name, f, b.x + 28.0, b.y + (20.0 - kit.line(f)) / 2.0, 0.0, 380.0, false, WHITE)?;
                let mark = if v.is_pinned(&a.id) { "✓ مثبت" } else { "+ ثبّت" };
                self.to_right(kit, s, mark, font(11.5, 600), b.x + b.w - 10.0, b.y + (20.0 - kit.line(font(11.5, 600))) / 2.0, 0.0, if v.is_pinned(&a.id) { MINT } else { SOFT })?;
            }
            let over = (rows.len() as f32 - apps_tab::PICK_ROWS as f32) * 20.0;
            return scrollbar(s, Rect::new(left + 2.0, 104.0, 8.0, apps_tab::PICK_ROWS as f32 * 20.0), over.max(0.0), v.at as f32 * 20.0);
        }
        // the two buttons, and what a press does
        for (b, label, target) in [(apps_add(left), "+ إضافة تطبيق", Target::AppsAdd), (apps_edit(left), if v.editing { "تم" } else { "تعديل" }, Target::AppsEdit)] {
            let h = t.hover[target.index()];
            s.fill(s.snap_rect(b), 14.0, MINT.alpha(if target == Target::AppsEdit && v.editing { 0.30 } else { 0.14 + 0.12 * h }))?;
            let f = font(12.5, 700);
            self.to_right(kit, s, label, f, b.x + (b.w + kit.measure(label, f)) / 2.0, b.y + (b.h - kit.line(f)) / 2.0, 0.0, WHITE)?;
        }
        let hint = font(11.5, 500);
        self.to_right(kit, s, "دوس على التطبيق يفتح أو ييجي قدامك", hint, right, 54.0 + (28.0 - kit.line(hint)) / 2.0, 0.0, DIM)?;
        if v.pinned.is_empty() {
            let f = font(13.0, 500);
            let said = if v.ready { "مفيش تطبيقات مثبتة — دوس «إضافة تطبيق»" } else { "لسه بنجمع تطبيقاتك…" };
            return self.to_right(kit, s, said, f, left + (right - left + kit.measure(said, f)) / 2.0, 150.0, 0.0, DIM);
        }
        for (i, a) in v.pinned.iter().take(apps_tab::SHOWN).enumerate() {
            let b = app_tile(left, i);
            let h = t.hover[Target::AppTile(i).index()];
            if h > 0.0 {
                s.fill(s.snap_rect(b), 16.0, FILL_1.alpha(h))?;
            }
            self.app_icon(kit, s, a, Rect::new(b.x + 19.0, b.y + 6.0, 36.0, 36.0))?;
            if v.is_running(&a.id) {
                s.fill(Rect::new(b.x + b.w / 2.0 - 2.5, b.y + 46.0, 5.0, 5.0), 2.5, MINT)?;
            }
            let f = font(11.5, 500);
            let name = kit.cut(&a.name, f, b.w - 6.0, 1);
            self.to_right(kit, s, &name, f, b.x + (b.w + kit.measure(&name, f)) / 2.0, b.y + 54.0, 0.0, SOFT)?;
            if v.editing {
                let x = Rect::new(b.x + b.w - 20.0, b.y + 2.0, 18.0, 18.0);
                s.fill(s.snap_rect(x), 9.0, RED.alpha(0.9))?;
                s.icon(kit, CROSS, x.inset(4.5), S, white(0.95))?;
            }
        }
        Ok(())
    }

    /// «برو» in the capsule (3.6.57): the account's real state from the service,
    /// and the ways to sign in, activate, or subscribe. No invented status.
    fn pro(&self, kit: &Kit, s: &Surface, r: Rect, v: &pro_tab::View, t: &Touch) -> Result<()> {
        let (left, right) = (r.x + 16.0, r.x + r.w - 16.0);
        let card = Rect::new(left, 54.0, right - left, 128.0);
        panel(kit, s, card, 20.0)?;
        let live = v.entitled == Some(true);
        // the mark: a gold star in a ring while Pro is live, quiet otherwise
        let badge = Rect::new(right - 16.0 - 56.0, 70.0, 56.0, 56.0);
        s.fill(s.snap_rect(badge), 28.0, if live { GOLD.alpha(0.22) } else { FILL_1.alpha(0.8) })?;
        s.ring(kit, badge, 28.0, badge.inset(1.0), 27.0, if live { GOLD.alpha(0.7) } else { white(0.16) })?;
        s.icon(kit, PRO_ICON, badge.inset(14.0), None, if live { GOLD } else { SOFT })?;
        let head = font(19.0, 700);
        self.to_right(kit, s, v.headline(), head, badge.x - 16.0, 72.0, 0.0, if live { GOLD } else { WHITE })?;
        let detail = kit.cut(&v.detail(), font(13.0, 500), badge.x - 16.0 - left - 16.0, 1);
        self.to_right(kit, s, &detail, font(13.0, 500), badge.x - 16.0, 72.0 + kit.line(head) + 4.0, 0.0, SOFT)?;
        // the account line: his email when signed in, honestly empty when not
        let who = if v.signed_in && !v.email.is_empty() {
            v.email.clone()
        } else if v.signed_in {
            "مسجل دخول".to_string()
        } else {
            "مش مسجل دخول".to_string()
        };
        let who = kit.cut(&who, font(12.5, 600), right - left - 32.0, 1);
        self.to_right(kit, s, &who, font(12.5, 600), right - 16.0, 140.0, 0.0, if v.signed_in { MINT } else { DIM })?;
        let note = if live {
            "كل مزايا برو مفتوحة على الجهاز ده"
        } else {
            "الثيمات المدفوعة والمزايا المقفولة بتتفتح بالاشتراك أو كود التفعيل"
        };
        let note = kit.cut(note, font(12.0, 500), right - left - 32.0, 1);
        self.to_right(kit, s, &note, font(12.0, 500), right - 16.0, 160.0, 0.0, DIM)?;
        // the buttons: Settings' Pro section, the accounts site, ask the service again
        for (b, label, target, lit) in [
            (pro_settings(left), if v.signed_in { "افتح قسم برو في الإعدادات" } else { "سجّل دخول من الإعدادات" }, Target::ProSettings, true),
            (pro_site(left), "موقع الحساب والاشتراك", Target::ProSite, false),
            (pro_refresh(left), "تحديث", Target::ProRefresh, false),
        ] {
            let h = t.hover[target.index()];
            s.fill(s.snap_rect(b), 19.0, MINT.alpha(if lit { 0.28 + 0.10 * h } else { 0.12 + 0.10 * h }))?;
            s.ring(kit, b, 19.0, b.inset(1.0), 18.0, MINT.alpha(if lit { 0.65 } else { 0.40 }))?;
            let f = font(12.5, 700);
            let label = kit.cut(label, f, b.w - 20.0, 1);
            self.to_right(kit, s, &label, f, b.x + (b.w + kit.measure(&label, f)) / 2.0, b.y + (b.h - kit.line(f)) / 2.0, 0.0, WHITE)?;
        }
        Ok(())
    }


    /// (3.6.64) «أدوات»: category chips and a grid of tools, or one tool's panel.
    fn tools(&self, kit: &Kit, s: &Surface, r: Rect, f: &Facts, t: &Touch) -> Result<()> {
        let v = &f.tools;
        let (left, right) = (r.x + 16.0, r.x + r.w - 16.0);
        let chip = |s: &Surface, b: Rect, label: &str, lit: bool, hover: f32| -> Result<()> {
            s.fill(s.snap_rect(b), 15.0, MINT.alpha(if lit { 0.30 + 0.08 * hover } else { 0.10 + 0.10 * hover }))?;
            s.ring(kit, b, 15.0, b.inset(1.0), 14.0, MINT.alpha(if lit { 0.65 } else { 0.32 }))?;
            let fnt = font(12.5, 700);
            let label = kit.cut(label, fnt, b.w - 14.0, 1);
            self.to_right(kit, s, &label, fnt, b.x + (b.w + kit.measure(&label, fnt)) / 2.0, b.y + (b.h - kit.line(fnt)) / 2.0, 0.0, WHITE)
        };
        if v.tool == 0 {
            for i in 0..5 {
                chip(s, tool_cat(left, i), tools_tab::CATS[i], i == v.cat, t.hover[Target::ToolCat(i).index()])?;
            }
            for (i, tool) in tools_tab::tools(v.cat).iter().enumerate() {
                let b = tool_tile(left, i);
                let h = t.hover[Target::ToolPick(tool.id).index()];
                panel(kit, s, b, 16.0)?;
                s.fill(s.snap_rect(b), 16.0, MINT.alpha(0.10 * h))?;
                let name = kit.cut(tool.name, font(14.0, 700), b.w - 20.0, 1);
                self.to_right(kit, s, &name, font(14.0, 700), b.x + b.w - 12.0, b.y + 8.0, 0.0, WHITE)?;
                let hint = kit.cut(tool.hint, font(11.0, 500), b.w - 20.0, 1);
                self.to_right(kit, s, &hint, font(11.0, 500), b.x + b.w - 12.0, b.y + 30.0, 0.0, SOFT)?;
            }
            if !v.msg.is_empty() {
                let msg = kit.cut(&v.msg, font(12.0, 600), right - left - 16.0, 1);
                self.to_right(kit, s, &msg, font(12.0, 600), right, 228.0, 0.0, MINT)?;
            }
            return Ok(());
        }
        // one tool's panel: back, title, big words or lines, input, buttons
        chip(s, tool_back(left), "رجوع", false, t.hover[Target::ToolBack.index()])?;
        let title = kit.cut(&v.title, font(16.0, 700), right - left - 96.0, 1);
        self.to_right(kit, s, &title, font(16.0, 700), right, 58.0, 0.0, WHITE)?;
        let mut y = 88.0;
        if let Some(deg) = v.compass {
            // the qibla compass: a ring, north up, the arrow at its bearing
            let (cx, cy, rad) = (left + 74.0, 148.0, 52.0);
            s.ring(kit, Rect::new(cx - rad, cy - rad, rad * 2.0, rad * 2.0), rad, Rect::new(cx - rad + 1.5, cy - rad + 1.5, rad * 2.0 - 3.0, rad * 2.0 - 3.0), rad - 1.5, MINT.alpha(0.55))?;
            self.to_right(kit, s, "شمال", font(11.0, 700), cx + 14.0, cy - rad - 2.0, 0.0, SOFT)?;
            let a = (deg - 90.0).to_radians();
            let (ex, ey) = (cx + rad * 0.82 * a.cos(), cy + rad * 0.82 * a.sin());
            s.icon(kit, &["M12 2l4 10h-8Z"], Rect::new(ex - 11.0, ey - 11.0, 22.0, 22.0), None, GOLD)?;
            s.fill(Rect::new(cx - 4.0, cy - 4.0, 8.0, 8.0), 4.0, GOLD)?;
            y = 88.0;
        }
        if !v.big.is_empty() {
            let fnt = font(34.0, 700);
            let big = kit.cut(&v.big, fnt, if v.compass.is_some() { 300.0 } else { right - left - 32.0 }, 1);
            let at = if v.compass.is_some() { right } else { left + (right - left + kit.measure(&big, fnt)) / 2.0 };
            self.to_right(kit, s, &big, fnt, at, y, 0.0, WHITE)?;
            y += 46.0;
        }
        let lines_top = tool_input(left, v).map_or(204.0, |b| b.y - 22.0);
        for (label, value) in v.lines.iter().take(6) {
            if y > lines_top {
                break;
            }
            let lx = if v.compass.is_some() { left + 148.0 } else { left };
            let label = kit.cut(label, font(12.5, 600), right - lx - 8.0, 1);
            self.to_right(kit, s, &label, font(12.5, 600), right, y, 0.0, SOFT)?;
            if !value.is_empty() {
                let value = kit.cut(value, font(12.5, 700), right - lx - kit.measure(&label, font(12.5, 600)) - 24.0, 1);
                self.text_left(kit, s, &value, font(12.5, 700), lx, y, 0.0, WHITE)?;
            }
            y += if v.hint.is_empty() { 21.0 } else { 19.0 };
        }
        if let Some(b) = tool_input(left, v) {
            panel(kit, s, b, 14.0)?;
            let text = &f.lists.write.text;
            let shown = if text.is_empty() { v.hint.clone() } else { text.clone() };
            let shown = kit.cut(&shown, font(13.0, 600), b.w - 28.0, 1);
            self.to_right(kit, s, &shown, font(13.0, 600), b.x + b.w - 14.0, b.y + (b.h - kit.line(font(13.0, 600))) / 2.0, 0.0, if text.is_empty() { DIM } else { WHITE })?;
            if f.lists.typing && f.lists.caret {
                let w = kit.measure(&shown, font(13.0, 600));
                s.fill(Rect::new(b.x + b.w - 16.0 - w, b.y + 9.0, 2.0, b.h - 18.0), 1.0, MINT)?;
            }
        }
        for (b, (id, rect)) in v.buttons.iter().zip(tool_buttons(left, v)) {
            let _ = id;
            chip(s, rect, &b.label, b.lit, t.hover[Target::ToolBtn(b.id).index()])?;
        }
        if !v.msg.is_empty() && v.buttons.len() <= 12 {
            let msg = kit.cut(&v.msg, font(11.5, 600), right - left - 16.0, 1);
            let rows = if v.buttons.is_empty() { 0 } else if v.buttons.len() <= 4 { 1 } else if v.buttons.len() <= 8 { 2 } else { 3 };
            let my = if v.hint.is_empty() { 248.0 - rows as f32 * 38.0 - 20.0 } else { tool_input(left, v).map_or(200.0, |b| b.y - 20.0) };
            if my > y {
                self.to_right(kit, s, &msg, font(11.5, 600), right, my, 0.0, MINT)?;
            }
        }
        Ok(())
    }

    fn prayer(&self, kit: &Kit, s: &Surface, r: Rect, p: &Places, f: &Facts) -> Result<()> {
        let (left, right) = (r.x + 16.0, r.x + r.w - 16.0);
        let digits = |size: f32, weight: i32| Font { tabular: true, ..font(size, weight) };
        let Some(v) = &f.prayer else {
            let (t, f) = ("جاري تحميل مواقيت الصلاة…", font(13.0, 400));
            return self.to_right(kit, s, t, f, (left + right + kit.measure(t, f)) / 2.0, 149.0 - kit.line(f) / 2.0, 0.0, DIM);
        };
        // the next prayer
        let card = s.snap_rect(Rect::new(left, 54.0, 190.0, 190.0));
        let ends = [(0.0, Rgba(48.0, 180.0, 140.0, 0.30)), (0.7, GOLD.alpha(0.10)), (1.0, white(0.04))].map(|(at, c)| (at, theme::paint(c)));
        // the browser mixes colours with their opacity in them: near enough in small steps
        let stops: Vec<_> = ends.windows(2).flat_map(|e| (0..8).map(move |i| (e[0].0 + (e[1].0 - e[0].0) * i as f32 / 8.0, e[0].1.mix(e[1].1, i as f32 / 8.0)))).chain([ends[2]]).collect();
        s.linear(card, 16.0, card, 160.0, &stops)?;
        s.ring(kit, card, 16.0, card.inset(0.5), 15.5, white(0.08))?;
        s.push_clip(kit, card, 16.0)?;
        s.icon(kit, CRESCENT, Rect::new(left - 20.0, 34.0, 104.0, 104.0), None, GOLD.alpha(0.14))?;
        s.pop();
        let (x, more) = (left + 176.0, p.more());
        self.to_right(kit, s, "الصلاة القادمة", font(11.5, 600), x, 82.6 - more, 0.0, GOLD)?;
        self.to_right(kit, s, v.name, font(22.0, 700), x, 101.0 - more, 0.0, WHITE)?;
        self.to_right(kit, s, &v.left, Font { spacing: -0.52, ..digits(26.0, 600) }, x, 131.0 - more, 0.0, WHITE)?;
        self.to_right(kit, s, &v.at, font(12.0, 400), x, 167.4 - more, 0.0, SOFT)?;
        for (i, l) in p.ramadan.iter().enumerate() {
            self.to_right(kit, s, l, RAMADAN, x, 189.4 - more + i as f32 * 16.0, 0.0, GOLD)?;
        }
        let bell = p.bell();
        self.to_right(kit, s, &v.hijri, font(11.5, 400), x, bell.y + 4.0, 0.0, SOFT)?;
        s.fill(s.snap_rect(bell), 12.0, if f.alerts { GOLD.alpha(0.2) } else { FILL_1 })?;
        let c = if f.alerts { GOLD } else { SOFT };
        let small = font(11.0, 400);
        self.to_right(kit, s, "التنبيهات", small, bell.x + 48.5, bell.y + 12.0 - kit.line(small) / 2.0, 0.0, c)?;
        s.icon(kit, if f.alerts { BELL } else { BELL_OFF }, Rect::new(bell.x + 52.5, bell.y + 5.5, 13.0, 13.0), S, c)?;

        // the day's times, two in a row from the right
        let lines = v.rows.len().div_ceil(2) as f32;
        let top = 149.0 - (lines * 36.0 - 6.0 + 24.0) / 2.0;
        for (i, row) in v.rows.iter().enumerate() {
            let b = Rect::new(if i % 2 == 0 { right - 128.0 } else { right - 266.0 }, top + (i / 2) as f32 * 36.0, 128.0, 30.0);
            let (name, time) = match row.state {
                prayer::State::Next => (MINT, WHITE),
                prayer::State::Past => (DIM, DIM),
                prayer::State::Later => (WHITE, SOFT),
            };
            if row.state == prayer::State::Next {
                let b = s.snap_rect(b);
                s.fill(b, 10.0, MINT.alpha(0.14))?;
                s.ring(kit, b, 10.0, b.inset(0.5), 9.5, MINT.alpha(0.35))?;
            }
            let f = font(14.0, 600);
            if row.iftar {
                // too long for its row: the page breaks the name and the time in two.
                // smaller, so the two Arabic lines stay inside the 30 px row (3.6.48's lesson:
                // a prayer row must never touch the next)
                let f = font(12.0, 600);
                let (x, h) = (b.x + 118.0, kit.line(f));
                self.to_right(kit, s, &row.name, f, x, b.y + 15.0 - h, 0.0, name)?;
                self.to_right(kit, s, "·", f, x - kit.measure(&format!("{} ", row.name), f), b.y + 15.0 - h, 0.0, GOLD)?;
                self.to_right(kit, s, "الإفطار", f, x, b.y + 15.0, 0.0, GOLD)?;
                let small = digits(13.0, 400);
                for (i, t) in row.time.split(' ').enumerate() {
                    s.text(kit, t, small, b.x + 10.0, b.y + 15.0 + (i as f32 - 1.0) * kit.line(small), 0.0, 1000.0, false, time)?;
                }
                continue;
            }
            self.to_right(kit, s, &row.name, f, b.x + 118.0, b.y + 15.0 - kit.line(f) / 2.0, 0.0, name)?;            s.text(kit, &row.time, digits(13.0, 400), b.x + 10.0, b.y + 15.0 - kit.line(font(13.0, 400)) / 2.0, 0.0, 1000.0, false, time)?;
        }
        // a theme's wide letters are cut before the card
        let (small, y, room) = (font(11.5, 400), top + lines * 36.0 + 2.0, right - 10.0 - (card.x + card.w + 10.0));
        if kit.measure(&v.foot, small) > room {
            return s.text(kit, &v.foot, small, right - 10.0 - room, y, 0.0, room, false, DIM);
        }
        self.to_right(kit, s, &v.foot, small, right - 10.0, y, 0.0, DIM)
    }

    #[allow(clippy::too_many_arguments)]
    fn write(&self, kit: &Kit, s: &Surface, l: &Line, r: Rect, y: f32, f: &lists::Field, typing: bool, caret_on: bool) -> Result<()> {
        let (left, font, h) = (r.x + l.x, l.font, l.font.size + 4.4);
        s.push_box(Rect::new(left, y - 1.0, l.room, h + 2.0));
        if f.text.is_empty() {
            self.text_left(kit, s, l.hint, font, left, y, 0.0, l.faint)?;
        }
        let (from, caret) = written(kit, l, f);
        let picked = f.selected();
        if typing && !picked.is_empty() {
            let w = kit.measure(&f.text, font);
            let [a, b] = [picked.start, picked.end].map(|i| kit.measure(&f.text[..i], font));
            let (a, b) = if rtl(&f.text) { (w - b, w - a) } else { (a, b) };
            s.fill(s.snap_rect(Rect::new(left + from + a, y, b - a, h)), 0.0, PICKED)?;
        }
        // Arabic too starts at the left here, as in the page
        self.to_right(kit, s, &f.text, font, left + from + kit.measure(&f.text, font), y, 0.0, WHITE)?;
        if typing && caret_on {
            s.fill(s.snap_rect(Rect::new(left + from + caret, y, 1.0, h)), 0.0, WHITE)?;
        }
        s.pop_box();
        Ok(())
    }

    fn form(&self, kit: &Kit, s: &Surface, r: Rect, row: Rect, v: &timer::Form, (typing, caret): (bool, bool)) -> Result<()> {
        s.push_box(row);
        panel(kit, s, s.snap_rect(row), 13.0)?;
        s.pop_box();
        let [name, date, add] = form_boxes(row);
        for b in [name, date] {
            s.fill(s.snap_rect(b), 9.0, black(0.22))?;
        }
        let y = name.y + 6.2;
        self.write(kit, s, &DAY, r, y, &v.name, typing && v.at == 0, caret)?;
        for (i, (x, w, word)) in date_words(kit, v, date.x).into_iter().enumerate() {
            if typing && i % 2 == 0 && v.at == i / 2 + 1 {
                s.fill(s.snap_rect(Rect::new(x - 1.0, y, w + 2.0, FORM.size + 4.4)), 0.0, PICKED)?;
            }
            s.text(kit, &word, FORM, x, y, 0.0, 1000.0, false, WHITE)?;
        }
        let b = s.snap_rect(Rect::new(date.x + 108.1, date.y + 9.4, 11.2, 11.2));
        s.ring(kit, b, 1.6, b.inset(0.8), 0.8, WHITE)?;
        s.fill(s.snap_rect(Rect::new(b.x, b.y + 2.4, b.w, 0.8)), 0.0, WHITE)?;
        for (x, y) in [(2.4, 4.8), (4.8, 4.8), (7.2, 4.8), (2.4, 7.2), (4.8, 7.2)] {
            s.fill(s.snap_rect(Rect::new(b.x + x, b.y + y, 1.6, 1.6)), 0.0, WHITE)?;
        }
        s.fill(s.snap_rect(add), 9.0, white(0.9))?;
        self.text_left(kit, s, "إضافة", font(13.0, 600), add.x + 12.0, y, 0.0, Rgba(29.0, 29.0, 31.0, 1.0))
    }

    #[allow(clippy::too_many_arguments)]
    fn timer(&self, kit: &Kit, s: &Surface, r: Rect, p: &Places, v: &timer::View, keys: (bool, bool), t: &Touch) -> Result<()> {
        let middle = |text: &str, f: Font, x: f32, y: f32, c: Rgba| s.text(kit, text, f, x - kit.measure(text, f) / 2.0, y, 0.0, 1000.0, false, c);
        // the ring: 100 units drawn 128 px wide
        let (row, chips) = days_row(r, v);
        let ring = Rect::new(r.x + 16.0, s.snap(row.y - 97.0), 128.0, 128.0);
        let (at, u) = (ring.center(), 1.28);
        s.arc(kit, at, 44.0 * u, 6.0 * u, 1.0, ORANGE.alpha(0.16))?;
        if v.part > 0.0 {
            let c = phase_color(v.phase);
            // drop-shadow(0 0 4px), cut off at the ring's own box as an svg is
            let (n, box_) = ((128.0 * s.k).round() as i32, s.snap_rect(ring));
            let glow = Surface::new(kit, n, n, s.k)?;
            glow.begin();
            glow.arc(kit, (64.0, 64.0), 44.0 * u, 6.0 * u, v.part, WHITE)?;
            glow.end()?;
            let mut a: Vec<f32> = glow.pixels().chunks_exact(4).map(|p| p[3] as f32).collect();
            blur::blur::<1>(&mut a, n as usize, n as usize, 4.0 * u * s.k);
            let a: Vec<u8> = a.iter().map(|v| (v + 0.5) as u8).collect();
            s.stamp(&a, n as usize, n as usize, (box_.x * s.k, box_.y * s.k), ORANGE.alpha(0.55))?;
            s.arc(kit, at, 44.0 * u, 6.0 * u, v.part, c)?;
        }
        middle(&fmt(v.left.ceil()), Font { size: 26.0, weight: 600, spacing: -0.52, tabular: true, mono: false }, at.0, row.y - 57.9, ORANGE)?;
        let state = match (v.running, v.phase) {
            (true, Some(Phase::Focus)) => format!("تركيز {}", v.round + 1),
            (true, Some(Phase::Break)) => "استراحة".into(),
            (true, None) => "شغال".into(),
            _ if v.total == 0.0 => "اختار وقت".into(),
            _ if v.left < v.total => "متوقف مؤقتًا".into(),
            _ => "جاهز".into(),
        };
        middle(&state, font(11.0, 400), at.0, row.y - 22.5, DIM)?;

        for (target, b) in p.presets.iter().filter(|(t, _)| !(v.form.open && *t == Target::Add)) {
            let (h, press) = (t.hover[target.index()], t.press[target.index()]);
            let small = matches!(target, Target::Preset(_) | Target::Focus);
            let (x, y) = b.center();
            let k = 1.0 - press * if small { 0.08 } else if *target == Target::Add { 0.0 } else { 0.06 };
            let was = s.scale_about(x, y, k);
            let box_ = s.snap_rect(*b);
            let more = FILL_1.mix(white(0.14), h);
            match *target {
                Target::Preset(i) => {
                    let on = v.total == PRESETS[i] as f32 * 60.0;
                    s.fill(box_, 11.0, if on { ORANGE.alpha(0.22) } else { more })?;
                    let (n, m) = (PRESETS[i].to_string(), Font { size: 11.0, weight: 500, ..PRESET });
                    let w = kit.measure(&n, PRESET);
                    let left = x - (w + 1.0 + kit.measure("m", m)) / 2.0;
                    s.text(kit, &n, PRESET, left, b.y + 7.8, 0.0, 1000.0, false, if on { ORANGE } else { WHITE })?;
                    s.text(kit, "m", m, left + w + 1.0, b.y + 11.0, 0.0, 1000.0, false, if on { ORANGE.alpha(0.7) } else { DIM })?;
                }
                Target::Focus => {
                    let on = v.phase.is_some();
                    let c = if on { Rgba(42.0, 8.0, 8.0, 1.0) } else { Rgba(255.0, 138.0, 138.0, 1.0) };
                    s.fill(box_, 11.0, if on { RED } else { RED.alpha(0.16 + 0.10 * h) })?;
                    s.icon(kit, FOCUS, Rect::new(b.x + 12.0, b.y + 9.5, 15.0, 15.0), S, c)?;
                    self.text_left(kit, s, "تركيز", PRESET, b.x + 32.0, b.y + 7.8, 0.0, c)?;
                }
                Target::Reset => {
                    let c = if v.total > 0.0 { 1.0 } else { 0.38 };
                    s.fill(box_, 17.0, more.alpha(c))?;
                    s.icon(kit, RESET, Rect::new(b.x + 12.5, b.y + 7.5, 19.0, 19.0), S, white(c))?;
                }
                Target::Start => {
                    s.fill(box_, 17.0, ORANGE.alpha(0.24 + 0.08 * h))?;
                    let word = if v.running { "إيقاف مؤقت" } else if v.left > 0.0 && v.left < v.total { "كمّل" } else { "ابدأ" };
                    middle(word, font(15.0, 600), x, b.y + 7.0, ORANGE)?;
                }
                Target::Add => {
                    s.fill(box_, 8.0, white(0.05 + 0.05 * h))?;
                    s.ring(kit, box_, 8.0, box_.inset(1.0), 7.0, white(0.12))?;
                    s.icon(kit, PLUS, Rect::new(b.x + 6.5, b.y + 4.5, 13.0, 13.0), S, SOFT.mix(WHITE, h))?;
                }
                _ => {
                    s.fill(box_, 17.0, more)?;
                    middle(if *target == Target::Plus { "+" } else { "−" }, font(19.0, 600), x, b.y + 4.2, WHITE)?;
                }
            }
            if small {
                s.ring(kit, box_, 11.0, box_.inset(0.5), 10.5, white(0.08))?;
            }
            // it holds the window's offset already: transform() would add it again
            unsafe { s.rt.SetTransform(&was) }
        }

        // the days counted down to
        self.text_left(kit, s, "العدّادات", font(12.0, 500), row.x, row.y - 22.0, 0.0, SOFT)?;
        if v.form.open {
            return self.form(kit, s, r, row, &v.form, keys);
        }
        s.push_box(row);
        for (chip, b) in v.chips.iter().zip(chips).filter(|(_, b)| b.x < row.x + row.w && b.x + b.w > row.x) {
            let box_ = s.snap_rect(b);
            panel(kit, s, box_, 13.0)?;
            let (name, f) = (&chip.name, font(12.0, 500));
            if rtl(name) {
                // the page lays it out from the left: what doesn't fit is lost from its start
                let fits = |t: &String| kit.measure(t, f) <= b.w - 38.0;
                let cut = || (1..).map_while(|i| name.char_indices().nth(i)).map(|(i, _)| format!("…{}", &name[i..])).find(fits);
                let t = if fits(name) { name.clone() } else { cut().unwrap_or_default() };
                self.to_right(kit, s, &t, f, b.x + 12.0 + kit.measure(&t, f), b.y + 2.0, 0.0, SOFT)?;
            } else {
                s.text(kit, name, f, b.x + 12.0, b.y + 2.0, 0.0, b.w - 38.0, false, SOFT)?;
            }
            let mut x = b.x + 12.0;
            let (big, small) = (Font { size: 18.0, weight: 300, spacing: -0.3, tabular: false, mono: false }, font(13.0, 400));
            for (word, f, y, c) in [(chip.before, small, 22.8, SOFT), (chip.big.as_str(), big, 18.0, MINT), (chip.after, small, 22.8, SOFT)] {
                if !word.is_empty() {
                    s.text(kit, word, f, x, b.y + y, 0.0, 1000.0, false, c)?;
                    x += kit.measure(word, f);
                }
            }
            if let Some(i) = chip.own {
                let (h, x) = (t.hover[Target::Drop(i).index()], drop_button(b));
                s.fill(s.snap_rect(x), 15.0, FILL_1.alpha(h))?;
                s.icon(kit, CROSS, x.inset(9.0), S, SOFT.mix(WHITE, h))?;
            }
        }
        s.pop_box();
        Ok(())
    }

    fn sound(&self, kit: &Kit, s: &Surface, r: Rect, f: &Facts, t: &Touch) -> Result<()> {
        let (v, cards) = (&f.sound, sound_cards(r));
        for c in cards {
            panel(kit, s, s.snap_rect(c), 16.0)?;
        }
        let plain = font(13.0, 400);
        let bold = font(13.0, 500);
        let digits = Font { tabular: true, ..bold };
        // the speakers: how loud, and which
        let line = volume_line(&cards);
        s.icon(kit, SPEAKER_LOW, Rect::new(cards[0].x + 12.0, line.1 - 8.5, 17.0, 17.0), S, SOFT)?;
        slider(kit, s, line, f.vol, t.hover[Target::Volume.index()])?;
        let loud = if f.muted { "صامت".into() } else { format!("{:.0}%", f.vol * 100.0) };
        self.to_right(kit, s, &loud, digits, cards[0].x + 217.0, line.1 - 8.8, 0.0, WHITE)?;
        // the microphone
        let y = cards[1].center().1 - 21.8;
        s.icon(kit, MIC, Rect::new(cards[1].x + 12.0, y - 8.5, 17.0, 17.0), S, SOFT)?;
        let (key, small) = ("Ctrl + Alt + K", font(12.0, 400));
        let kw = kit.measure(key, small);
        s.fill(s.snap_rect(Rect::new(cards[1].x + 201.0 - kw, y - 10.0, kw + 16.0, 20.0)), 6.0, FILL_1)?;
        s.text(kit, key, small, cards[1].x + 209.0 - kw, y - 8.0, 0.0, 1000.0, false, SOFT)?;
        self.text_left(kit, s, if f.mic_off { "الميكروفون مقفول" } else { "الميكروفون شغال" }, plain, cards[1].x + 41.0, y - 8.8, 0.0, if f.mic_off { Rgba(255.0, 107.0, 97.0, 1.0) } else { WHITE })?;
        for (i, label) in ["بيشغّل على", "بيستخدم"].into_iter().enumerate() {
            let b = pick_button(&cards, i);
            s.fill(s.snap_rect(b), 12.0, black(0.18 + 0.08 * t.hover[Target::Pick(i).index()]))?;
            self.text_left(kit, s, label, plain, b.x + 12.0, b.y + 8.0, 0.0, DIM)?;
            let x = b.x + 20.0 + kit.measure(label, plain);
            let now = v.devices[i].iter().find(|d| d.on).map_or(if v.devices[i].is_empty() { "…" } else { "مفيش" }, |d| &d.name);
            s.text(kit, now, bold, x, b.y + 8.0, 0.0, b.x + 172.0 - x, false, WHITE)?;
            s.icon(kit, CHEVRON, Rect::new(b.x + 180.0, b.y + 10.3, 13.0, 13.0), S, SOFT)?;
        }
        // each app's own volume
        self.text_left(kit, s, "التطبيقات", font(12.0, 500), cards[2].x + 14.0, cards[2].y + 12.0, 0.0, SOFT)?;
        let (b, over) = apps_box(cards[2], v.apps.len());
        s.push_box(b);
        if v.apps.is_empty() {
            self.text_left(kit, s, "مفيش تطبيق بيشغّل صوت دلوقتي", plain, b.x + 10.0, b.y + 8.0, 0.0, DIM)?;
        }
        for (i, a) in v.apps.iter().enumerate() {
            let line = app_line(b, over, v.scroll, i);
            if line.1 < b.y - 9.0 || line.1 > b.y + b.h + 9.0 {
                continue;
            }
            s.text(kit, &a.name, plain, b.x, line.1 - 8.8, 0.0, 64.0, false, WHITE)?;
            slider(kit, s, line, a.vol, t.hover[Target::App(i).index()])?;
            self.to_right(kit, s, &format!("{:.0}%", a.vol * 100.0), digits, line.0 + line.2 + 44.0, line.1 - 8.8, 0.0, WHITE)?;
        }
        scrollbar(s, b, over, v.scroll)?;
        s.pop_box();

        // the open list, over both cards on the left
        let Some(m) = v.menu else { return Ok(()) };
        let all = s.snap_rect(Rect::new(cards[0].x, cards[0].y, 229.0, cards[2].h));
        s.shadow(kit, all, 14.0, false, Shadow { y: 12.0, blur: 30.0, spread: 0.0, color: black(0.35) })?;
        theme::raw(|| s.fill(all, 14.0, theme::tone().unwrap_or(Rgba(30.0, 32.0, 46.0, 0.985))))?;
        s.ring(kit, all, 14.0, all.inset(1.0), 13.0, white(0.14))?;
        if v.devices[m].is_empty() {
            return self.text_left(kit, s, "مفيش أجهزة", plain, all.x + 16.0, all.y + 14.0, 0.0, DIM);
        }
        // shortcut: more than five devices are cut off at the card's end, make it scroll if anyone has them
        s.push_box(Rect::new(cards[0].x, cards[0].y, 229.0, cards[2].h).inset(6.0));
        for (i, d) in v.devices[m].iter().enumerate() {
            let b = device_row(&cards, i);
            s.fill(s.snap_rect(b), 9.0, white(if d.on { 0.12 } else { 0.08 * t.hover[Target::Device(i).index()] }))?;
            s.text(kit, &d.name, plain, b.x + 10.0, b.y + 8.0, 0.0, 173.0, false, WHITE)?;
            let dot = s.snap_rect(Rect::new(b.x + 193.0, b.y + 9.8, 14.0, 14.0));
            if d.on {
                s.ring(kit, dot.inset(-3.0), 10.0, dot, 7.0, Rgba(140.0, 200.0, 255.0, 0.25))?;
                s.fill(dot, 7.0, MINT)?;
            } else {
                s.ring(kit, dot, 7.0, dot.inset(1.5), 5.5, DIM)?;
            }
        }
        s.pop_box();
        Ok(())
    }

    fn system(&self, kit: &Kit, s: &Surface, r: Rect, v: &system::View, t: &Touch, bars: bool) -> Result<()> {
        let (x, h) = (r.x + 16.0, system_row(r));
        let (name, sub) = (font(12.0, 500), Font { tabular: true, ..font(12.0, 400) });
        let big = Font { size: 20.0, ..TIME };
        let small = Font { tabular: true, ..font(13.0, 400) };
        // a number with a word after it and its bar; its middle at `y`
        let meter = |x: f32, w: f32, y: f32, h: f32, label: &str, value: String, after: Option<(String, Rgba)>| -> Result<()> {
            panel(kit, s, s.snap_rect(Rect::new(x, y - h / 2.0, w, h)), 16.0)?;
            let (x, w) = (x + 12.0, w - 24.0);
            let lx = if rtl(label) { x + kit.measure(label, name) - 1000.0 } else { x };
            s.text(kit, label, name, lx, y - 27.5, 0.0, 1000.0, false, SOFT)?;
            s.text(kit, &value, big, x, y - 10.9, 0.0, 1000.0, false, WHITE)?;
            if let Some((word, c)) = after {
                let wx = x + kit.measure(&value, big) + 6.0;
                s.text(kit, &word, small, if rtl(&word) { wx + kit.measure(&word, small) - 1000.0 } else { wx }, y - 3.7, 0.0, 1000.0, false, c)?;
            }
            s.fill(s.snap_rect(Rect::new(x, y + 22.5, w, 5.0)), 3.0, white(0.14))
        };
        let percent = |p: f32| format!("{}%", (p * 100.0).round());
        // the internet, and the battery
        let first = h.max(77.0);
        panel(kit, s, s.snap_rect(Rect::new(x, 54.0, 306.663, first)), 16.0)?;
        let y = 54.0 + first / 2.0;
        self.text_left(kit, s, "الإنترنت", name, x + 12.0, y - 30.5, 0.0, SOFT)?;
        let down = v.stats.as_ref().map_or("—".into(), |n| format!("↓ {}", system::rate(n.rx)));
        s.text(kit, &down, big, x + 12.0, y - 13.9, 0.0, 1000.0, false, WHITE)?;
        if let Some(n) = &v.stats {
            let up = format!("↑ {}{}", system::rate(n.tx), if n.ping.is_some() { ", " } else { "" });
            s.text(kit, &up, sub, x + 12.0, y + 14.5, 0.0, 1000.0, false, DIM)?;
            if let Some(ms) = n.ping {
                s.text(kit, &format!("{ms} ms"), sub, x + 12.0 + kit.measure(&up, sub), y + 14.5, 0.0, 1000.0, false, if ms < 60 { GOOD } else if ms <= 120 { FAIR } else { BAD })?;
            }
        }
        let (full, plugged) = v.bat.unwrap_or((100, true));
        let word = if !plugged { "على البطارية" } else if full >= 100 { "ممتلئة" } else { "بتتشحن" };
        meter(x + 314.663, 153.337, y, first, "البطارية", format!("{full}%"), Some((word.into(), DIM)))?;
        // the processor, the graphics card, the memory
        let (second, top) = (h.max(71.0), 62.0 + h);
        let y = top + second / 2.0;
        let (cpu, ram) = v.stats.as_ref().map_or((0.0, 0.0), |n| (n.cpu, n.ram));
        let w = if v.gpu.is_some() { 150.663 } else { 230.0 };
        meter(x, w, y, second, "CPU", percent(cpu), None)?;
        if let Some((load, temp)) = v.gpu {
            let c = if temp >= 85.0 { BAD } else if temp >= 75.0 { FAIR } else { DIM };
            meter(x + w + 8.0, w, y, second, "GPU", percent(load), Some((format!("{}°C", temp.round()), c)))?;
        }
        let was = match &v.boost {
            system::Boost::Done { was, .. } => Some((format!("كانت {}", percent(*was)), MINT)),
            _ => None,
        };
        meter(x + 468.0 - w, w, y, second, "الذاكرة", percent(ram), was)?;
        let (p, f, ink) = (s.snap_rect(boost_pill(r)), font(12.0, 700), Rgba(6.0, 38.0, 27.0, 1.0));
        let busy = v.boost == system::Boost::Busy;
        s.fill(p, 11.0, if busy { MINT.alpha(0.55) } else { MINT })?;
        s.fill(p, 11.0, white(0.25 * t.hover[Target::Boost.index()]))?;
        let word = if busy { "..." } else { "تسريع" };
        self.text_left(kit, s, word, f, p.x + (p.w - kit.measure(word, f)) / 2.0, p.y + 11.0 - kit.line(f) / 2.0, 0.0, ink)?;
        for b in full_bars(s, r, v).into_iter().filter(|b| bars && b.w > 0.0) {
            s.fill(b, 3.0, MINT)?;
        }

        // the brightness, and who uses the microphone or camera
        let line = bright_line(r);
        let mut at = x + 4.0;
        if let Some(b) = v.bright {
            s.icon(kit, SUN, Rect::new(at, line.1 - 8.5, 17.0, 17.0), S, SOFT)?;
            slider(kit, s, line, b as f32 / 100.0, t.hover[Target::Bright.index()])?;
            self.to_right(kit, s, &format!("{b}%"), Font { tabular: true, ..font(13.0, 500) }, x + 194.0, line.1 - 8.79, 0.0, WHITE)?;
            at = x + 208.0;
        }
        if let system::Boost::Done { said, .. } = &v.boost {
            return s.text(kit, said, font(13.0, 600), at, line.1 - 8.79, 0.0, x + 464.0 - at, false, MINT);
        }
        let [mic, cam] = &v.used;
        let who: Vec<String> = [("الكاميرا", cam), ("الميكروفون", mic)].iter().filter(|(_, u)| !u.is_empty()).map(|(n, u)| format!("{n}: {}", u.join(", "))).collect();
        if who.is_empty() {
            return self.text_left(kit, s, "الكاميرا والميكروفون مش شغالين", font(13.0, 400), at, line.1 - 8.79, 0.0, DIM);
        }
        let c = if cam.is_empty() { ORANGE } else { GREEN };
        let dot = s.snap_rect(Rect::new(at, line.1 - 3.2, 8.0, 8.0));
        // the page cuts the glow where the words' box starts and ends
        s.push_box(Rect::new(at, line.1 - 8.79, x + 464.0 - at, 17.5));
        s.shadow(kit, dot, 4.0, false, Shadow { y: 0.0, blur: 8.0, spread: 0.0, color: c })?;
        s.fill(dot, 4.0, c)?;
        s.pop_box();
        self.text_left(kit, s, &kit.cut(&who.join(" · "), font(13.0, 500), x + 448.0 - at, 1), font(13.0, 500), at + 16.0, line.1 - 8.79, 0.0, WHITE)
    }

    /// What other apps said, the newest first; a press on one opens its app.
    fn inbox(&self, kit: &Kit, s: &Surface, r: Rect, v: &inbox::View, t: &Touch) -> Result<()> {
        let x = r.x + 16.0;
        let small = font(13.0, 400);
        if v.items.is_empty() {
            let b = Rect::new(x, 54.0, 468.0, 190.0);
            s.icon(kit, BELL, Rect::new(x + 222.0, 116.0, 24.0, 24.0), S, DIM)?;
            return self.middle(kit, s, b, "الإشعارات الجديدة بتظهر هنا", small, 150.0, DIM);
        }
        let n = if v.new() > 0 { v.new() } else { v.items.len() };
        let said = n.to_string();
        s.text(kit, &said, font(13.0, 600), x + 4.0, 56.0, 0.0, 1000.0, false, MINT)?;
        let what = if v.new() > 0 { "جديدة" } else if n == 1 { "إشعار" } else { "إشعارات" };
        self.text_left(kit, s, what, small, x + 8.0 + kit.measure(&said, font(13.0, 600)), 56.0, 0.0, SOFT)?;
        let all = font(12.5, 600);
        self.to_right(kit, s, "مسح الكل", all, x + 464.0, 56.5, 0.0, SOFT.mix(WHITE, t.hover[Target::Clear.index()]))?;
        let name = font(14.0, 600);
        for (i, m) in v.items.iter().enumerate().skip(v.at).take(inbox::ROWS) {
            let b = s.snap_rect(inbox_row(x, i - v.at, v.last() > 0));
            let over = t.hover[Target::Row(i).index()];
            let c = m.color.unwrap_or(MINT);
            s.fill(b, 12.0, white(0.07 + 0.06 * over))?;
            s.ring(kit, b, 12.0, b.inset(1.0), 11.0, white(0.1))?;
            let a = s.snap_rect(Rect::new(b.x + 10.0, b.y + 9.0, 24.0, 24.0));
            match self.apps.get(&m.app).filter(|p| !p.px.is_empty()) {
                Some(p) => s.image_rounded(&s.bitmap(p)?, a, 6.5)?,
                None => s.icon(kit, BELL, a.inset(3.0), S, c)?,
            }
            // how long ago, and in its place under the mouse, Open
            let (w, end) = (kit.measure("افتح", PILL) + 24.0, b.x + b.w - 10.0);
            if over < 1.0 {
                self.to_right(kit, s, &m.ago, font(12.0, 400), end - 2.0, b.y + 13.0, 0.0, DIM.alpha(1.0 - over))?;
            }
            if over > 0.0 {
                let p = Rect::new(end - w, b.y + 8.0, w, 26.0);
                s.fill(s.snap_rect(p), 13.0, MINT.alpha(0.95 * over))?;
                self.text_left(kit, s, "افتح", PILL, p.x + 12.0, p.y + 13.0 - kit.line(PILL) / 2.0, 0.0, PLAY_INK.alpha(over))?;
            }
            let (mut at, right) = (b.x + 44.0, end - w - 10.0);
            for (words, f, c, most) in [(&m.title, name, WHITE, if m.words.is_empty() { right - at } else { 190.0 }), (&m.words, WRITTEN, SOFT, right)] {
                let room = most.min(right - at);
                if words.is_empty() || room < 12.0 {
                    continue;
                }
                let (long, y) = (kit.measure(words, f), b.y + (b.h - kit.line(f)) / 2.0);
                if rtl(words) && long <= room {
                    self.to_right(kit, s, words, f, at + long, y, 0.0, c)?;
                } else {
                    s.text(kit, words, f, at, y, 0.0, room, false, c)?;
                }
                at += long.min(room) + 9.0;
            }
        }
        // as the other lists: how much there is, and where these are in it
        let seen = Rect::new(x, 82.0, 468.0, 138.0);
        scrollbar(s, seen, v.last() as f32 * 48.0, v.at as f32 * 48.0)
    }

    fn lists(&self, kit: &Kit, s: &Surface, r: Rect, clips: bool, v: &lists::View, t: &Touch) -> Result<()> {
        let x = r.x + 16.0;
        let hover = |t_: Target| t.hover[t_.index()];
        // a round button and its icon
        let button = |b: Rect, icon: &'static [&'static str], size: f32, c: Rgba, h: f32| -> Result<()> {
            s.fill(s.snap_rect(b), b.w / 2.0, FILL_1.alpha(h))?;
            s.icon(kit, icon, b.inset((b.w - size) / 2.0), S, c)
        };
        if let Some(f) = v.full.as_ref().filter(|_| clips) {
            let on = v.clips.get(f.at).is_some_and(|c| c.pinned);
            let head = |at: f32| Rect::new(x + at, 62.0, 30.0, 30.0);
            let ink = |t_: Target| SOFT.mix(WHITE, hover(t_));
            button(head(10.0), BACK, 17.0, ink(Target::Back), hover(Target::Back))?;
            self.text_left(kit, s, &format!("{} حرف", thousands(f.chars)), font(11.0, 400), x + 44.0, 69.8, 0.0, DIM)?;
            button(head(396.0), PIN, 17.0, if on { MINT } else { ink(Target::FullPin) }, hover(Target::FullPin))?;
            button(head(430.0), COPIES, 17.0, if f.copied { GREEN } else { ink(Target::FullCopy) }, hover(Target::FullCopy))?;
            let b = whole_box(x);
            let over = whole_over(kit, &f.text);
            s.push_box(b);
            s.text(kit, &f.text, WHOLE_TEXT, b.x + 2.0, b.y + 2.0 - f.scroll.min(over), WHOLE_LINE, 444.0 - BAR, true, WHITE)?;
            scrollbar(s, b, over, f.scroll.min(over))?;
            s.pop_box();
            return Ok(());
        }
        if clips {
            let mut down = 0.0;
            if !v.missed.is_empty() {
                let (open, small) = (v.missed_open, font(12.0, 500));
                let b = s.snap_rect(Rect::new(x, 54.0, 468.0, if open { 190.0 } else { 38.0 }));
                s.fill(b, 12.0, if open { Rgba(35.0, 48.0, 47.0, 1.0) } else { MINT.alpha(0.08) })?;
                s.ring(kit, b, 12.0, b.inset(1.0), 11.0, MINT.alpha(0.22))?;
                let h = hover(Target::MissedClear);
                button(missed_cross(x, open), CROSS, 12.0, SOFT.mix(WHITE, h), h)?;
                if open {
                    self.text_left(kit, s, "وأنت مركز", small, x + 12.0, 71.0, 0.0, SOFT)?;
                }
                let name = font(14.0, 600);
                for (i, (app, words)) in v.missed.iter().skip(if open { v.missed_at } else { 0 }).take(if open { 6 } else { 1 }).enumerate() {
                    let (mut at, y) = (x + 12.0, if open { 102.8 + i as f32 * 22.0 } else { 63.8 });
                    let right = x + if open { 456.0 } else { 424.0 };
                    let n = v.missed.len().to_string();
                    for (t, c) in [(&n, MINT), (app, WHITE)].into_iter().skip((open || v.missed.len() < 2) as usize).filter(|(t, _)| !t.is_empty()) {
                        self.to_right(kit, s, t, name, at + kit.measure(t, name), y, 0.0, c)?;
                        at += kit.measure(t, name) + 8.0;
                    }
                    if rtl(words) && kit.measure(words, WRITTEN) <= right - at {
                        self.to_right(kit, s, words, WRITTEN, at + kit.measure(words, WRITTEN), y, 0.0, SOFT)?;
                    } else {
                        s.text(kit, words, WRITTEN, at, y, 0.0, right - at, false, SOFT)?;
                    }
                }
                if open {
                    return Ok(());
                }
                down = 46.0;
            }
            self.text_left(kit, s, "اتنسخ", font(12.0, 400), x + 4.0, 57.0 + down, 0.0, SOFT)?;
            button(Rect::new(x + 434.0, 50.0 + down, 30.0, 30.0), CROSS, 17.0, SOFT.mix(WHITE, hover(Target::Clear)), hover(Target::Clear))?;
            let b = phone_pill(kit, x, down > 0.0);
            s.fill(s.snap_rect(b), 9.0, MINT.alpha(0.15 + 0.12 * hover(Target::Phone)))?;
            s.icon(kit, PHONE, Rect::new(b.x + 10.0, b.y + 6.0, 13.0, 13.0), S, MINT)?;
            self.text_left(kit, s, BOTH_WAYS, PHONE_FONT, b.x + 29.0, b.y + (b.h - kit.line(PHONE_FONT)) / 2.0, 0.0, MINT)?;
        } else {
            panel(kit, s, s.snap_rect(Rect::new(x, 54.0, 468.0, 40.0)), 12.0)?;
            let (key, small) = ("Ctrl + Alt + N", font(12.0, 400));
            let kw = kit.measure(key, small);
            s.fill(s.snap_rect(Rect::new(x + 444.0 - kw, 64.0, kw + 16.0, 20.0)), 6.0, FILL_1)?;
            s.text(kit, key, small, x + 452.0 - kw, 66.0, 0.0, 1000.0, false, SOFT)?;
            self.write(kit, s, &WRITE, r, 64.8, &v.write, v.typing, v.caret)?;
        }
        let rows = Rows::new(x, clips, v);
        if rows.n == 0 {
            return if clips { self.text_left(kit, s, "النصوص المنسوخة بتظهر هنا", font(12.0, 400), x + 2.0, rows.b.y + 6.0, 0.0, DIM) } else { self.text_left(kit, s, "ملاحظاتك بتظهر هنا", font(13.0, 400), x, 106.0, 0.0, DIM) };
        }
        s.push_box(rows.b);
        for i in (0..rows.n).filter(|i| rows.row(*i).y < rows.b.y + rows.b.h && rows.row(*i).y > rows.b.y - 38.0) {
            let row = rows.row(i);
            let box_ = s.snap_rect(row);
            let over = hover(Target::Row(i)).max(hover(Target::RowEnd(i))).max(hover(Target::RowWhole(i)));
            s.fill(box_, 12.0, white(0.06 + if clips { 0.04 * over } else { 0.0 }))?;
            s.ring(kit, box_, 12.0, box_.inset(1.0), 11.0, white(0.10))?;
            let end = row_end(row, clips);
            let (text, width) = if clips {
                let c = &v.clips[i];
                let shown = if c.pinned { 1.0 } else { over };
                let h = hover(Target::RowEnd(i));
                if c.pinned {
                    s.icon(kit, &PIN[1..], end.inset(5.0), None, MINT)?;
                }
                // a file is opened, not pinned
                let file = c.phone.is_some_and(|k| k != Kind::Text);
                button(end, if file { OPEN_IT } else { PIN }, 12.0, if c.pinned { MINT } else { SOFT.mix(WHITE, h).alpha(shown) }, h)?;
                let mut from = 0.0;
                if let Some(k) = c.phone {
                    s.icon(kit, kind_icon(k), Rect::new(row.x + 12.0, row.y + 11.5, 15.0, 15.0), S, MINT)?;
                    let small = font(11.0, 400);
                    from = kit.measure("الهاتف", small) + 12.0;
                    self.text_left(kit, s, "الهاتف", small, end.x - if c.long { 23.0 } else { 0.0 } - from + 4.0, row.y + 12.0, 0.0, DIM)?;
                }
                if c.long && over > 0.0 {
                    let h = hover(Target::RowWhole(i));
                    button(Rect { x: end.x - 23.0, ..end }, WHOLE, 12.0, SOFT.mix(WHITE, h).alpha(over), h)?;
                }
                (&c.text, row.w - 54.0 - if c.long && (!c.pinned || over > 0.0 || c.phone.is_some()) { 23.0 } else { 0.0 } - if c.phone.is_some() { from + 23.0 } else { 0.0 })
            } else {
                s.fill(s.snap_rect(Rect::new(row.x, row.y + 0.8, row.w - 42.0, 36.4)), 10.0, white(0.08 * hover(Target::Row(i))))?;
                let h = hover(Target::RowEnd(i));
                button(end, CROSS, 17.0, SOFT.mix(WHITE, h), h)?;
                (&v.notes[i], row.w - 66.0)
            };
            let c = if !clips && v.copied.contains(&i) { GOOD } else { WHITE };
            let left = row.x + if clips && v.clips[i].phone.is_some() { 35.0 } else { 12.0 };
            if clips && rtl(text) && kit.measure(text, WRITTEN) <= width {
                // the page keeps the clips on the left
                self.to_right(kit, s, text, WRITTEN, left + kit.measure(text, WRITTEN), row.y + 9.8, 0.0, c)?;
            } else {
                s.text(kit, text, WRITTEN, left, row.y + 9.8, 0.0, width, false, c)?;
            }
        }
        if rows.bar() {
            scrollbar(s, rows.b, rows.over, rows.down)?;
        }
        s.pop_box();
        Ok(())
    }

    /// An alert in the notch.
    fn toast(&self, kit: &Kit, s: &Surface, r: Rect, f: &Facts, ring: f32) -> Result<()> {
        let (t, face) = (&f.toast, Font { size: 13.0, ..TIME });
        let y = r.y + (r.h - kit.line(face)) / 2.0;
        let (icon, tint, ink) = note_look(f);

        let was = s.turn_about(r.x + 22.5, r.y + r.h / 2.0, ring);
        s.icon(kit, icon, Rect::new(r.x + 14.0, r.y + r.h / 2.0 - 8.5, 17.0, 17.0), S, tint)?;
        s.back(&was);
        if matches!(t.note, Note::Volume | Note::Bright) {
            // the page squeezes the volume's: its class has a meaning of its own there
            let gap = if t.note == Note::Volume { 4.0 } else { 12.0 };
            let b = s.snap_rect(Rect::new(r.x + 31.0 + gap, r.y + r.h / 2.0 - 3.0, 190.0, 6.0));
            s.fill(b, 3.0, white(0.18))?;
            if t.level > 0.0 {
                s.fill(s.snap_rect(Rect { w: b.w * t.level, ..b }), 3.0, MINT)?;
            }
            let x = r.x + 221.0 + 2.0 * gap + (34.0 - kit.measure(&t.value, face)).max(0.0);
            return self.to_right(kit, s, &t.value, face, x + kit.measure(&t.value, face), y, 0.0, WHITE);
        }
        if matches!(t.note, Note::MicUsed | Note::CamUsed) {
            return self.text_left(kit, s, &kit.cut(&t.label, Font { weight: 500, ..face }, 242.0, 1), Font { weight: 500, ..face }, r.x + 38.0, y, 0.0, WHITE);
        }
        let mid = r.y + r.h / 2.0;
        if t.note == Note::Color {
            let (b, c) = (s.snap_rect(Rect::new(r.x + 14.0, mid - 11.0, 22.0, 22.0)), t.color.unwrap_or(WHITE));
            s.shadow(kit, b, 7.0, false, Shadow { y: 0.0, blur: 14.0, spread: 0.0, color: c })?;
            s.ring(kit, b.inset(-1.0), 8.0, b, 7.0, white(0.3))?;
            s.fill(b, 7.0, c)?;
            let code = Font { mono: true, ..face };
            return s.text(kit, &t.label, code, r.x + 43.0, mid - 7.6, 0.0, r.w - 57.0, false, WHITE);
        }
        if t.note == Note::Shot {
            let w = self.pic.as_ref().map_or(0.0, |p| p.w as f32 / s.k);
            if let Some(p) = &self.pic {
                let b = s.snap_rect(Rect::new(r.x + 14.0, mid - 11.0, w, 22.0));
                s.ring(kit, b.inset(-1.0), 6.0, b, 5.0, white(0.25))?;
                s.image_rounded(&s.bitmap(p)?, b, 5.0)?;
            }
            return self.text_left(kit, s, &t.label, face, r.x + 21.0 + w, y, 0.0, WHITE);
        }
        if t.note == Note::Video && !t.value.is_empty() {
            for (i, (b, said)) in video_buttons(kit, r).into_iter().zip(["افتح", "انسخ"]).enumerate() {
                let (back, c) = if i == 0 { (white(0.14), WHITE) } else { (MINT, Rgba(6.0, 38.0, 27.0, 1.0)) };
                s.fill(s.snap_rect(b), 11.0, back)?;
                self.text_left(kit, s, said, PILL, b.x + 12.0, y, 0.0, c)?;
            }
            return self.text_left(kit, s, &t.label, face, r.x + 38.0, y, 0.0, WHITE);
        }
        if matches!(t.note, Note::Link | Note::Math | Note::MeetNow) {
            let (back, c) = match t.note {
                Note::Link => (SKY, Rgba(7.0, 18.0, 38.0, 1.0)),
                Note::MeetNow => (GREEN, Rgba(4.0, 33.0, 13.0, 1.0)),
                _ => (AMBER, Rgba(42.0, 26.0, 0.0, 1.0)),
            };
            let w = (kit.measure(&t.value, PILL) + 24.0).max(34.0);
            let b = Rect::new(r.x + r.w - 14.0 - w, mid - 12.0, w, 24.0);
            s.fill(s.snap_rect(b), 12.0, back)?;
            self.text_left(kit, s, &t.value, PILL, b.x + 12.0, y, 0.0, c)?;
            return s.text(kit, &t.label, Font { weight: 500, ..face }, r.x + 38.0, y, 0.0, b.x - 12.0 - r.x - 38.0, false, WHITE);
        }
        if t.note == Note::Meet {
            let w = kit.measure(&t.value, face);
            self.to_right(kit, s, &t.value, face, r.x + r.w - 14.0, y, 0.0, SKY)?;
            return s.text(kit, &t.label, Font { weight: 500, ..face }, r.x + 38.0, y, 0.0, r.w - 14.0 - w - 12.0 - 38.0, false, WHITE);
        }
        if t.note == Note::Keys {
            let w = kit.measure(&t.value, PILL);
            let b = Rect::new(r.x + r.w - 14.0 - (w + 16.0).max(30.0), mid - 11.0, (w + 16.0).max(30.0), 22.0);
            s.fill(s.snap_rect(b), 7.0, MINT.alpha(0.2))?;
            self.to_right(kit, s, &t.value, PILL, b.x + (b.w + w) / 2.0, y, 0.0, MINT)?;
            return self.to_right(kit, s, &t.label, face, r.x + 38.0 + kit.measure(&t.label, face), y, 0.0, WHITE);
        }
        if matches!(t.note, Note::Hot | Note::Charging | Note::Battery | Note::Low) {
            self.text_left(kit, s, &t.label, face, r.x + if t.note == Note::Hot { 14.0 } else { 38.0 }, y, 0.0, WHITE)?;
            self.to_right(kit, s, &t.value, face, r.x + r.w - 47.0, y, 0.0, tint)?;
            if t.note != Note::Hot && t.level > 0.0 {
                s.fill(s.snap_rect(Rect::new(r.x + r.w - 37.2, mid - 3.7, 20.4 * t.level, 7.4)), 2.0, tint)?;
            }
            // the page's battery outline
            let b = s.snap_rect(Rect::new(r.x + r.w - 40.0, r.y + r.h / 2.0 - 6.5, 26.0, 13.0));
            let thin = 1.0 / s.k;
            s.ring(kit, b, 4.5, b.inset(thin), 4.5 - thin, white(0.42))?;
            return s.fill(s.snap_rect(Rect::new(b.x + b.w + 2.0 - thin, b.y + 3.5 + thin, 2.0, 4.0)), 1.0, white(0.42));
        }
        self.to_right(kit, s, &t.label, face, r.x + 38.0 + kit.measure(&t.label, face), y, 0.0, ink)?;
        if matches!(t.note, Note::MicOff | Note::MicOn) {
            let small = Font { size: 12.0, weight: 500, ..face };
            return self.to_right(kit, s, &t.value, small, r.x + r.w - 14.0, r.y + (r.h - kit.line(small)) / 2.0, 0.0, DIM);
        }
        self.to_right(kit, s, &t.value, face, r.x + r.w - 14.0, y, 0.0, if matches!(t.note, Note::Caps | Note::NetOn) { tint } else { WHITE })
    }

    /// The code for the phone's camera, or what came from the phone.
    fn from_phone(&self, kit: &Kit, s: &Surface, r: Rect, t: &Toast) -> Result<()> {
        if let Some(code) = &t.code {
            let b = s.snap_rect(Rect::new(r.x + 16.0, r.y + 13.0, 118.0, 118.0));
            s.fill(b, 13.0, Rgba(255.0, 255.0, 254.0, 1.0))?; // QR stays white under every theme
            // whole pixels a square, so a camera sees sharp ones
            let cell = (b.w * s.k / (qr::N + 7) as f32).floor() / s.k;
            let edge = ((b.w - cell * qr::N as f32) / 2.0 * s.k).round() / s.k;
            for (y, row) in code.iter().enumerate() {
                let dark = |x: usize| x < qr::N && row >> (qr::N - 1 - x) & 1 != 0;
                for x in (0..qr::N).filter(|x| dark(*x) && (*x == 0 || !dark(x - 1))) {
                    let run = (x..).take_while(|x| dark(*x)).count();
                    s.fill(s.snap_rect(Rect::new(b.x + edge + x as f32 * cell, b.y + edge + y as f32 * cell, run as f32 * cell, cell)), 0.0, Rgba(11.0, 12.0, 16.0, 1.0))?;
                }
            }
            let x = r.x + 152.0;
            self.text_left(kit, s, &t.label, font(16.0, 650), x, r.y + 20.0, 0.0, WHITE)?;
            s.text(kit, "وجّه كاميرا الهاتف للكود.\nنفس شبكة الواي فاي بتاعة الكمبيوتر.", font(12.5, 400), x, r.y + 46.0, 18.0, r.w - 168.0, true, SOFT)?;
            let (b, small) = (choose_button(kit, r), font(12.0, 600));
            s.fill(s.snap_rect(b), 10.0, MINT)?;
            let mid = b.y + b.h / 2.0;
            self.text_left(kit, s, CHOOSE, PILL, b.x + 14.0, mid - kit.line(PILL) / 2.0, 0.0, Rgba(6.0, 38.0, 27.0, 1.0))?;
            let x = b.x + b.w + 14.0;
            s.fill(Rect::new(x, mid - 3.5, 7.0, 7.0), 3.5, MINT)?;
            return self.text_left(kit, s, &kit.cut(&t.value, small, r.x + r.w - x - 28.0, 1), small, x + 14.0, mid - kit.line(small) / 2.0, 0.0, MINT);
        }
        let mid = r.y + r.h / 2.0;
        let icon = if t.note == Note::Update { ARRIVE } else { kind_icon(t.kind) };
        s.icon(kit, icon, Rect::new(r.x + 16.0, mid - 11.0, 22.0, 22.0), S, MINT)?;
        let buttons = came_buttons(kit, r, t);
        for (i, (said, b)) in buttons.iter().enumerate() {
            let (back, c) = if i + 1 < buttons.len() { (white(0.12), WHITE) } else { (MINT, Rgba(6.0, 38.0, 27.0, 1.0)) };
            s.fill(s.snap_rect(*b), 10.0, back)?;
            self.text_left(kit, s, said, PILL, b.x + 13.0, mid - kit.line(PILL) / 2.0, 0.0, c)?;
        }
        let (x, room) = (r.x + 50.0, buttons[0].1.x - 12.0 - r.x - 50.0);
        self.text_left(kit, s, &kit.cut(&t.label, font(14.0, 600), room, 1), font(14.0, 600), x, mid - 18.5, 0.0, WHITE)?;
        let small = font(12.0, 400);
        // Arabic starts beside its icon too, as in the list
        if rtl(&t.value) && kit.measure(&t.value, small) <= room {
            return self.to_right(kit, s, &t.value, small, x + kit.measure(&t.value, small), mid + 1.5, 0.0, SOFT);
        }
        s.text(kit, &t.value, small, x, mid + 1.5, 0.0, room, false, SOFT)
    }

    /// The glass of a notification, `on` of it: a shade for the words, the app's light behind its icon and
    /// the shine of a thick edge. It lies on the island itself, so it reaches the edge while the words are
    /// still on their way.
    #[allow(clippy::too_many_arguments)]
    fn note_glass(kit: &Kit, s: &Surface, r: Rect, shape: Rect, round: f32, t: &Toast, on: f32) -> Result<()> {
        let c = t.color.unwrap_or(MINT);
        let white = |a: f32| white(a * on);
        let icon = if t.arabic() { r.x + r.w - 44.0 } else { r.x + 44.0 };
        s.fill(shape, round, Rgba(8.0, 10.0, 18.0, 0.14 * on))?;
        s.radial(shape, round, (icon, r.y + 46.0), (190.0, 120.0), &[(0.0, c.alpha(0.34)), (1.0, c.alpha(0.0))], on)?;
        s.linear(shape, round, r, 180.0, &[(0.0, white(0.08)), (0.45, white(0.0)), (0.75, white(0.0)), (1.0, white(0.08))])?;
        // the light goes round the rim: bright in two corners, almost gone between them
        let (from, to) = ((r.x, r.y + r.h), (r.x + r.w, r.y));
        // (in thin steps, so it fades inwards without a line of its own)
        for w in [7.0, 5.5, 4.0, 2.5] {
            s.rim_line(kit, shape, round, w, from, to, &[(0.0, white(0.05)), (0.3, white(0.0)), (0.7, white(0.0)), (1.0, white(0.04))])?;
        }
        s.rim_line(kit, shape, round, 1.4, from, to, &[(0.0, white(0.85)), (0.28, white(0.18)), (0.72, white(0.18)), (1.0, white(0.7))])
    }

    /// Another app's notification: its icon in a frame, who and what, and a button. An Arabic one is laid
    /// out from the right.
    fn notification(&self, kit: &Kit, s: &Surface, r: Rect, t: &Toast, came: Option<f32>) -> Result<()> {
        let c = t.color.unwrap_or(MINT);
        let arabic = t.arabic();
        // a box `w` wide that starts `x` from the side the reading starts at
        let place = |x: f32, w: f32| if arabic { r.x + r.w - x - w } else { r.x + x };
        // the frame and the icon in it
        let frame = s.snap_rect(Rect::new(place(13.0, 62.0), r.y + 15.0, 62.0, 62.0));
        s.fill(frame, 18.0, white(0.10))?;
        s.ring(kit, frame, 18.0, frame.inset(1.0), 17.0, white(0.2))?;
        let (cx, cy) = frame.center();
        // the icon pops up a little and the words rise after it (by whole pixels: they are drawn once)
        let on = |from: f32, curve| came.map_or(1.0, |c| bezier(curve, (c - from) / 0.42));
        let rise = |from: f32| s.snap(7.0 * (1.0 - on(from, crate::motion::OUT)));
        let was = s.scale_about(cx, cy, 0.7 + 0.3 * on(0.06, crate::motion::SPRING));
        match self.pic.as_ref().filter(|_| !t.plain) {
            Some(p) => s.image_rounded(&s.bitmap(p)?, s.snap_rect(Rect::new(cx - 21.0, cy - 21.0, 42.0, 42.0)), 10.0)?,
            None => s.icon(kit, BELL, Rect::new(cx - 14.0, cy - 14.0, 28.0, 28.0), S, c)?,
        }
        s.back(&was);
        let w = t.pill(kit);
        let pill = s.snap_rect(Rect::new(place(r.w - NOTE_END - w, w), r.y + 30.0, w, 32.0));
        s.fill(pill, 16.0, white(0.92))?;
        self.text_left(kit, s, &t.value, PILL, pill.x + 16.0, pill.y + (32.0 - kit.line(PILL)) / 2.0, 0.0, INK)?;
        // laid out for the size it grows to: its lines stay as they are on the way
        let (now, room) = (r.w - t.around(kit), t.size.0 - t.around(kit));
        if now <= 20.0 {
            return Ok(());
        }
        let x = place(NOTE_X, room);
        let body = if t.full { &t.body } else { &t.short };
        let n = if body.is_empty() { 0.0 } else { kit.lines(body, NOTE_TEXT, room) as f32 };
        let name = kit.line(NOTE_NAME);
        // one or two lines stand in the middle, beside the icon; more go on below
        let y = r.y + (92.0 - name - n.min(2.0) * NOTE_LINE) / 2.0;
        // the name starts where its words do, whichever way it is written
        let w = kit.measure(&t.title, NOTE_NAME).min(room);
        s.push_box(Rect::new(place(NOTE_X, now), r.y, now, r.h));
        let done = s.text(kit, &t.title, NOTE_NAME, if arabic { x + room - w } else { x }, y + rise(0.1), 0.0, w + 0.5, false, WHITE).and_then(|_| s.text(kit, body, NOTE_TEXT, x, y + name + rise(0.16), NOTE_LINE, room, true, if theme::now().is_none() { white(0.88) } else { WHITE }));
        s.pop_box();
        done
    }

    /// The next song's banner.
    fn peek(&mut self, kit: &Kit, s: &Surface, r: Rect, fr: &Frame, f: &Facts) -> Result<()> {
        if let Some((m, g)) = f.matches.as_ref().and_then(|m| Some((&m.big, m.goal.as_ref()?))) {
            let (x, total) = (r.x + 79.0, Font { size: 25.0, weight: 700, ..TIME });
            let side = &m.sides[g.side];
            // the score: home, the line between, away
            let said = [m.sides[0].score.to_string(), " - ".into(), m.sides[1].score.to_string()];
            let wide = [0, 1, 2].map(|i| kit.measure(&said[i], total));
            let left = r.x + r.w - 20.0 - wide.iter().sum::<f32>();
            if let Some(t) = fr.party {
                self.cheer(kit, s, r, side, t)?;
            }
            let come = fr.party.map_or(1.0, |t| (t - 1.6) / 0.3).clamp(0.0, 1.0);
            if come <= 0.0 {
                return Ok(());
            }
            s.push_opacity(r, come);
            self.crest(s, &side.id, r.x + 16.0, 14.0, true)?;
            self.text_left(kit, s, &format!("هدف · {}", g.at), font(10.5, 600), x, 11.387, 13.6, MINT)?;
            s.text(kit, &side.name, Font { spacing: -0.15, ..font(15.0, 600) }, x, 26.988, 18.75, left - x - 8.0, false, WHITE)?;
            s.text(kit, &g.by, font(12.5, 400), x, 47.737, 16.875, left - x - 8.0, false, SOFT)?;
            let (high, turn) = (kit.line(total), fr.party.map_or(1.0, |t| ((t - 1.95) / 0.45).clamp(0.0, 1.0)));
            let (y, turn) = ((r.h - high) / 2.0, 1.0 - (1.0 - turn).powi(3));
            let mut at = left;
            for i in 0..3 {
                if i == g.side * 2 && turn < 1.0 {
                    s.push_box(Rect::new(at, y, wide[i], high));
                    s.text(kit, &(side.score.max(1) - 1).to_string(), total, at, y - high * turn, 0.0, 1000.0, false, WHITE)?;
                    s.text(kit, &said[i], total, at, y + high * (1.0 - turn), 0.0, 1000.0, false, MINT.mix(WHITE, turn))?;
                    s.pop_box();
                } else {
                    s.text(kit, &said[i], total, at, y, 0.0, 1000.0, false, WHITE)?;
                }
                at += wide[i];
            }
            s.pop();
            return Ok(());
        }
        let a = s.snap_rect(Rect::new(r.x + 12.0, 11.0, 54.0, 54.0));
        s.shadow(kit, a, 16.0, false, Shadow { y: 6.0, blur: 18.0, spread: 0.0, color: black(0.45) })?;
        s.ring(kit, a.inset(-0.5), 16.5, a, 16.0, white(0.15))?;
        if !self.art.mid.px.is_empty() {
            let [.., mid] = self.arts(s, fr.peek != Layer::IN)?;
            s.image_rounded(&mid, a, 16.0)?;
        }
        let (x, w) = (r.x + 79.0, r.w - 141.0);
        let small = Font { spacing: 0.63, ..font(10.5, 600) };
        let now = if f.app.is_empty() { "بيشتغل دلوقتي".into() } else { format!("بيشتغل دلوقتي · {}", f.app) };
        self.text_left(kit, s, &kit.cut(&now, font(10.5, 600), w, 1), font(10.5, 600), x, 11.387, 13.6, MINT)?;
        s.text(kit, &f.title, Font { spacing: -0.15, ..font(15.0, 600) }, x, 26.988, 18.75, w, false, WHITE)?;
        s.text(kit, &f.artist, font(12.5, 400), x, 47.737, 16.875, w, false, SOFT)?;
        if fr.wave.is_some() || !f.playing {
            self.eq(s, r.x + r.w - 49.0, 29.0, BIG, fr.wave.filter(|_| f.playing), 5)?;
        }
        Ok(())
    }

    /// The card's own buttons, for drawing and for the mouse.
    pub fn card_hit(x: f32, y: f32) -> Option<Target> {
        let left = (WIN_W - card::WIDTH) / 2.0 + 22.0;
        [(Target::Close, left), (Target::Copy, left + 28.0)].into_iter().find(|(_, x0)| Rect::new(*x0, 12.0, 24.0, 24.0).has(x, y)).map(|(t, _)| t)
    }

    /// A verse, dhikr or du'a.
    fn reminder(&self, kit: &Kit, s: &Surface, r: Rect, fr: &Frame, f: &Facts, t: &Touch) -> Result<()> {
        let Some(c) = &self.card else { return Ok(()) };
        let color = c.item.kind.color();
        let (left, right) = (r.x + 22.0, r.x + r.w - 22.0);
        let small = font(12.0, 600);
        let w = 37.0 + kit.measure(c.item.label(), small);
        s.fill(s.snap_rect(Rect::new(right - w, 13.0, w, 22.0)), 11.0, color.alpha(0.14))?;
        s.icon(kit, MOON, Rect::new(right - 22.0, 18.0, 12.0, 12.0), S, color)?;
        self.to_right(kit, s, c.item.label(), small, right - 28.0, 24.0 - kit.line(small) / 2.0, 0.0, color)?;
        for (target, x, icon, side, w) in [(Target::Close, left, CROSS, 12.0, 2.4), (Target::Copy, left + 28.0, if f.copied { TICK } else { COPY }, 13.0, 2.0)] {
            let h = t.hover[target.index()];
            let b = Rect::new(x, 12.0, 24.0, 24.0);
            s.fill(s.snap_rect(b), 12.0, FILL_1.alpha(h))?;
            let c = if f.copied && target == Target::Copy { Rgba(48.0, 209.0, 88.0, 1.0) } else { DIM.mix(WHITE, h) };
            s.icon(kit, icon, b.inset((24.0 - side) / 2.0), Some(w), c)?;
        }
        // the words in the middle of what is left, whole device rows
        let y = 42.0 + (r.h - 80.0 - c.text_h) / 2.0;
        let at = ((left * s.k).trunc(), (y * s.k).round());
        for (m, c) in &c.marks {
            s.stamp(&m.a, m.w, m.h, (at.0 + m.x as f32, at.1 + m.y as f32), *c)?;
        }
        let from = font(11.5, 400);
        self.to_right(kit, s, &c.item.from, from, r.x + r.w / 2.0 + kit.measure(&c.item.from, from) / 2.0, r.h - 32.0, 0.0, SOFT)?;
        if let Some(p) = fr.left {
            let b = s.snap_rect(Self::time_rect(r));
            s.fill(b, 1.0, white(0.08))?;
            s.fill(Rect { w: b.w * p, ..b }, 1.0, color.alpha(if f.paused { 0.45 } else { 1.0 }))?;
        }
        Ok(())
    }

    fn time_rect(r: Rect) -> Rect {
        Rect::new(r.x + 30.0, r.h - 9.0, (r.w - 60.0).max(0.0), 2.0)
    }

    /// The card's running time, over a still card drawn without it: straight into the pixels, as the
    /// wave is. Gives back where it is.
    pub fn time_bar(&self, s: &Surface, fr: &Frame, p: Option<f32>) -> Rect {
        let b = s.snap_rect(Self::time_rect(Rect { x: s.snap(fr.rect().x), ..fr.rect() }));
        if let (Some(p), Some(c)) = (p, &self.card) {
            s.pill(b, (1.0, 1.0), white(0.08));
            s.pill(Rect { w: b.w * p, ..b }, (1.0, 1.0), c.item.kind.color());
        }
        b
    }

    fn empty(&self, kit: &Kit, s: &Surface, r: Rect) -> Result<()> {
        let mid = 54.0 + (r.h - 70.0).max(0.0) / 2.0;
        let x = r.x + 16.0;
        let b = s.snap_rect(Rect::new(x + 6.0, mid - 38.0, 76.0, 76.0));
        s.linear(b, 22.0, b, 145.0, &[(0.0, white(0.14)), (1.0, white(0.04))])?;
        s.ring(kit, b, 22.0, b.inset(0.5), 21.5, white(0.15))?;
        s.icon(kit, NOTE, Rect::new(x + 29.0, mid - 15.0, 30.0, 30.0), S, DIM)?;
        self.text_left(kit, s, "مفيش حاجة شغالة", Font { size: 15.0, weight: 600, spacing: -0.15, tabular: false, mono: false }, x + 98.0, mid - 27.25, 18.75, WHITE)?;
        s.text(kit, "شغّل أي حاجة في سبوتيفاي أو يوتيوب أو أي مشغّل وهتظهر هنا.", font(12.5, 400), x + 98.0, mid - 6.5, 16.875, r.w - 32.0 - 104.0, true, SOFT)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wave_starts_like_the_page() {
        // the page's bars at currentTime 0 (ref/out/open-playing.json)
        let w = wave(Some(0.0));
        assert!((w[0] - 0.28).abs() < 0.001 && (w[1] - 0.9705).abs() < 0.03 && (w[4] - 0.9961).abs() < 0.02, "{w:?}");
    }

    /// The pin made the top row fuller: the widest hour stays off the tabs, whichever is open.
    #[test]
    fn a_song_shows_on_every_closed_look() {
        unsafe { let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED); }
        let Some(kit) = kit_or_skip(1.25) else { return };
        let Some(s) = surface_or_skip(&kit, (WIN_W * 1.25) as i32, (WIN_H * 1.25) as i32, 1.25) else { return };
        let fr = Frame { compact: Layer::IN, ..crate::shots::still(COMPACT) };
        for look in ["classic", "eyes", "black", "ring", "cat", "sound", "match", "smoke", "colour"] {
            let f = Facts { face: Face::parse(look), has: true, playing: true, ..Default::default() };
            let (alone, beside) = (Scene::new().wave(&kit, &s, &fr, &f, None), Scene::new().wave(&kit, &s, &fr, &Facts { dot: 1.0, ..f }, None));
            assert!(alone.w > 20.0, "{look}");
            // the dot of the new notifications is never drawn over
            assert!(beside.w > 20.0 && beside.x + beside.w <= fr.rect().x + fr.rect().w - closed::DOT_IN - 4.0, "{look}");
        }
    }
    #[test]
    fn the_clock_has_room_beside_the_pin() {
        unsafe { let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED); }
        let Some(kit) = kit_or_skip(1.25) else { return };
        for tab in 0..TABS {
            let f = Facts { tab, time: "12:44 PM".into(), temp: Some("-17°".into()), matches: Some(Default::default()), inbox: Some(Default::default()), ..Default::default() };
            let p = Places::new(&kit, Rect::new(0.0, 0.0, OPEN.0, OPEN.1), &f, &tab_looks(tab));
            let end = p.seg.x + p.seg.w;
            assert!(p.temp.unwrap_or(p.clock) >= end + 7.0, "{}: {} {:?} {}", TAB_NAMES[tab], end, p.temp, p.clock);
            assert!(p.keep.x + p.keep.w <= p.gear.x && p.hit(&kit, &f, p.keep.center().0, p.keep.center().1) == Some(Target::Keep));
        }
    }

    /// Every square of the code is where a camera looks for it, sharp at every scale.
    #[test]
    fn the_code_is_drawn_sharp() {
        unsafe { let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED); }
        let code = qr::code("http://192.168.1.23:51234/0123456789abcdef").unwrap();
        for k in [1.0, 1.25, 1.5, 2.0] {
            let Some(kit) = kit_or_skip(k) else { return };
            let Some(s) = surface_or_skip(&kit, (WIN_W * k) as i32, (WIN_H * k) as i32, k) else { return };
            let f = Facts { toast: Toast { note: Note::Phone, code: Some(code), ..Default::default() }, ..Default::default() };
            let fr = Frame { toast: Layer::IN, ..crate::shots::still(CODE_CARD) };
            Scene::new().draw(&kit, &s, &fr, &f, &Touch::default()).unwrap();
            let (w, px) = (s.w as usize, s.pixels());
            let light = |x: usize, y: usize| px[(y * w + x) * 4 + 1];
            let (x0, y0) = (((WIN_W - 400.0) / 2.0 + 16.0) * k, 13.0 * k);
            // from inside the white, its first dark pixel
            let (x0, y0, room) = ((x0 + 6.0 * k) as usize, (y0 + 6.0 * k) as usize, (40.0 * k) as usize);
            let (fx, fy) = (y0..y0 + room).flat_map(|y| (x0..x0 + room).map(move |x| (x, y))).find(|(x, y)| light(*x, *y) < 100).unwrap();
            let cell = (118.0 * k / 36.0).floor() as usize;
            for (y, x) in (0..qr::N * cell).flat_map(|y| (0..qr::N * cell).map(move |x| (y, x))) {
                let dark = code[y / cell] >> (qr::N - 1 - x / cell) & 1 != 0;
                assert_eq!(light(fx + x, fy + y), if dark { 12 } else { 255 }, "{k}: {x} {y}");
            }
        }
    }
    #[test]
    fn every_card_shape_places_its_tabs() {
        // (3.6.53) each shape from Settings lays its tabs out inside its own open size,
        // and the mouse finds them there
        unsafe { let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED); }
        let Some(kit) = kit_or_skip(1.0) else { return };
        for shape in [Shape::Classic, Shape::Rail, Shape::Artwork, Shape::Narrow, Shape::Capsule, Shape::Split, Shape::Stack, Shape::Quiet, Shape::Dock] {
            let f = Facts { shape, time: "9:41 PM".into(), has: true, dur: 200.0, ..Default::default() };
            let size = shape.size(0);
            let r = Rect::new((WIN_W - size.0) / 2.0, 0.0, size.0, size.1);
            let p = Places::new(&kit, r, &f, &tab_looks(0));
            for i in [0, 1, RADIO, APPS] {
                let b = p.tabs[i];
                assert!(b.w > 0.0 && b.x >= r.x - 1.0 && b.x + b.w <= r.x + r.w + 1.0 && b.y + b.h <= r.h + 1.0, "{shape:?} tab {i}: {b:?} in {r:?}");
                let (cx, cy) = b.center();
                assert_eq!(p.hit(&kit, &f, cx, cy), Some(Target::Tab(i)), "{shape:?} tab {i}");
            }
            assert!(p.art.x >= r.x && p.art.x + p.art.w <= r.x + r.w + 1.0, "{shape:?} art {:?}", p.art);
        }
        assert_eq!(Shape::parse("m8"), Shape::Dock);
        assert_eq!(Shape::parse("nope"), Shape::Classic);
    }
    #[test]
    fn the_picker_layout_holds_its_rows() {
        let stations = (0..14)
            .map(|i| radio_tab::Station { id: format!("s{i}"), name: format!("محطة {i}"), url: String::new(), group: if i < 12 { radio_tab::SECTIONS[0].into() } else { radio_tab::SECTIONS[1].into() }, custom: false, hidden: false })
            .collect();
        let v = radio_tab::View { stations, picked: 0, enabled: true, ..Default::default() };
        let open = v.pick_open();
        let layout = pick_layout(&v, &open, false);
        assert_eq!(layout.len(), 9 + 12);
        for (_, b) in &layout {
            assert!(b.x >= 14.0 && b.x + b.w <= PICK_W - 14.0 && b.h >= 40.0, "{b:?}");
            assert!(pick_heart(*b).x + pick_heart(*b).w < b.x + b.w - 44.0);
        }
        // shut sections take only their pill; the list still scrolls when one is open
        assert!(pick_scroll_max(&v, &open, false) > 0.0);
        assert_eq!(pick_scroll_max(&v, &[false; 9], false), 0.0);
        assert!(pick_filter().x + pick_filter().w < PICK_W - 140.0);
        assert!(pick_add().x > pick_manage().x + pick_manage().w);
        assert!(pick_save().y + pick_save().h < PICK_H);
    }
    #[test]
    fn favourite_chips_stand_under_the_player() {
        let stations = (0..8)
            .map(|i| radio_tab::Station { id: format!("s{i}"), name: format!("محطة {i}"), url: String::new(), group: radio_tab::SECTIONS[0].into(), custom: false, hidden: false })
            .collect();
        let v = radio_tab::View { stations, picked: 0, enabled: true, favourites: (0..8).map(|i| format!("s{i}")).collect(), ..Default::default() };
        for i in 0..RADIO_FAVS {
            let b = radio_fav(16.0, i);
            assert!(b.x >= 16.0 && b.x + b.w <= 484.0 && b.y >= RADIO_TOP && b.y + b.h <= 250.0, "{b:?}");
            let (cx, cy) = b.center();
            assert_eq!(radio_hit(16.0, &v, cx, cy), Some(Target::RadioFav(i)));
        }
        // the first favourite stands at the right, as Arabic reads
        assert!(radio_fav(16.0, 0).x > radio_fav(16.0, 2).x);
        assert_eq!(v.last(), 2);
        // no favourites: the empty panel opens the stations window
        let v = radio_tab::View { enabled: true, ..v };
        let v = radio_tab::View { favourites: vec![], ..v };
        let (cx, cy) = radio_fav_empty(16.0).center();
        assert_eq!(radio_hit(16.0, &v, cx, cy), Some(Target::RadioOpen));
    }
    #[test]
    fn the_volume_line_is_the_sliders_never_a_drag() {
        // (3.6.58) Ahmed, in the rail shape: dragging the radio volume moved the
        // island and the value jumped between spots — the maths used the classic
        // card's left while the rail draws it 26px further left, and the press
        // only counted on the thin track itself.
        let v = radio_tab::View { stations: vec![radio_tab::Station { id: "a".into(), name: "محطة".into(), url: String::new(), group: radio_tab::SECTIONS[0].into(), custom: false, hidden: false }], picked: 0, enabled: true, ..Default::default() };
        for shape in [Shape::Classic, Shape::Rail, Shape::Capsule, Shape::Dock, Shape::Quiet] {
            let x0 = radio_left(shape);
            let (vx, vy, vw) = radio_vol(x0);
            // every spot on and around the track is the slider's
            for x in [vx - 20.0, vx, vx + vw / 3.0, vx + vw / 2.0, vx + vw, vx + vw + 8.0] {
                assert_eq!(radio_hit(x0, &v, x, vy), Some(Target::RadioVol), "{shape:?} at {x}");
                assert_eq!(radio_hit(x0, &v, x, vy - 12.0), Some(Target::RadioVol), "{shape:?} above {x}");
            }
            // and the value follows the mouse continuously, end to end
            assert_eq!(radio_along(x0, vx), 0.0);
            assert_eq!(radio_along(x0, vx + vw), 1.0);
            let mut last = -1.0;
            for i in 0..=20 {
                let at = radio_along(x0, vx + vw * i as f32 / 20.0);
                assert!(at > last && (at - i as f32 / 20.0).abs() < 0.001, "{shape:?} step {i}: {at}");
                last = at;
            }
        }
        // the rail really does draw the card further left than classic
        assert!(radio_left(Shape::Rail) < radio_left(Shape::Classic) - 20.0);
    }
    #[test]
    fn times() {
        assert_eq!((fmt(83.9), fmt(3723.0), fmt(-1.0)), ("1:23".into(), "1:02:03".into(), "0:00".into()));
    }
}

/// The radio card's artwork (3.6.57): a mosque at night drawn with the island's own
/// shapes — crescent, dome, two minarets over a deep gradient in the theme's accent.
/// No borrowed picture and no station's logo.
fn mosque_tile(kit: &Kit, s: &Surface, b: Rect) -> Result<()> {
    let night = Rgba(10.0, 18.0, 38.0, 1.0);
    s.linear(s.snap_rect(b), 16.0, b, 160.0, &[(0.0, night.mix(MINT, 0.30)), (0.65, night), (1.0, Rgba(24.0, 16.0, 34.0, 1.0))])?;
    s.push_clip(kit, b, 16.0)?;
    // stars
    for (x, y, d) in [(0.16, 0.18, 2.0), (0.34, 0.10, 1.6), (0.58, 0.22, 1.8), (0.82, 0.38, 1.6), (0.24, 0.36, 1.4)] {
        s.fill(Rect::new(b.x + b.w * x, b.y + b.h * y, d, d), d / 2.0, white(0.75))?;
    }
    s.icon(kit, CRESCENT, Rect::new(b.x + b.w * 0.60, b.y + b.h * 0.08, 20.0, 20.0), None, GOLD.alpha(0.95))?;
    let ink = Rgba(6.0, 10.0, 22.0, 0.92);
    let ground = b.y + b.h * 0.86;
    // the dome and its finial
    s.fill(Rect::new(b.x + b.w * 0.30, ground - b.h * 0.34, b.w * 0.40, b.h * 0.40), b.w * 0.20, ink)?;
    s.fill(Rect::new(b.x + b.w * 0.485, ground - b.h * 0.46, 2.0, b.h * 0.14), 1.0, ink)?;
    s.fill(Rect::new(b.x + b.w * 0.465, ground - b.h * 0.50, 4.5, 4.5), 2.25, GOLD.alpha(0.9))?;
    // two minarets
    for x in [0.14, 0.80] {
        s.fill(Rect::new(b.x + b.w * x, ground - b.h * 0.52, b.w * 0.07, b.h * 0.52), 2.0, ink)?;
        s.fill(Rect::new(b.x + b.w * x - 1.5, ground - b.h * 0.60, b.w * 0.07 + 3.0, b.h * 0.10), 3.0, ink)?;
        s.fill(Rect::new(b.x + b.w * (x + 0.02), ground - b.h * 0.38, 3.0, 5.0), 1.5, GOLD.alpha(0.85))?;
    }
    // lit windows and the ground
    for x in [0.40, 0.485, 0.57] {
        s.fill(Rect::new(b.x + b.w * x, ground - b.h * 0.20, 4.0, 7.0), 2.0, GOLD.alpha(0.9))?;
    }
    s.fill(Rect::new(b.x, ground, b.w, b.h), 0.0, ink)?;
    s.pop();
    s.ring(kit, b, 16.0, b.inset(1.0), 15.0, white(0.16))
}

/// The waveform's bars in `w`: heights from a few slow sines while a station plays,
/// low and even while it waits. Tasteful motion, not a pretend level meter.
fn radio_bars(s: &Surface, w: Rect, t: Option<f32>, c: Rgba) {
    let n = 36usize;
    let step = w.w / n as f32;
    for i in 0..n {
        let k = match t {
            Some(t) => {
                let x = i as f32;
                let v = 0.45 + 0.30 * (t * 2.1 + x * 0.55).sin() + 0.25 * (t * 3.7 + x * 1.13).sin();
                v.clamp(0.12, 1.0)
            }
            None => 0.22 + 0.10 * ((i as f32 * 0.9).sin() * 0.5 + 0.5),
        };
        let h = (w.h * k).max(3.0);
        let _ = s.fill(Rect::new(w.x + i as f32 * step + 1.0, w.y + w.h - h, step - 2.5, h), 1.5, c.alpha(0.55 + 0.45 * k));
    }
}

/// A station's round emblem in the picker: its first distinctive letter in the theme's
/// accent — drawn here, never a copied logo.
fn station_emblem(kit: &Kit, s: &Surface, name: &str, b: Rect, lit: bool) -> Result<()> {
    s.fill(s.snap_rect(b), b.w / 2.0, MINT.alpha(if lit { 0.30 } else { 0.16 }))?;
    s.ring(kit, b, b.w / 2.0, b.inset(1.0), b.w / 2.0 - 1.0, MINT.alpha(if lit { 0.75 } else { 0.45 }))?;
    let word = name.split_whitespace().find(|w| !matches!(*w, "إذاعة" | "راديو" | "أذكار" | "سورة")).unwrap_or(name);
    let letter: String = word.chars().take(1).collect();
    let f = font(14.0, 700);
    let x = b.x + (b.w - kit.measure(&letter, f)) / 2.0;
    // Arabic reads right-aligned in its box: hand the text a box ending at the letter's right
    s.text(kit, &letter, f, x + kit.measure(&letter, f) - 1000.0, b.y + (b.h - kit.line(f)) / 2.0, 0.0, 1000.0, false, MINT)
}

/// The stations window beside the island (3.6.57, Ahmed's exact structure):
/// «محطات راديو إسلامي» with the heart filter and a hide button, his nine sections
/// as large pills that expand and collapse independently, station rows with the
/// emblem at the right, the name, «تعمل الآن» on the playing one and play at the
/// left, and a footer: «+ إضافة محطة» and «إدارة المحطات» — both real: he can add
/// a station to any section, edit or remove his own, and hide built-ins.
pub const PICK_W: f32 = 344.0;
pub const PICK_H: f32 = 564.0;
const PICK_TOP: f32 = 64.0;
const PICK_VIEW_H: f32 = 432.0;
const PICK_HEAD_H: f32 = 40.0;
const PICK_ROW_H: f32 = 46.0;

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum PickMode {
    #[default]
    List,
    /// adding a station, or editing one of his own
    Form,
    Manage,
}

/// The add/edit form's state.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct PickForm {
    pub name: String,
    pub url: String,
    /// its section, a place in radio_tab::SECTIONS
    pub section: usize,
    /// 0 the name, 1 the stream address
    pub field: u8,
    pub error: String,
    /// the station being edited, when it is not a new one
    pub editing: Option<String>,
}

/// Everything the stations window shows, as the picker window keeps it.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct PickUi {
    pub mode: PickMode,
    pub open: Vec<bool>,
    pub favourites_only: bool,
    pub scroll: f32,
    pub hover: Option<radio_tab::PickRow>,
    pub manage_scroll: f32,
    pub manage_hover: Option<usize>,
    pub form: PickForm,
}

/// The heart filter pill in the header.
pub fn pick_filter() -> Rect {
    Rect::new(48.0, 15.0, 84.0, 32.0)
}
/// The hide button in the header: the window goes away, «الإذاعات» brings it back.
pub fn pick_hide() -> Rect {
    Rect::new(12.0, 15.0, 32.0, 32.0)
}
/// «+ إضافة محطة» in the footer (the right one, as Arabic reads).
pub fn pick_add() -> Rect {
    Rect::new(PICK_W - 14.0 - 152.0, 512.0, 152.0, 36.0)
}
/// «إدارة المحطات» in the footer.
pub fn pick_manage() -> Rect {
    Rect::new(14.0, 512.0, 152.0, 36.0)
}
/// The back pill in the form and manage headers.
pub fn pick_back() -> Rect {
    Rect::new(14.0, 15.0, 76.0, 32.0)
}
pub fn pick_field_name() -> Rect {
    Rect::new(16.0, 108.0, PICK_W - 32.0, 42.0)
}
pub fn pick_field_url() -> Rect {
    Rect::new(16.0, 188.0, PICK_W - 32.0, 42.0)
}
pub fn pick_section_btn() -> Rect {
    Rect::new(16.0, 262.0, PICK_W - 32.0, 42.0)
}
pub fn pick_save() -> Rect {
    Rect::new(PICK_W - 16.0 - 152.0, 356.0, 152.0, 40.0)
}
pub fn pick_cancel() -> Rect {
    Rect::new(16.0, 356.0, 152.0, 40.0)
}

/// Every line's place, from the top of the list: section pills and station rows.
pub fn pick_layout(v: &radio_tab::View, open: &[bool], favourites_only: bool) -> Vec<(radio_tab::PickRow, Rect)> {
    let mut y = 0.0;
    v.pick_rows(open, favourites_only)
        .into_iter()
        .map(|row| {
            let (h, gap) = match row {
                radio_tab::PickRow::Head(_) => (PICK_HEAD_H, 8.0),
                radio_tab::PickRow::Station(_) => (PICK_ROW_H, 4.0),
                radio_tab::PickRow::Empty(_) => (34.0, 4.0),
            };
            let b = Rect::new(14.0, y, PICK_W - 28.0, h);
            y += h + gap;
            (row, b)
        })
        .collect()
}

/// How far the picker's list can scroll.
pub fn pick_scroll_max(v: &radio_tab::View, open: &[bool], favourites_only: bool) -> f32 {
    let total = pick_layout(v, open, favourites_only).last().map_or(0.0, |(_, b)| b.y + b.h + 6.0);
    (total - PICK_VIEW_H).max(0.0)
}

/// A station row's heart, inside its row.
pub fn pick_heart(row: Rect) -> Rect {
    Rect::new(row.x + 42.0, row.y + (row.h - 24.0) / 2.0, 24.0, 24.0)
}

/// The manage list: every station, hidden ones too, in section order.
pub fn manage_layout(v: &radio_tab::View) -> Vec<Rect> {
    (0..v.all_stations.len()).map(|i| Rect::new(14.0, i as f32 * 50.0, PICK_W - 28.0, 46.0)).collect()
}
pub fn manage_scroll_max(v: &radio_tab::View) -> f32 {
    (v.all_stations.len() as f32 * 50.0 - PICK_VIEW_H).max(0.0)
}
/// A manage row's first button (تعديل for his own, إخفاء/إظهار for a built-in).
pub fn manage_first(row: Rect, custom: bool) -> Rect {
    if custom { Rect::new(row.x + 66.0, row.y + 9.0, 54.0, 28.0) } else { Rect::new(row.x + 8.0, row.y + 9.0, 64.0, 28.0) }
}
/// A manage row's second button (حذف, his own stations only).
pub fn manage_second(row: Rect) -> Rect {
    Rect::new(row.x + 8.0, row.y + 9.0, 54.0, 28.0)
}

fn pick_pill(kit: &Kit, s: &Surface, b: Rect, label: &str, lit: bool, danger: bool) -> Result<()> {
    let c = if danger { RED } else { MINT };
    s.fill(s.snap_rect(b), b.h / 2.0, c.alpha(if lit { 0.34 } else { 0.16 }))?;
    s.ring(kit, b, b.h / 2.0, b.inset(1.0), b.h / 2.0 - 1.0, c.alpha(0.55))?;
    let f = font(12.5, 700);
    let label = kit.cut(label, f, b.w - 16.0, 1);
    s.text(kit, &label, f, b.x + (b.w + kit.measure(&label, f)) / 2.0 - 1000.0, b.y + (b.h - kit.line(f)) / 2.0, 0.0, 1000.0, false, if danger { RED } else { WHITE })
}

pub fn draw_station_picker(kit: &Kit, s: &Surface, v: &radio_tab::View, ui: &PickUi) -> Result<()> {
    let all = Rect::new(0.0, 0.0, PICK_W, PICK_H);
    s.begin();
    s.shadow(kit, all.inset(6.0), 22.0, false, Shadow { y: 10.0, blur: 28.0, spread: 0.0, color: black(0.42) })?;
    theme::raw(|| s.fill(s.snap_rect(all.inset(6.0)), 22.0, theme::tone().unwrap_or(Rgba(20.0, 26.0, 28.0, 0.99))))?;
    s.ring(kit, all.inset(6.0), 22.0, all.inset(7.0), 21.0, white(0.14))?;
    match ui.mode {
        PickMode::List => pick_list(kit, s, v, ui)?,
        PickMode::Form => pick_form(kit, s, ui)?,
        PickMode::Manage => pick_manage_list(kit, s, v, ui)?,
    }
    s.end()
}

fn pick_header(kit: &Kit, s: &Surface, title: &str, sub: &str) -> Result<()> {
    let tile = Rect::new(PICK_W - 16.0 - 38.0, 13.0, 38.0, 38.0);
    s.fill(s.snap_rect(tile), 12.0, MINT.alpha(0.22))?;
    s.ring(kit, tile, 12.0, tile.inset(1.0), 11.0, MINT.alpha(0.55))?;
    s.icon(kit, RADIO_ICON, tile.inset(8.0), S, MINT)?;
    let f = font(16.0, 700);
    s.text(kit, title, f, tile.x - 10.0 - 1000.0, 14.0, 0.0, 1000.0, false, WHITE)?;
    if !sub.is_empty() {
        s.text(kit, sub, font(11.5, 500), tile.x - 10.0 - 1000.0, 14.0 + kit.line(f) + 1.0, 0.0, 1000.0, false, DIM)?;
    }
    Ok(())
}

fn pick_list(kit: &Kit, s: &Surface, v: &radio_tab::View, ui: &PickUi) -> Result<()> {
    let (open, favourites_only, scroll, hover) = (&ui.open, ui.favourites_only, ui.scroll, ui.hover);
    pick_header(kit, s, "محطات راديو إسلامي", &format!("{} محطة · {} أقسام", v.stations.len(), radio_tab::SECTIONS.len()))?;
    // the heart filter and the hide button at the left
    let fb = pick_filter();
    s.fill(s.snap_rect(fb), 16.0, if favourites_only { RED.alpha(0.22) } else { FILL_1.alpha(0.8) })?;
    s.ring(kit, fb, 16.0, fb.inset(1.0), 15.0, if favourites_only { RED.alpha(0.65) } else { white(0.14) })?;
    s.icon(kit, HEART, Rect::new(fb.x + 8.0, fb.y + 8.0, 16.0, 16.0), if favourites_only { None } else { S }, if favourites_only { RED } else { SOFT })?;
    let ff = font(12.5, 700);
    s.text(kit, "المفضلة", ff, fb.x + fb.w - 8.0 - 1000.0, fb.y + (fb.h - kit.line(ff)) / 2.0, 0.0, 1000.0, false, if favourites_only { RED } else { SOFT })?;
    let hb = pick_hide();
    s.fill(s.snap_rect(hb), 16.0, FILL_1.alpha(0.8))?;
    s.ring(kit, hb, 16.0, hb.inset(1.0), 15.0, white(0.14))?;
    s.icon(kit, CHEVRON, hb.inset(8.0), Some(2.4), SOFT)?;
    // the list
    let view = Rect::new(6.0, PICK_TOP, PICK_W - 12.0, PICK_VIEW_H);
    let layout = pick_layout(v, open, favourites_only);
    if layout.is_empty() {
        let f = font(13.0, 600);
        let said = kit.cut("لسه مفيش محطات مفضلة — دوس على القلب جنب أي محطة", f, PICK_W - 48.0, 1);
        s.text(kit, &said, f, PICK_W / 2.0 + kit.measure(&said, f) / 2.0 - 1000.0, PICK_TOP + 60.0, 0.0, 1000.0, false, SOFT)?;
    }
    s.push_box(view);
    let sections = v.sections();
    for (row, place) in &layout {
        let b = Rect { y: PICK_TOP + place.y - scroll, ..*place };
        if b.y + b.h < PICK_TOP || b.y > PICK_TOP + PICK_VIEW_H {
            continue;
        }
        match row {
            radio_tab::PickRow::Head(si) => {
                let (name, list) = &sections[*si];
                let is_open = open.get(*si).copied().unwrap_or(false);
                let hot = hover == Some(*row);
                s.fill(s.snap_rect(b), 20.0, MINT.alpha(if is_open { 0.30 } else { 0.16 } + if hot { 0.08 } else { 0.0 }))?;
                s.ring(kit, b, 20.0, b.inset(1.0), 19.0, MINT.alpha(if is_open { 0.65 } else { 0.40 }))?;
                let ch = Rect::new(b.x + 12.0, b.y + (b.h - 18.0) / 2.0, 18.0, 18.0);
                if is_open {
                    s.icon(kit, CHEVRON, ch, Some(2.4), MINT)?;
                } else {
                    let was = s.turn_about(b.x + 21.0, b.y + b.h / 2.0, -std::f32::consts::FRAC_PI_2);
                    s.icon(kit, CHEVRON, ch, Some(2.4), MINT)?;
                    s.back(&was);
                }
                let count = format!("{}", list.len());
                let cf = font(11.5, 700);
                s.text(kit, &count, cf, b.x + 40.0, b.y + (b.h - kit.line(cf)) / 2.0, 0.0, 40.0, false, MINT)?;
                let f = font(15.0, 700);
                let name = kit.cut(name, f, b.w - 110.0, 1);
                s.text(kit, &name, f, b.x + b.w - 18.0 - 1000.0, b.y + (b.h - kit.line(f)) / 2.0, 0.0, 1000.0, false, WHITE)?;
            }
            radio_tab::PickRow::Empty(_) => {
                let f = font(12.0, 500);
                let said = "مفيش محطات هنا لسه — ضيف محطة من «+ إضافة محطة»";
                let said = kit.cut(said, f, b.w - 36.0, 1);
                s.text(kit, &said, f, b.x + b.w - 18.0 - 1000.0, b.y + (b.h - kit.line(f)) / 2.0, 0.0, 1000.0, false, DIM)?;
            }
            radio_tab::PickRow::Station(n) => {
                let st = &v.stations[*n];
                let picked = *n == v.picked;
                let playing = v.playing == Some(*n) && v.error.is_none();
                let hot = hover == Some(*row);
                if picked {
                    s.fill(s.snap_rect(b), 14.0, MINT.alpha(0.20))?;
                    s.ring(kit, b, 14.0, b.inset(1.0), 13.0, MINT.alpha(0.60))?;
                } else if hot {
                    s.fill(s.snap_rect(b), 14.0, FILL_1)?;
                }
                let logo = Rect::new(b.x + b.w - 10.0 - 34.0, b.y + (b.h - 34.0) / 2.0, 34.0, 34.0);
                station_emblem(kit, s, &st.name, logo, picked || playing)?;
                let f = font(13.5, if picked { 700 } else { 500 });
                let name = kit.cut(&st.name, f, logo.x - 10.0 - (b.x + 74.0), 1);
                let name_y = if playing { b.y + 6.0 } else { b.y + (b.h - kit.line(f)) / 2.0 };
                s.text(kit, &name, f, logo.x - 10.0 - 1000.0, name_y, 0.0, 1000.0, false, if playing { MINT } else if picked { WHITE } else { SOFT })?;
                if playing {
                    let lf = font(11.0, 700);
                    s.fill(Rect::new(logo.x - 10.0 - kit.measure("تعمل الآن", lf) - 14.0, name_y + kit.line(f) + 4.0, 6.0, 6.0), 3.0, MINT)?;
                    s.text(kit, "تعمل الآن", lf, logo.x - 10.0 - 1000.0, name_y + kit.line(f) + 1.0, 0.0, 1000.0, false, MINT)?;
                }
                let hb = pick_heart(b);
                let fav = v.is_favourite(*n);
                s.icon(kit, HEART, hb.inset(4.0), if fav { None } else { S }, if fav { RED } else { DIM })?;
                let pb = Rect::new(b.x + 8.0, b.y + (b.h - 28.0) / 2.0, 28.0, 28.0);
                s.fill(s.snap_rect(pb), 14.0, MINT.alpha(if playing { 0.34 } else if picked { 0.24 } else { 0.14 }))?;
                s.ring(kit, pb, 14.0, pb.inset(1.0), 13.0, MINT.alpha(0.50))?;
                if playing {
                    for (i, k) in [0.55f32, 1.0, 0.75].iter().enumerate() {
                        let h = 12.0 * k;
                        s.fill(Rect::new(pb.x + 8.0 + i as f32 * 5.0, pb.y + (28.0 - h) / 2.0, 3.0, h), 1.5, MINT)?;
                    }
                } else {
                    s.icon(kit, PLAY, pb.inset(7.0), None, MINT)?;
                }
            }
        }
    }
    s.pop_box();
    scrollbar(s, Rect::new(8.0, PICK_TOP, 8.0, PICK_VIEW_H), pick_scroll_max(v, open, favourites_only), scroll)?;
    pick_pill(kit, s, pick_add(), "+ إضافة محطة", true, false)?;
    pick_pill(kit, s, pick_manage(), "إدارة المحطات", false, false)?;
    Ok(())
}

fn pick_form(kit: &Kit, s: &Surface, ui: &PickUi) -> Result<()> {
    let form = &ui.form;
    pick_header(kit, s, if form.editing.is_some() { "تعديل محطة" } else { "إضافة محطة جديدة" }, "الاسم ورابط البث والقسم")?;
    pick_pill(kit, s, pick_back(), "رجوع", false, false)?;
    for (label, b, value, hint, field) in [
        ("اسم المحطة", pick_field_name(), &form.name, "مثال: إذاعة نور الإسلام", 0u8),
        ("رابط البث", pick_field_url(), &form.url, "https://…/stream.mp3", 1u8),
    ] {
        let lf = font(12.5, 700);
        s.text(kit, label, lf, b.x + b.w - 4.0 - 1000.0, b.y - 24.0, 0.0, 1000.0, false, SOFT)?;
        let lit = form.field == field;
        s.fill(s.snap_rect(b), 14.0, FILL_1.alpha(if lit { 1.0 } else { 0.6 }))?;
        s.ring(kit, b, 14.0, b.inset(1.0), 13.0, if lit { MINT.alpha(0.7) } else { white(0.14) })?;
        let f = font(13.5, 500);
        if value.is_empty() {
            s.text(kit, hint, f, b.x + b.w - 14.0 - 1000.0, b.y + (b.h - kit.line(f)) / 2.0, 0.0, 1000.0, false, DIM)?;
        } else if field == 1 {
            // a stream address reads left to right; show its tail when it is long
            let shown = kit.cut(value, f, b.w - 28.0, 1);
            s.text(kit, &shown, f, b.x + 14.0, b.y + (b.h - kit.line(f)) / 2.0, 0.0, b.w - 28.0, false, WHITE)?;
        } else {
            let shown = kit.cut(value, f, b.w - 28.0, 1);
            s.text(kit, &shown, f, b.x + b.w - 14.0 - 1000.0, b.y + (b.h - kit.line(f)) / 2.0, 0.0, 1000.0, false, WHITE)?;
        }
        if lit {
            s.fill(Rect::new(if field == 1 { b.x + 14.0 + kit.measure(value, f).min(b.w - 32.0) } else { b.x + b.w - 14.0 - kit.measure(value, f).min(b.w - 32.0) - 2.0 }, b.y + 11.0, 2.0, 20.0), 1.0, MINT)?;
        }
    }
    let lf = font(12.5, 700);
    s.text(kit, "القسم", lf, PICK_W - 20.0 - 1000.0, pick_section_btn().y - 24.0, 0.0, 1000.0, false, SOFT)?;
    let sb = pick_section_btn();
    s.fill(s.snap_rect(sb), 14.0, MINT.alpha(0.16))?;
    s.ring(kit, sb, 14.0, sb.inset(1.0), 13.0, MINT.alpha(0.5))?;
    let f = font(14.0, 700);
    s.text(kit, radio_tab::SECTIONS[form.section.min(8)], f, sb.x + sb.w - 16.0 - 1000.0, sb.y + (sb.h - kit.line(f)) / 2.0, 0.0, 1000.0, false, WHITE)?;
    let was = s.turn_about(sb.x + 24.0, sb.y + sb.h / 2.0, -std::f32::consts::FRAC_PI_2);
    s.icon(kit, CHEVRON, Rect::new(sb.x + 15.0, sb.y + (sb.h - 18.0) / 2.0, 18.0, 18.0), Some(2.4), MINT)?;
    s.back(&was);
    if !form.error.is_empty() {
        let f = font(12.5, 600);
        s.text(kit, &form.error, f, PICK_W - 20.0 - 1000.0, 318.0, 0.0, 1000.0, false, RED)?;
    }
    pick_pill(kit, s, pick_save(), "حفظ المحطة", true, false)?;
    pick_pill(kit, s, pick_cancel(), "إلغاء", false, false)?;
    Ok(())
}

fn pick_manage_list(kit: &Kit, s: &Surface, v: &radio_tab::View, ui: &PickUi) -> Result<()> {
    pick_header(kit, s, "إدارة المحطات", "محطاتك تتعدل وتتمسح · الجاهزة تتخفى")?;
    pick_pill(kit, s, pick_back(), "رجوع", false, false)?;
    let view = Rect::new(6.0, PICK_TOP, PICK_W - 12.0, PICK_VIEW_H);
    s.push_box(view);
    for (i, place) in manage_layout(v).iter().enumerate() {
        let b = Rect { y: PICK_TOP + place.y - ui.manage_scroll, ..*place };
        if b.y + b.h < PICK_TOP || b.y > PICK_TOP + PICK_VIEW_H {
            continue;
        }
        let st = &v.all_stations[i];
        if ui.manage_hover == Some(i) {
            s.fill(s.snap_rect(b), 14.0, FILL_1)?;
        }
        let logo = Rect::new(b.x + b.w - 10.0 - 34.0, b.y + (b.h - 34.0) / 2.0, 34.0, 34.0);
        station_emblem(kit, s, &st.name, logo, st.custom)?;
        let f = font(13.0, 600);
        let room = logo.x - 10.0 - (b.x + 132.0);
        let name = kit.cut(&st.name, f, room, 1);
        s.text(kit, &name, f, logo.x - 10.0 - 1000.0, b.y + 6.0, 0.0, 1000.0, false, if st.hidden { DIM } else { WHITE })?;
        let sf = font(11.0, 500);
        let sub = if st.hidden { format!("{} · مخفية", st.group) } else if st.custom { format!("{} · محطتك", st.group) } else { st.group.clone() };
        let sub = kit.cut(&sub, sf, room, 1);
        s.text(kit, &sub, sf, logo.x - 10.0 - 1000.0, b.y + 6.0 + kit.line(f) + 1.0, 0.0, 1000.0, false, if st.hidden { RED.alpha(0.8) } else { DIM })?;
        if st.custom {
            pick_pill(kit, s, manage_first(b, true), "تعديل", false, false)?;
            pick_pill(kit, s, manage_second(b), "حذف", false, true)?;
        } else {
            pick_pill(kit, s, manage_first(b, false), if st.hidden { "إظهار" } else { "إخفاء" }, st.hidden, false)?;
        }
    }
    s.pop_box();
    scrollbar(s, Rect::new(8.0, PICK_TOP, 8.0, PICK_VIEW_H), manage_scroll_max(v), ui.manage_scroll)?;
    pick_pill(kit, s, pick_add(), "+ إضافة محطة", true, false)?;
    let hint = font(11.0, 500);
    let said = "Esc للإغلاق";
    s.text(kit, said, hint, 14.0 + 76.0 - 1000.0, 512.0 + (36.0 - kit.line(hint)) / 2.0, 0.0, 1000.0, false, DIM)?;
    Ok(())
}
