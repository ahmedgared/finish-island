//! The other looks of the island, read from the page's own themes.css: its surface, outline, still
//! decoration and colours. The default look (Liquid) is drawn by scene.rs itself, untouched by this.
//! shortcut: a theme here dresses the compact island (500 x 260); in the page the other themes also
//! keep the older, wider layout. Give them one of their own if somebody misses it.
use std::{cell::{Cell, RefCell}, rc::Rc};

use crate::{fx, paint::*};

/// A length: so many px, or a part of the box.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Len {
    Px(f32),
    Part(f32),
}
impl Len {
    fn of(self, whole: f32) -> f32 {
        match self {
            Len::Px(v) => v,
            Len::Part(v) => v * whole,
        }
    }
}

/// One layer of a CSS background.
#[derive(Clone, PartialEq, Debug)]
enum Coat {
    Flat(Rgba),
    /// linear-gradient(180deg, ...)
    Down(Vec<(f32, Rgba)>),
    /// linear-gradient(0deg, colour Npx, transparent Npx): a band at the bottom
    Band(f32, Rgba),
    /// radial-gradient(w h at x y, ...)
    Light([Len; 4], Vec<(f32, Rgba)>),
}

#[derive(Clone, Default, Debug)]
pub struct Theme {
    pub glass: bool,
    pub light: bool,
    pub mono: bool,
    pub ears: bool,
    /// Madar: mint in the prayer card, and a dark box behind the open tab
    mint: bool,
    pub radius: Option<f32>,
    /// over the glass: closed and open
    pub tint: [Rgba; 2],
    pub line: Rgba,
    pub line_w: f32,
    /// moves with the song: the effect under its words while it is open
    pub live: Option<fx::Kind>,
    /// a moving theme's: the light around the island, and the play button's two colours
    pub glow: Rgba,
    pub play: [Rgba; 2],
    text: Rgba,
    soft: Rgba,
    /// a photo layer in the sheet (CR7's Cristiano, an imported theme's picture):
    /// the image bytes (3.6.57), drawn fitted to the island in scene.rs (3.6.59)
    photo: Option<Vec<u8>>,
    /// where the picture's subject stands (0..1 across, 0..1 down): --th-img-pos.
    /// A centre crop of CR7's banner cut his face off the closed capsule and left a
    /// dark slice; the crop now follows the subject (3.6.59).
    photo_at: (f32, f32),
    pub hi: Rgba,
    /// the lowest first
    bg: Vec<Coat>,
    deco: Vec<Coat>,
    solid: Vec<Coat>,
}

thread_local! {
    static NOW: RefCell<Option<Rc<Theme>>> = const { RefCell::new(None) };
    static CLOSED: Cell<bool> = const { Cell::new(false) };
    static ON_BLACK: Cell<bool> = const { Cell::new(false) };
}

pub fn now() -> Option<Rc<Theme>> {
    NOW.with_borrow(|t| t.clone())
}
/// The theme by its name; the default look for "liquid" and for one that isn't there.
pub fn set(name: &str) {
    // (3.6.52) Finish Island's themes live in three sheets; the native island reads them all
    let css = all_css();
    NOW.set(if name == "liquid" { None } else { read(&css, name).map(Rc::new) });
}

/// (3.6.55) An imported or paid theme: its own sheet, read the same way. The block is named
/// after the theme; a sheet whose block carries another name still applies (its first block).
pub fn set_custom(css: &str, name: &str) {
    let found = read(css, name).or_else(|| {
        let at = css.find("[data-theme=\"")? + "[data-theme=\"".len();
        let rest = &css[at..];
        read(css, &rest[..rest.find('"')?])
    });
    NOW.set(found.map(Rc::new));
}

fn all_css() -> String {
    ["themes.css", "themes-3.css", "themes-4.css"].iter()
        .filter_map(|f| nova_web::asset(f))
        .map(|(b, _)| String::from_utf8_lossy(b).into_owned())
        .collect::<Vec<_>>().join("\n")
}

/// Kept for the old `closedTheme` setting, which had no switch in Settings: the capsule
/// always wears the theme now (3.6.55, Ahmed: «الكبسولة بتبقي لونها اسود المفروض نفس لون
/// الثيم الخلفية»), so this no longer turns it black.
pub fn wear_closed(on: bool) {
    CLOSED.set(on);
}
/// The closed capsule is the theme's own surface, never a black coat over it.
pub fn black_closed() -> bool {
    false
}
/// What `f` draws lies on the black closed notch: of the theme only its accent.
pub fn on_black<T>(on: bool, f: impl FnOnce() -> T) -> T {
    let was = ON_BLACK.replace(on);
    let done = f();
    ON_BLACK.set(was);
    done
}
/// The two colours of the song on the closed notch, as light (0..1).
pub fn flow_colors() -> [[f32; 3]; 2] {
    let c = |c: Rgba| [c.0 / 255.0, c.1 / 255.0, c.2 / 255.0];
    NOW.with_borrow(|t| match t {
        None => [c(Rgba(126.0, 240.0, 200.0, 1.0)), c(Rgba(60.0, 140.0, 255.0, 1.0))],
        Some(t) => [c(t.hi), c(if t.glow.3 > 0.0 { t.glow } else { Rgba(t.hi.2, t.hi.0, t.hi.1, 1.0).mix(t.hi, 0.4) })],
    })
}

const ROSE: Rgba = Rgba(131.0, 24.0, 67.0, 1.0);

/// Something moves under the open island's words.
pub fn moving() -> bool {
    NOW.with_borrow(|t| t.as_ref().is_some_and(|t| t.live.is_some()))
}

/// A colour of the default look as the theme has it: every colour passes here on its way to the
/// picture, so the tabs know nothing of themes.
pub fn paint(c: Rgba) -> Rgba {
    NOW.with_borrow(|t| {
        let Some(t) = t else { return c };
        let is = |r, g, b| c.0 == r && c.1 == g && c.2 == b;
        if is(126.0, 240.0, 200.0) {
            return t.hi.alpha(c.3);
        }
        if ON_BLACK.get() {
            return c;
        }
        // a moving one keeps the light box and its dark words: they stand out over anything
        if t.live.is_some() && ((is(255.0, 255.0, 255.0) && c.3 == 0.92) || is(29.0, 29.0, 31.0)) {
            return c;
        }
        if is(255.0, 255.0, 255.0) && c.3 == 1.0 {
            return t.text;
        }
        if is(255.0, 255.0, 255.0) && c.3 == 0.72 {
            return t.soft;
        }
        // the faintest text (DIM) and the white fills: on a light surface they vanish
        if is(235.0, 235.0, 245.0) {
            return t.soft.alpha((c.3 * 1.5).min(0.85));
        }
        if t.light && is(255.0, 255.0, 255.0) && c.3 < 0.6 {
            return t.text.alpha(c.3 * 0.85);
        }
        if t.light && is(0.0, 0.0, 0.0) && c.3 > 0.3 {
            return c.alpha(0.3);
        }
        // the light box behind the open tab, and the tab on it
        if !t.light && is(255.0, 255.0, 255.0) && c.3 == 0.92 {
            return if t.mint { Rgba(0.0, 0.0, 0.0, 0.28) } else { c.alpha(0.2 / 0.92) };
        }
        if is(29.0, 29.0, 31.0) {
            return if t.mint { t.hi } else { t.text };
        }
        // the prayer card's gold and green
        if t.light && is(255.0, 212.0, 121.0) {
            return if c.3 == 1.0 { Rgba(190.0, 24.0, 93.0, 1.0) } else { Rgba(236.0, 72.0, 153.0, c.3) };
        }
        if is(48.0, 180.0, 140.0) && (t.light || t.mint) {
            return if t.light { Rgba(236.0, 72.0, 153.0, c.3 * 0.55) } else { t.hi.alpha(c.3 * 0.55) };
        }
        // on a light surface the white cards and the black shades turn rose
        if t.light && c.0.min(c.1).min(c.2) >= 235.0 && c.3 < 0.6 {
            return ROSE.alpha(c.3);
        }
        if t.light && is(0.0, 0.0, 0.0) {
            return ROSE.alpha(c.3 * 0.4);
        }
        c
    })
}

/// The theme surface's own colour, for panels that sit on the island (device menu, ears).
pub fn tone() -> Option<Rgba> {
    NOW.with_borrow(|t| {
        let t = t.as_ref()?;
        match if t.glass { &t.solid } else { &t.bg }.first()? {
            Coat::Flat(c) => Some(c.alpha(0.985)),
            Coat::Down(stops) => Some(stops[stops.len() / 2].1.alpha(0.985)),
            _ => None,
        }
    })
}

impl Theme {
    /// The island's surface under everything (without its glass).
    pub fn surface(&self, s: &Surface, shape: Rect, radius: f32, r: Rect) -> windows::core::Result<()> {
        lay(if self.glass && self.photo.is_none() { &self.solid } else { &self.bg }, s, shape, radius, r, 1.0)
    }
    /// The bg coats as a veil over an opaque photo: the same gradient, thinned, so the
    /// picture actually shows while the words stay readable (3.6.59: at full strength
    /// CR7 was a dark smudge with a 7 on it).
    pub fn veil(&self, s: &Surface, shape: Rect, radius: f32, r: Rect) -> windows::core::Result<()> {
        lay(&self.bg, s, shape, radius, r, 0.62)
    }
    /// The theme's photo, when its sheet carries one.
    pub fn photo(&self) -> Option<&[u8]> {
        self.photo.as_deref()
    }
    pub fn photo_at(&self) -> (f32, f32) {
        self.photo_at
    }
    pub fn deco(&self, s: &Surface, shape: Rect, radius: f32, r: Rect) -> windows::core::Result<()> {
        lay(&self.deco, s, shape, radius, r, 1.0)
    }
}

fn lay(coats: &[Coat], s: &Surface, shape: Rect, radius: f32, r: Rect, fade: f32) -> windows::core::Result<()> {
    let thin = |c: Rgba| c.alpha(c.3 * fade);
    for c in coats {
        match c {
            Coat::Flat(c) => s.fill(shape, radius, thin(*c))?,
            Coat::Down(stops) => {
                let stops: Vec<(f32, Rgba)> = stops.iter().map(|(at, c)| (*at, thin(*c))).collect();
                s.linear(shape, radius, r, 180.0, &stops)?;
            }
            Coat::Band(h, c) => {
                s.push_box(Rect::new(shape.x, r.y + r.h - h, shape.w, *h));
                s.fill(shape, radius, thin(*c))?;
                s.pop_box();
            }
            Coat::Light([w, h, x, y], stops) => {
                let stops: Vec<(f32, Rgba)> = stops.iter().map(|(at, c)| (*at, thin(*c))).collect();
                s.radial(shape, radius, (r.x + x.of(r.w), r.y + y.of(r.h)), (w.of(r.w), h.of(r.h)), &stops, 1.0)?;
            }
        }
    }
    Ok(())
}

/// Where an opaque photo lies so it covers `shape` with its subject (`at`, 0..1)
/// inside the crop: the smallest cover, slid until the subject is in frame, never
/// stretched. On the short closed capsule this keeps the face, where a centre crop
/// kept only a dark band of the shirt (3.6.59).
pub fn photo_cover(shape: Rect, aspect: f32, at: (f32, f32)) -> Rect {
    let (w, h) = if shape.w / shape.h > aspect { (shape.w, shape.w / aspect) } else { (shape.h * aspect, shape.h) };
    let slide = |room: f32, want: f32| want.clamp(room.min(0.0), 0.0);
    // want: the subject's place in the drawn picture, centred in the shape when possible
    Rect::new(shape.x + slide(shape.w - w, shape.w / 2.0 - at.0 * w), shape.y + slide(shape.h - h, shape.h / 2.0 - at.1 * h), w, h)
}

/// Where a transparent figure (the paid themes' cut-out player) stands: whole,
/// as tall as the island, at its left edge, the way its own preview card places it
/// (background-size: auto 100%, left center) instead of cover-cropped under the
/// gradient, where it vanished (3.6.59).
pub fn photo_figure(shape: Rect, aspect: f32) -> Rect {
    let h = shape.h;
    let w = (h * aspect).min(shape.w * 0.62);
    let h = w / aspect;
    Rect::new(shape.x + 2.0, shape.y + shape.h - h, w, h)
}

// ---- the little of CSS that themes.css uses ----
fn read(css: &str, name: &str) -> Option<Theme> {
    // a sheet may write the block tight (the paid previews do: .th-stage[data-theme="x"]{)
    let block = css
        .split(&format!("[data-theme=\"{name}\"] {{"))
        .nth(1)
        .or_else(|| css.split(&format!("[data-theme=\"{name}\"]{{")).nth(1))?
        .split('}')
        .next()?;
    let var = |k: &str| block.split(';').find_map(|l| l.trim().strip_prefix("--th-")?.strip_prefix(k)?.trim_start().strip_prefix(':').map(str::trim));
    let c = |k: &str, or: Rgba| var(k).and_then(color).unwrap_or(or);
    let px = |k: &str| var(k).and_then(|v| v.strip_suffix("px")?.parse::<f32>().ok());
    let white = Rgba(255.0, 255.0, 255.0, 1.0);
    // a glass theme with no tint of its own (glass) wears its --th-bg as the sheet over the capture
    let tint = c("tint", var("bg").and_then(color).unwrap_or(Rgba(0.0, 0.0, 0.0, 0.0)));
    let text = c("text", white);
    Some(Theme {
        glass: var("glass").is_some(),
        // (3.6.55) a light surface is known by its dark text too: graphite, porcelain, papyrus,
        // sand and matcha never set --th-light, so their controls vanished white on white
        light: var("light").is_some() || (text.0 + text.1 + text.2) / 3.0 < 110.0,
        mono: var("font").is_some_and(|f| f.contains("mono")),
        ears: var("ears").is_some(),
        mint: name == "madar",
        // themes-3/4 name the open card's corners --th-r-lg; only retro says --th-radius
        radius: px("r-lg").or_else(|| px("radius")),
        tint: [tint, c("tint-strong", tint)],
        line: c("line", white.alpha(0.0)),
        line_w: px("line-w").unwrap_or(1.0),
        live: var("fx").and_then(fx::Kind::parse),
        glow: c("glow", white.alpha(0.0)),
        play: [c("play", white), c("play-ink", Rgba(16.0, 16.0, 24.0, 1.0))],
        text,
        soft: c("soft", white.alpha(0.7)),
        hi: c("hi", white),
        bg: coats(var("bg")),
        deco: coats(var("deco")),
        solid: coats(var("solid")),
        // the picture may live in a second rule for the same theme (the paid sheets put
        // the figure in a background-image rule of its own), not in the vars block
        photo: photo_of(block).or_else(|| {
            // only inside that theme's own rule, or the next theme's picture leaks in
            css.match_indices(&format!("[data-theme=\"{name}\"]")).find_map(|(at, _)| {
                let rule = &css[at..];
                photo_of(&rule[..rule.find('}').unwrap_or(rule.len())])
            })
        }),
        // --th-img-pos: 62% 24%; a sheet that says nothing gets the upper third,
        // where a portrait's face stands, not the dead centre
        photo_at: var("img-pos")
            .map(|v| {
                let p: Vec<f32> = v.split_whitespace().filter_map(|t| t.strip_suffix('%')?.parse::<f32>().ok()).map(|v| (v / 100.0).clamp(0.0, 1.0)).collect();
                (p.first().copied().unwrap_or(0.5), p.get(1).copied().unwrap_or(0.35))
            })
            .unwrap_or((0.5, 0.35)),
    })
}

/// Split at the commas that are in no brackets.
fn parts(s: &str) -> Vec<&str> {
    let (mut deep, mut from, mut out) = (0, 0, vec![]);
    for (i, ch) in s.char_indices() {
        match ch {
            '(' => deep += 1,
            ')' => deep -= 1,
            ',' if deep == 0 => {
                out.push(s[from..i].trim());
                from = i + 1;
            }
            _ => {}
        }
    }
    out.push(s[from..].trim());
    out
}

fn color(s: &str) -> Option<Rgba> {
    if let Some(h) = s.strip_prefix('#') {
        let long: String = if h.len() < 6 { h.chars().flat_map(|c| [c, c]).collect() } else { h.into() };
        let at = |i: usize| u8::from_str_radix(long.get(i..i + 2)?, 16).ok().map(f32::from);
        return Some(Rgba(at(0)?, at(2)?, at(4)?, at(6).unwrap_or(255.0) / 255.0));
    }
    let inner = s.strip_prefix("rgba(").or_else(|| s.strip_prefix("rgb("))?.strip_suffix(')')?;
    let v: Vec<f32> = inner.split(',').filter_map(|v| v.trim().parse().ok()).collect();
    match v.len() {
        4 => Some(Rgba(v[0], v[1], v[2], v[3])),
        3 => Some(Rgba(v[0], v[1], v[2], 1.0)),
        _ => None,
    }
}

fn len(s: &str) -> Option<Len> {
    match s.strip_suffix('%') {
        Some(v) => v.parse().ok().map(|v: f32| Len::Part(v / 100.0)),
        None => s.strip_suffix("px")?.parse().ok().map(Len::Px),
    }
}

/// "#fff 60%", "transparent": the colours and where they are; none said: from end to end. One that
/// is transparent has its neighbour's colour (CSS fades colours with their opacity in them).
fn stops(all: &[&str]) -> Vec<(f32, Rgba)> {
    let split = |s: &str| {
        let (c, at) = s.rsplit_once(' ').filter(|(_, at)| at.ends_with('%') || at.ends_with("px")).map_or((s.to_string(), None), |(c, at)| (c.to_string(), len(at)));
        (color(&c), at)
    };
    let mut near = Rgba(0.0, 0.0, 0.0, 0.0);
    all.iter()
        .enumerate()
        .map(|(i, s)| {
            let (c, at) = split(s);
            near = c.unwrap_or(near.alpha(0.0));
            (at.map_or(i as f32 / (all.len() - 1).max(1) as f32, |l| l.of(1.0)), near)
        })
        .collect()
}

/// The photo in a theme block: a data:image layer in --th-bg (or --th-img/--th-photo),
/// decoded. The CR7 sheet carries Cristiano this way; before 3.6.57 the layer was
/// dropped and only his colours showed.
fn photo_of(block: &str) -> Option<Vec<u8>> {
    let at = block.find("data:image/")?;
    let rest = &block[at..];
    let comma = rest.find(";base64,")?;
    let data = &rest[comma + ";base64,".len()..];
    let end = data.find(|c: char| !(c.is_ascii_alphanumeric() || c == '+' || c == '/' || c == '=')).unwrap_or(data.len());
    let bytes = crate::song::unbase64(&data[..end]);
    (!bytes.is_empty()).then_some(bytes)
}

fn coats(v: Option<&str>) -> Vec<Coat> {
    let one = |s: &str| {
        if let Some(inner) = s.strip_prefix("radial-gradient(").and_then(|s| s.strip_suffix(')')) {
            let p = parts(inner);
            let l: Vec<Len> = p[0].split_whitespace().filter_map(len).collect();
            return Some(Coat::Light(l.try_into().ok()?, stops(&p[1..])));
        }
        if let Some(inner) = s.strip_prefix("linear-gradient(").and_then(|s| s.strip_suffix(')')) {
            let p = parts(inner);
            let st = stops(&p[1..]);
            return Some(if p[0] == "0deg" { Coat::Band(st[0].0, st[0].1) } else { Coat::Down(st) });
        }
        color(s).map(Coat::Flat)
    };
    // the first in the list is on top
    v.map_or(vec![], |v| parts(v).into_iter().rev().filter_map(one).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_capsule_wears_the_theme() {
        // (3.6.55) the closed capsule is the theme's background, never black over it
        let (white, mint) = (Rgba(255.0, 255.0, 255.0, 1.0), Rgba(126.0, 240.0, 200.0, 1.0));
        set("nody");
        assert!(!black_closed());
        wear_closed(false);
        assert!(!black_closed(), "the old setting cannot blacken the capsule");
        assert!(paint(white) != white, "closed text is the theme's dark text");
        assert!(paint(mint) != mint, "closed accent is the theme's");
        set("liquid");
    }

    #[test]
    fn every_theme_is_read_whole() {
        let css = all_css();
        // "custom" is the user's own CSS file, not a block in these sheets
        for name in nova_core::features::THEMES.iter().filter(|n| **n != "custom") {
            let t = read(&css, name).unwrap_or_else(|| panic!("{name}"));
            assert_eq!(t.glass, !nova_core::features::SOLID_THEMES.contains(name), "{name}");
            assert!(!if t.glass { &t.solid } else { &t.bg }.is_empty(), "{name}: no surface");
            assert!(t.line.3 > 0.0 && t.text.3 == 1.0, "{name}");
        }
        for name in nova_core::features::LIVE_THEMES {
            let t = read(&css, name).unwrap();
            assert!(t.live.is_some() && !t.glass && t.glow.3 == 1.0, "{name}");
        }
        assert!(read(&css, "galaxy").unwrap().live.is_none());
        let t = |n| read(&css, n).unwrap();
        // (3.6.55) every light surface is known as light, --th-light or not, and its text
        // stands far from its surface; dark themes the other way round
        for name in ["nody", "fi-ivory", "graphite", "porcelain", "papyrus", "sand", "matcha"] {
            assert!(t(name).light, "{name}: light surface not known");
        }
        for name in nova_core::features::THEMES.iter().filter(|n| **n != "custom") {
            let th = t(name);
            let lum = |c: Rgba| (0.299 * c.0 + 0.587 * c.1 + 0.114 * c.2) / 255.0;
            let surface = match if th.glass { &th.solid } else { &th.bg }.first() {
                Some(Coat::Flat(c)) => *c,
                Some(Coat::Down(stops)) => stops[stops.len() / 2].1,
                _ => continue,
            };
            assert!((lum(th.text) - lum(surface)).abs() > 0.35, "{name}: text on surface");
            assert_eq!(th.light, lum(surface) > 0.55, "{name}: light flag vs surface");
        }
        // an imported sheet applies by its own block name, or its first block
        set_custom("[data-theme=\"mine\"] { --th-bg: #123456; --th-line: #fff; --th-text: #fff; --th-hi: #ff0; }", "mine");
        assert!(now().is_some());
        set_custom("[data-theme=\"other\"] { --th-bg: #123456; --th-line: #fff; --th-text: #fff; --th-hi: #ff0; }", "mine");
        assert!(now().is_some());
        set("liquid");
        assert_eq!(t("galaxy").bg.len(), 3);
        assert_eq!(t("galaxy").deco.len(), 6);
        assert_eq!(t("snow").deco[0], Coat::Band(3.0, Rgba(232.0, 241.0, 251.0, 0.85)));
        assert_eq!(t("forest").deco[3], Coat::Light([Len::Px(14.0), Len::Px(20.0), Len::Part(0.08), Len::Part(1.1)], vec![(0.6, Rgba(31.0, 77.0, 46.0, 1.0)), (0.62, Rgba(31.0, 77.0, 46.0, 0.0))]));
        assert!(t("retro").mono && t("retro").radius == Some(5.0) && t("cat").ears && t("nody").light);
        // (3.6.57) the CR7 photo layer is read, not dropped; no other built-in carries one
        let cr7 = t("cr7");
        assert!(cr7.photo().is_some_and(|p| p.len() > 10_000 && p.starts_with(&[0xFF, 0xD8])), "cr7 photo");
        for name in nova_core::features::THEMES.iter().filter(|n| **n != "custom" && **n != "cr7") {
            assert!(t(name).photo().is_none(), "{name}: unexpected photo");
        }
        // an imported sheet's photo reads the same way
        set_custom("[data-theme=\"mine\"] { --th-bg: linear-gradient(rgba(0,0,0,.5), rgba(0,0,0,.7)), url(\"data:image/png;base64,iVBORw0KGgo=\"); --th-line: #fff; --th-text: #fff; --th-hi: #ff0; }", "mine");
        assert!(now().is_some_and(|t| t.photo().is_some_and(|p| p.starts_with(b"\x89PNG"))));
        set("liquid");
        // (3.6.59) the photo is fitted to the island, not centre-cropped into a slice:
        // CR7's subject stands at 62%/24%, and on the short closed capsule his face
        // (that point of the picture) lands inside the capsule
        assert_eq!(t("cr7").photo_at(), (0.62, 0.24));
        let capsule = Rect::new(0.0, 0.0, 210.0, 38.0);
        let cover = photo_cover(capsule, 1100.0 / 619.0, (0.62, 0.24));
        assert!(cover.w >= capsule.w && cover.h >= capsule.h, "cover, never stretched thin");
        let face = (cover.x + 0.62 * cover.w, cover.y + 0.24 * cover.h);
        assert!(face.0 >= 0.0 && face.0 <= capsule.w && face.1 >= 0.0 && face.1 <= capsule.h, "face in frame: {face:?}");
        let open = Rect::new(0.0, 0.0, 500.0, 300.0);
        let cover = photo_cover(open, 1100.0 / 619.0, (0.62, 0.24));
        let face = (cover.x + 0.62 * cover.w, cover.y + 0.24 * cover.h);
        assert!(face.1 >= 0.0 && face.1 <= open.h && face.0 >= 0.0 && face.0 <= open.w, "open face in frame");
        // a transparent figure stands whole at the left, as tall as the island allows
        let fig = photo_figure(open, 420.0 / 608.0);
        assert!(fig.x >= open.x && fig.y + fig.h <= open.y + open.h + 0.01 && fig.h > open.h * 0.9, "figure whole: {fig:?}");
        // an imported WebP figure's bytes are read as a photo too (decoded in paint.rs)
        set_custom("[data-theme=\"mine\"] { --th-bg: linear-gradient(#001233, #a50044), url(\"data:image/webp;base64,UklGRg==\"); --th-line: #fff; --th-text: #fff; --th-hi: #ff0; }", "mine");
        assert!(now().is_some_and(|t| t.photo().is_some_and(|p| p.starts_with(b"RIFF"))));
        set("liquid");
    }
}
