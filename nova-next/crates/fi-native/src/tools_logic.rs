//! Pure logic for the Finish Island "tools" features.
//!
//! No Windows APIs and no I/O: everything here is plain arithmetic /
//! string handling so it can be unit-tested standalone with
//! `rustc --test tools_logic.rs`.

/// Grams of gold that form the nisab (zakat threshold).
pub const GOLD_NISAB_GRAMS: f64 = 85.0;
/// Grams of silver that form the nisab (zakat threshold).
pub const SILVER_NISAB_GRAMS: f64 = 595.0;

/// Common adhkar for the dhikr counter.
pub const DHIKR: &[&str] = &[
    "سبحان الله",
    "الحمد لله",
    "الله أكبر",
    "لا إله إلا الله",
    "أستغفر الله",
    "اللهم صل على محمد",
    "سبحان الله وبحمده",
    "لا حول ولا قوة إلا بالله",
];

/// Common emoji / symbols for the emoji picker (48 entries).
pub const EMOJI: &[&str] = &[
    "😀", "😂", "😍", "🤣", "😊", "🙏", "💕", "😭", "😘", "👍", "😅", "👏", "😁", "🔥", "💔",
    "💖", "😢", "🤔", "😎", "🙌", "🤲", "🌙", "⭐", "✨", "❤️", "💚", "🕌", "📿", "☪️", "🌹",
    "🎉", "🎂", "☕", "🌸", "🍀", "💯", "✅", "❌", "⚠️", "ℹ️", "➕", "➖", "✖️", "➗", "⏰",
    "📅", "📌", "🔔",
];

/// Bearing (degrees clockwise from true north, `0.0..360.0`) from
/// (`lat`, `lon`) to the Kaaba in Makkah (21.4225, 39.8262).
pub fn qibla_degrees(lat: f64, lon: f64) -> f64 {
    const KAABA_LAT: f64 = 21.4225;
    const KAABA_LON: f64 = 39.8262;
    if !lat.is_finite() || !lon.is_finite() {
        return 0.0;
    }
    let lat1 = lat.to_radians();
    let lat2 = KAABA_LAT.to_radians();
    let d_lon = (KAABA_LON - lon).to_radians();
    let y = d_lon.sin() * lat2.cos();
    let x = lat1.cos() * lat2.sin() - lat1.sin() * lat2.cos() * d_lon.cos();
    let deg = y.atan2(x).to_degrees();
    deg.rem_euclid(360.0)
}

/// Zakat due on `amount`: 2.5% when it reaches `nisab`, otherwise 0.
pub fn zakat(amount: f64, nisab: f64) -> f64 {
    if amount.is_finite() && nisab.is_finite() && amount > 0.0 && amount >= nisab {
        amount * 0.025
    } else {
        0.0
    }
}

// ---------------------------------------------------------------------------
// Keyboard-layout fix (EN QWERTY <-> Arabic Windows layout)
// ---------------------------------------------------------------------------

/// Base (unshifted) layer: English key -> Arabic output.
/// `b` produces the ligature "لا" on the Windows Arabic layout.
const LAYOUT_BASE: &[(char, &str)] = &[
    ('`', "ذ"),
    ('q', "ض"), ('w', "ص"), ('e', "ث"), ('r', "ق"), ('t', "ف"), ('y', "غ"), ('u', "ع"),
    ('i', "ه"), ('o', "خ"), ('p', "ح"), ('[', "ج"), (']', "د"),
    ('a', "ش"), ('s', "س"), ('d', "ي"), ('f', "ب"), ('g', "ل"), ('h', "ا"), ('j', "ت"),
    ('k', "ن"), ('l', "م"), (';', "ك"), ('\'', "ط"),
    ('z', "ئ"), ('x', "ء"), ('c', "ؤ"), ('v', "ر"), ('b', "لا"), ('n', "ى"), ('m', "ة"),
    (',', "و"), ('.', "ز"), ('/', "ظ"),
];

/// Shift layer entries that produce a distinct letter / mark worth keeping.
/// (Shifted keys whose Arabic output is only a vowel mark fall back to the
/// base letter, so a word typed in caps still converts sensibly.)
const LAYOUT_SHIFT_LETTERS: &[(char, &str)] = &[
    ('T', "لإ"), ('Y', "إ"), ('G', "لأ"), ('H', "أ"), ('B', "لآ"), ('N', "آ"), ('J', "ـ"),
    ('~', "ّ"),
];

/// Shifted punctuation keys -> Arabic-layout output.
const LAYOUT_SHIFT_PUNCT: &[(char, &str)] = &[
    ('{', "<"), ('}', ">"), (':', ":"), ('"', "\""), ('<', ","), ('>', "."), ('?', "؟"),
    ('|', "|"),
];

fn en_key_to_ar(c: char) -> Option<&'static str> {
    if let Some((_, ar)) = LAYOUT_SHIFT_LETTERS.iter().find(|(k, _)| *k == c) {
        return Some(ar);
    }
    if let Some((_, ar)) = LAYOUT_SHIFT_PUNCT.iter().find(|(k, _)| *k == c) {
        return Some(ar);
    }
    // Uppercase letters without a distinct shift letter use the base letter.
    let key = c.to_ascii_lowercase();
    LAYOUT_BASE
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, ar)| *ar)
}

fn ar_char_to_en(c: char) -> Option<&'static str> {
    // Distinct shift-layer Arabic characters first (أ إ آ ـ ّ ، ؛ ؟).
    let shift = match c {
        'أ' => Some("H"),
        'إ' => Some("Y"),
        'آ' => Some("N"),
        'ـ' => Some("J"),
        'ّ' => Some("~"),
        '،' => Some("K"),
        '؛' => Some("P"),
        '؟' => Some("?"),
        '٪' => Some("%"),
        // Vowel marks (tashkeel) sit on the shift layer.
        'َ' => Some("Q"),
        'ً' => Some("W"),
        'ُ' => Some("E"),
        'ٌ' => Some("R"),
        'ِ' => Some("A"),
        'ٍ' => Some("S"),
        'ْ' => Some("X"),
        _ => None,
    };
    if shift.is_some() {
        return shift;
    }
    // Arabic-Indic digits -> Western digits.
    if ('٠'..='٩').contains(&c) {
        return Some(match c {
            '٠' => "0", '١' => "1", '٢' => "2", '٣' => "3", '٤' => "4",
            '٥' => "5", '٦' => "6", '٧' => "7", '٨' => "8", _ => "9",
        });
    }
    // Base layer, single-character outputs only ("لا" converts char by char).
    for (key, ar) in LAYOUT_BASE {
        let mut chars = ar.chars();
        if chars.next() == Some(c) && chars.next().is_none() {
            // Leak-free: keys are ASCII, return a static one-char string via
            // a match on the key is overkill; use a small static table lookup
            // through `key_str` below instead.
            return Some(key_str(*key));
        }
    }
    None
}

/// Static one-character strings for every base-layer key.
fn key_str(key: char) -> &'static str {
    match key {
        '`' => "`", 'q' => "q", 'w' => "w", 'e' => "e", 'r' => "r", 't' => "t",
        'y' => "y", 'u' => "u", 'i' => "i", 'o' => "o", 'p' => "p", '[' => "[",
        ']' => "]", 'a' => "a", 's' => "s", 'd' => "d", 'f' => "f", 'g' => "g",
        'h' => "h", 'j' => "j", 'k' => "k", 'l' => "l", ';' => ";", '\'' => "'",
        'z' => "z", 'x' => "x", 'c' => "c", 'v' => "v", 'b' => "b", 'n' => "n",
        'm' => "m", ',' => ",", '.' => ".", '/' => "/",
        _ => "",
    }
}

fn is_arabic_char(c: char) -> bool {
    matches!(c, '\u{0600}'..='\u{06FF}' | '\u{0750}'..='\u{077F}' | '\u{FB50}'..='\u{FDFF}' | '\u{FE70}'..='\u{FEFF}')
}

/// Convert text typed with the wrong keyboard layout.
///
/// Direction is auto-detected: if the text is mostly Arabic it is converted
/// Arabic -> English keys, otherwise English keys -> Arabic
/// (QWERTY vs the Windows Arabic layout). Characters with no mapping
/// (digits, spaces, …) pass through unchanged.
///
/// Example: `layout_fix("hgsghl") == "السلام"` and vice versa.
pub fn layout_fix(s: &str) -> String {
    let arabic = s.chars().filter(|c| is_arabic_char(*c)).count();
    let latin = s.chars().filter(|c| c.is_ascii_alphabetic()).count();
    let mut out = String::with_capacity(s.len());
    if arabic > latin {
        for c in s.chars() {
            match ar_char_to_en(c) {
                Some(en) => out.push_str(en),
                None => out.push(c),
            }
        }
    } else {
        for c in s.chars() {
            match en_key_to_ar(c) {
                Some(ar) => out.push_str(ar),
                None => out.push(c),
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Unit conversion
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
enum Category {
    Length,
    Weight,
    Temperature,
    Volume,
    Area,
    Speed,
}

/// (category, factor to the category's base unit).
/// Bases: metre, kilogram, (temperature handled separately), litre,
/// square metre, metre/second. `ton` is the metric tonne, `gal` the US
/// gallon, `feddan` = 4200 m².
fn unit_info(unit: &str) -> Option<(Category, f64)> {
    let u: String = unit
        .trim()
        .to_lowercase()
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '°' && *c != '^' && *c != '/')
        .map(|c| if c == '²' { '2' } else { c })
        .collect();
    let info = match u.as_str() {
        // Length (base: m)
        "m" | "meter" | "meters" | "metre" | "metres" => (Category::Length, 1.0),
        "km" | "kilometer" | "kilometers" | "kilometre" | "kilometres" => (Category::Length, 1_000.0),
        "cm" | "centimeter" | "centimeters" => (Category::Length, 0.01),
        "mm" | "millimeter" | "millimeters" => (Category::Length, 0.001),
        "mi" | "mile" | "miles" => (Category::Length, 1_609.344),
        "yd" | "yard" | "yards" => (Category::Length, 0.9144),
        "ft" | "foot" | "feet" => (Category::Length, 0.3048),
        "in" | "inch" | "inches" => (Category::Length, 0.0254),
        // Weight (base: kg)
        "kg" | "kilogram" | "kilograms" => (Category::Weight, 1.0),
        "g" | "gram" | "grams" => (Category::Weight, 0.001),
        "lb" | "lbs" | "pound" | "pounds" => (Category::Weight, 0.453_592_37),
        "oz" | "ounce" | "ounces" => (Category::Weight, 0.028_349_523_125),
        "ton" | "tons" | "tonne" | "tonnes" | "t" => (Category::Weight, 1_000.0),
        // Temperature (factor unused)
        "c" | "celsius" | "centigrade" => (Category::Temperature, 0.0),
        "f" | "fahrenheit" => (Category::Temperature, 1.0),
        "k" | "kelvin" => (Category::Temperature, 2.0),
        // Volume (base: l)
        "l" | "liter" | "liters" | "litre" | "litres" => (Category::Volume, 1.0),
        "ml" | "milliliter" | "milliliters" => (Category::Volume, 0.001),
        "gal" | "gallon" | "gallons" => (Category::Volume, 3.785_411_784),
        // Area (base: m2)
        "m2" | "sqm" => (Category::Area, 1.0),
        "km2" | "sqkm" => (Category::Area, 1_000_000.0),
        "feddan" | "feddans" | "fadan" => (Category::Area, 4_200.0),
        "acre" | "acres" => (Category::Area, 4_046.856_422_4),
        // Speed (base: m/s; "ms" here means metres per second)
        "ms" | "mps" => (Category::Speed, 1.0),
        "kmh" | "kph" => (Category::Speed, 1.0 / 3.6),
        "mph" => (Category::Speed, 0.44704),
        _ => return None,
    };
    Some(info)
}

/// Convert `value` between units of the same category.
///
/// Supported: length `m km cm mm mi yd ft in`, weight `kg g lb oz ton`,
/// temperature `c f k`, volume `l ml gal`, area `m2 km2 feddan acre`,
/// speed `kmh mph ms` (also `km/h`, `m/s`). Returns `None` for unknown
/// units, cross-category conversions, or non-finite values.
pub fn convert_unit(value: f64, from: &str, to: &str) -> Option<f64> {
    if !value.is_finite() {
        return None;
    }
    let (cat_from, factor_from) = unit_info(from)?;
    let (cat_to, factor_to) = unit_info(to)?;
    if cat_from != cat_to {
        return None;
    }
    if cat_from == Category::Temperature {
        // factor encodes which scale: 0 = C, 1 = F, 2 = K.
        let celsius = match factor_from as i32 {
            0 => value,
            1 => (value - 32.0) * 5.0 / 9.0,
            _ => value - 273.15,
        };
        let out = match factor_to as i32 {
            0 => celsius,
            1 => celsius * 9.0 / 5.0 + 32.0,
            _ => celsius + 273.15,
        };
        return Some(out);
    }
    Some(value * factor_from / factor_to)
}

// ---------------------------------------------------------------------------
// Safe arithmetic evaluator
// ---------------------------------------------------------------------------

struct Parser {
    chars: Vec<char>,
    pos: usize,
    depth: usize,
}

impl Parser {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += 1;
        Some(c)
    }

    fn skip_ws(&mut self) {
        while matches!(self.peek(), Some(c) if c.is_whitespace()) {
            self.pos += 1;
        }
    }

    fn expr(&mut self) -> Option<f64> {
        let mut value = self.term()?;
        loop {
            self.skip_ws();
            match self.peek() {
                Some('+') => {
                    self.bump();
                    value += self.term()?;
                }
                Some('-') => {
                    self.bump();
                    value -= self.term()?;
                }
                _ => return Some(value),
            }
        }
    }

    fn term(&mut self) -> Option<f64> {
        let mut value = self.unary()?;
        loop {
            self.skip_ws();
            match self.peek() {
                Some('*') => {
                    self.bump();
                    value *= self.unary()?;
                }
                Some('/') => {
                    self.bump();
                    let divisor = self.unary()?;
                    if divisor == 0.0 {
                        return None;
                    }
                    value /= divisor;
                }
                Some('%') => {
                    self.bump();
                    let divisor = self.unary()?;
                    if divisor == 0.0 {
                        return None;
                    }
                    value %= divisor;
                }
                // Implicit multiplication: 2(3+1), (1+1)(2+2)
                Some('(') => {
                    value *= self.unary()?;
                }
                _ => return Some(value),
            }
        }
    }

    fn unary(&mut self) -> Option<f64> {
        self.skip_ws();
        match self.peek() {
            Some('-') => {
                self.bump();
                Some(-self.unary()?)
            }
            Some('+') => {
                self.bump();
                self.unary()
            }
            _ => self.power(),
        }
    }

    fn power(&mut self) -> Option<f64> {
        let base = self.primary()?;
        self.skip_ws();
        if self.peek() == Some('^') {
            self.bump();
            // Right-associative; exponent may itself be signed (2^-2).
            let exponent = self.unary()?;
            Some(base.powf(exponent))
        } else {
            Some(base)
        }
    }

    fn primary(&mut self) -> Option<f64> {
        self.skip_ws();
        match self.peek()? {
            '(' => {
                self.bump();
                self.depth += 1;
                if self.depth > 100 {
                    return None;
                }
                let value = self.expr()?;
                self.depth -= 1;
                self.skip_ws();
                if self.bump() != Some(')') {
                    return None;
                }
                Some(value)
            }
            c if c.is_ascii_digit() || c == '.' => self.number(),
            _ => None,
        }
    }

    fn number(&mut self) -> Option<f64> {
        let start = self.pos;
        let mut seen_digit = false;
        let mut seen_dot = false;
        while let Some(c) = self.peek() {
            if c.is_ascii_digit() {
                seen_digit = true;
                self.bump();
            } else if c == '.' && !seen_dot {
                seen_dot = true;
                self.bump();
            } else {
                break;
            }
        }
        if !seen_digit {
            return None;
        }
        // Optional exponent, only when well-formed (1e3, 1.5e-2).
        if matches!(self.peek(), Some('e') | Some('E')) {
            let save = self.pos;
            self.bump();
            if matches!(self.peek(), Some('+') | Some('-')) {
                self.bump();
            }
            if matches!(self.peek(), Some(c) if c.is_ascii_digit()) {
                while matches!(self.peek(), Some(c) if c.is_ascii_digit()) {
                    self.bump();
                }
            } else {
                self.pos = save; // leave the 'e' -> trailing garbage -> None
            }
        }
        let text: String = self.chars[start..self.pos].iter().collect();
        text.parse::<f64>().ok()
    }
}

/// Evaluate a simple arithmetic expression: `+ - * / % ^`, parentheses,
/// unary minus and decimals (e.g. `"(2+3)*4^2"`). Also accepts `× ÷ −`,
/// Arabic-Indic digits and the Arabic decimal separator `٫`.
/// Returns `None` for anything invalid, division/modulo by zero, or a
/// non-finite result. No code is ever executed.
pub fn eval_expr(s: &str) -> Option<f64> {
    if s.len() > 1_000 {
        return None;
    }
    let normalized: String = s
        .chars()
        .filter_map(|c| match c {
            '×' => Some('*'),
            '÷' => Some('/'),
            '−' | '–' => Some('-'),
            '٫' => Some('.'),
            '٬' => None, // Arabic thousands separator
            '٠'..='٩' => char::from_digit(c as u32 - '٠' as u32, 10),
            _ => Some(c),
        })
        .collect();
    let mut parser = Parser {
        chars: normalized.chars().collect(),
        pos: 0,
        depth: 0,
    };
    let value = parser.expr()?;
    parser.skip_ws();
    if parser.pos != parser.chars.len() || !value.is_finite() {
        return None;
    }
    Some(value)
}

// ---------------------------------------------------------------------------
// Number formatting
// ---------------------------------------------------------------------------

/// Format a number with thousands separators and at most 4 decimal places,
/// trimming trailing zeros (`1234567.89123` -> `"1,234,567.8912"`).
/// Non-finite values render as `"—"`.
pub fn fmt_num(v: f64) -> String {
    if !v.is_finite() {
        return "—".to_string();
    }
    let raw = format!("{v:.4}");
    let (sign, rest) = match raw.strip_prefix('-') {
        Some(rest) => ("-", rest),
        None => ("", raw.as_str()),
    };
    let (int_part, frac_part) = match rest.split_once('.') {
        Some((i, f)) => (i, f.trim_end_matches('0')),
        None => (rest, ""),
    };
    // "-0" (from a tiny negative that rounded to zero) -> "0".
    let sign = if int_part == "0" && frac_part.is_empty() {
        ""
    } else {
        sign
    };
    let mut grouped = String::new();
    for (i, c) in int_part.chars().enumerate() {
        if i > 0 && (int_part.len() - i) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(c);
    }
    if frac_part.is_empty() {
        format!("{sign}{grouped}")
    } else {
        format!("{sign}{grouped}.{frac_part}")
    }
}

// ---------------------------------------------------------------------------
// Fasting helpers
// ---------------------------------------------------------------------------

/// True for the "white days" of the Hijri month (13, 14, 15).
pub fn is_white_day(hijri_day: u32) -> bool {
    matches!(hijri_day, 13 | 14 | 15)
}

/// If tomorrow is a recommended fasting day, an Arabic reason; else `None`.
///
/// `weekday_tomorrow`: 0 = Sunday … 6 = Saturday (Monday = 1, Thursday = 4).
/// `hijri_day_tomorrow`: day of the Hijri month tomorrow (white days 13–15).
pub fn fasting_tomorrow(weekday_tomorrow: u32, hijri_day_tomorrow: u32) -> Option<&'static str> {
    let white = is_white_day(hijri_day_tomorrow);
    match (weekday_tomorrow, white) {
        (1, true) => Some("غدًا الاثنين، وهو أيضًا من الأيام البيض — يُستحب الصيام"),
        (4, true) => Some("غدًا الخميس، وهو أيضًا من الأيام البيض — يُستحب الصيام"),
        (1, false) => Some("غدًا الاثنين — يُستحب الصيام"),
        (4, false) => Some("غدًا الخميس — يُستحب الصيام"),
        (_, true) => Some("غدًا من الأيام البيض (13–15 هجري) — يُستحب الصيام"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(a: f64, b: f64, eps: f64) -> bool {
        (a - b).abs() < eps
    }

    #[test]
    fn qibla_from_cairo() {
        // Cairo (30.0444, 31.2357) -> ~136 degrees.
        let deg = qibla_degrees(30.0444, 31.2357);
        assert!((135.0..137.5).contains(&deg), "Cairo qibla was {deg}");
    }

    #[test]
    fn qibla_range_and_cardinals() {
        // Due north of the Kaaba -> bearing south (180).
        assert!(approx(qibla_degrees(30.0, 39.8262), 180.0, 0.001));
        // Due south of the Kaaba -> bearing north (0).
        assert!(approx(qibla_degrees(10.0, 39.8262), 0.0, 0.001));
        for (lat, lon) in [(-33.9, 18.4), (40.7, -74.0), (51.5, -0.12), (0.0, 0.0)] {
            let deg = qibla_degrees(lat, lon);
            assert!((0.0..360.0).contains(&deg), "out of range: {deg}");
        }
    }

    #[test]
    fn zakat_threshold() {
        assert_eq!(zakat(1_000.0, 2_000.0), 0.0); // below nisab
        assert_eq!(zakat(2_000.0, 2_000.0), 50.0); // exactly at nisab: 2.5%
        assert_eq!(zakat(10_000.0, 2_000.0), 250.0);
        assert_eq!(zakat(0.0, 0.0), 0.0);
        assert_eq!(GOLD_NISAB_GRAMS, 85.0);
        assert_eq!(SILVER_NISAB_GRAMS, 595.0);
    }

    #[test]
    fn layout_fix_both_ways() {
        assert_eq!(layout_fix("hgsghl"), "السلام");
        assert_eq!(layout_fix("السلام"), "hgsghl");
        assert_eq!(layout_fix("lvpfh"), "مرحبا");
        assert_eq!(layout_fix("مرحبا"), "lvpfh");
        // Full letter rows round-trip (b -> لا converts back as gh).
        assert_eq!(layout_fix("qwertyuiop"), "ضصثقفغعهخح");
        assert_eq!(layout_fix("ضصثقفغعهخح"), "qwertyuiop");
        assert_eq!(layout_fix("asdfghjkl"), "شسيبلاتنم");
        assert_eq!(layout_fix("zxcvbnm"), "ئءؤرلاىة");
        // Punctuation, spaces and digits pass / convert sensibly.
        assert_eq!(layout_fix("hgsghl ugd;l"), "السلام عليكم");
        assert_eq!(layout_fix("السلام عليكم"), "hgsghl ugd;l");
        assert_eq!(layout_fix("123"), "123");
        assert_eq!(layout_fix(""), "");
    }

    #[test]
    fn unit_conversions() {
        assert_eq!(convert_unit(1.0, "km", "m"), Some(1_000.0));
        assert_eq!(convert_unit(1.0, "mi", "km").map(|v| (v * 1000.0).round()), Some(1609.0));
        assert!(approx(convert_unit(12.0, "in", "ft").unwrap(), 1.0, 1e-12));
        assert_eq!(convert_unit(1.0, "kg", "g"), Some(1_000.0));
        assert!(approx(convert_unit(1.0, "lb", "kg").unwrap(), 0.4536, 0.0001));
        assert_eq!(convert_unit(100.0, "c", "f"), Some(212.0));
        assert_eq!(convert_unit(32.0, "f", "c"), Some(0.0));
        assert_eq!(convert_unit(0.0, "c", "k"), Some(273.15));
        assert_eq!(convert_unit(1.0, "gal", "l").map(|v| (v * 100.0).round()), Some(379.0));
        assert_eq!(convert_unit(2_500.0, "ml", "l"), Some(2.5));
        assert_eq!(convert_unit(1.0, "feddan", "m2"), Some(4_200.0));
        assert_eq!(convert_unit(1.0, "km2", "m2"), Some(1_000_000.0));
        assert!(approx(convert_unit(36.0, "kmh", "ms").unwrap(), 10.0, 1e-9));
        assert!(approx(convert_unit(36.0, "km/h", "m/s").unwrap(), 10.0, 1e-9));
        assert!(approx(convert_unit(60.0, "mph", "kmh").unwrap(), 96.56, 0.01));
        // Same unit, case/space tolerance.
        assert_eq!(convert_unit(5.0, " KM ", "km"), Some(5.0));
        // Cross-category and unknown units are rejected.
        assert_eq!(convert_unit(1.0, "km", "kg"), None);
        assert_eq!(convert_unit(1.0, "km", "parsec"), None);
        assert_eq!(convert_unit(f64::NAN, "km", "m"), None);
    }

    #[test]
    fn eval_expressions() {
        assert_eq!(eval_expr("2+3*4"), Some(14.0));
        assert_eq!(eval_expr("(2+3)*4"), Some(20.0));
        assert_eq!(eval_expr("2^3^2"), Some(512.0)); // right-associative
        assert_eq!(eval_expr("-5+3"), Some(-2.0));
        assert_eq!(eval_expr("2*-3"), Some(-6.0));
        assert_eq!(eval_expr("10%3"), Some(1.0));
        assert_eq!(eval_expr("10/4"), Some(2.5));
        assert_eq!(eval_expr("1.5+2.25"), Some(3.75));
        assert_eq!(eval_expr("  ( 1 + 2 ) * 3 "), Some(9.0));
        assert_eq!(eval_expr("2^-2"), Some(0.25));
        assert_eq!(eval_expr("2(3+1)"), Some(8.0));
        // Invalid input never evaluates.
        assert_eq!(eval_expr(""), None);
        assert_eq!(eval_expr("1/0"), None);
        assert_eq!(eval_expr("1%0"), None);
        assert_eq!(eval_expr("2+"), None);
        assert_eq!(eval_expr("(2+3"), None);
        assert_eq!(eval_expr("2+3)"), None);
        assert_eq!(eval_expr("hello"), None);
        assert_eq!(eval_expr("1; rm -rf /"), None);
        assert_eq!(eval_expr(&"(".repeat(500)), None);
    }

    #[test]
    fn fmt_numbers() {
        assert_eq!(fmt_num(1_234_567.89123), "1,234,567.8912");
        assert_eq!(fmt_num(1_000.0), "1,000");
        assert_eq!(fmt_num(0.5), "0.5");
        assert_eq!(fmt_num(-1_234.5), "-1,234.5");
        assert_eq!(fmt_num(1.2300), "1.23");
        assert_eq!(fmt_num(0.0), "0");
        assert_eq!(fmt_num(-0.00001), "0");
        assert_eq!(fmt_num(999.99996), "1,000");
        assert_eq!(fmt_num(f64::INFINITY), "—");
    }

    #[test]
    fn dhikr_emoji_and_fasting() {
        assert_eq!(DHIKR.len(), 8);
        assert_eq!(DHIKR[0], "سبحان الله");
        assert_eq!(EMOJI.len(), 48);
        assert!(is_white_day(13) && is_white_day(14) && is_white_day(15));
        assert!(!is_white_day(12) && !is_white_day(16));
        assert!(fasting_tomorrow(1, 5).unwrap().contains("الاثنين")); // Monday
        assert!(fasting_tomorrow(4, 5).unwrap().contains("الخميس")); // Thursday
        assert!(fasting_tomorrow(2, 14).unwrap().contains("الأيام البيض")); // white day
        assert!(fasting_tomorrow(1, 13).unwrap().contains("الأيام البيض")); // both
        assert_eq!(fasting_tomorrow(0, 5), None); // Sunday, not a white day
        assert_eq!(fasting_tomorrow(3, 30), None);
    }
}
