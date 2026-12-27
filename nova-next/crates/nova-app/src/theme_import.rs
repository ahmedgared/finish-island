//! (3.3.26) A theme from a file the user picked.
//!
//! A theme file is data, never code: exactly one `[data-theme="name"] { ... }` block, and inside it
//! only custom properties that start with `--th-` or `--fill-`, plus the handful of surface values
//! the light themes set. Anything that could reach outside the island (a URL, an @-rule, another
//! selector, a brace inside a value) is refused, and the reason is returned to the page.

// (3.3.54) an imported theme can carry its own artwork, same budget as the premium ones
const MAX_BYTES: usize = 10 * 1024 * 1024;
/// the non --th- values the light themes set (fills, cards, segmented controls)
const ALLOWED: &[&str] = &["--card", "--card-stroke", "--seg-bg", "--seg-thumb", "--tab-off", "--dot-soft"];

/// Read a theme file; Ok((css, name)) or Err(why it was refused).
pub fn read(path: &str) -> Result<(String, String), String> {
    let raw = std::fs::read(path).map_err(|_| "مش قادر أقرا الملف".to_string())?;
    if raw.len() > MAX_BYTES {
        return Err("الملف كبير أوي".into());
    }
    let text = String::from_utf8(raw).map_err(|_| "الملف مش نص UTF-8".to_string())?;
    parse(&text)
}

pub fn parse(text: &str) -> Result<(String, String), String> {
    let src = strip_comments(text);
    let t = src.trim();
    if t.is_empty() {
        return Err("الملف فاضي".into());
    }
    // one selector, then one block
    let rest = t
        .strip_prefix("body[data-theme=\"")
        .or_else(|| t.strip_prefix("[data-theme=\""))
        .ok_or_else(|| "الملف لازم يبدأ بـ [data-theme=\"اسم\"]".to_string())?;
    let (name, rest) = rest.split_once('"').ok_or_else(|| "اسم الثيم مش مقفول".to_string())?;
    if name.len() < 2 || name.len() > 24 || !name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_') {
        return Err("اسم الثيم لازم حروف إنجليزي صغيرة وأرقام وشرطات، من 2 لـ 24".into());
    }
    let rest = rest.trim_start();
    let rest = rest.strip_prefix(']').ok_or_else(|| "بعد الاسم لازم ]".to_string())?;
    let rest = rest.trim_start();
    let body = rest.strip_prefix('{').ok_or_else(|| "بعد الاسم لازم {".to_string())?;
    let close = body.rfind('}').ok_or_else(|| "البلوك مش مقفول".to_string())?;
    if !body[close + 1..].trim().is_empty() {
        return Err("الملف فيه حاجة بعد البلوك؛ ثيم واحد بس في الملف".into());
    }
    let decls = &body[..close];

    // (3.6.22) split declarations on ';' that is not inside parentheses or quotes: an embedded
    // picture is url("data:image/jpeg;base64,...") and its own ';' must not cut the value in half
    let mut parts: Vec<&str> = Vec::new();
    let (mut depth, mut quote, mut start) = (0i32, None::<u8>, 0usize);
    for (i, b) in decls.bytes().enumerate() {
        match quote {
            Some(q) if b == q => quote = None,
            Some(_) => {}
            None => match b {
                b'"' | b'\'' => quote = Some(b),
                b'(' => depth += 1,
                b')' => depth -= 1,
                b';' if depth <= 0 => {
                    parts.push(&decls[start..i]);
                    start = i + 1;
                }
                _ => {}
            },
        }
    }
    parts.push(&decls[start..]);

    let mut out = String::new();
    for part in parts {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let (k, v) = part.split_once(':').ok_or_else(|| format!("سطر مش مفهوم: {part}"))?;
        let (k, v) = (k.trim(), v.trim());
        if !k.starts_with("--") || !(k.starts_with("--th-") || k.starts_with("--fill-") || ALLOWED.contains(&k)) {
            return Err(format!("{k} مش من قيم الثيم المسموحة"));
        }
        if v.is_empty() {
            return Err(format!("{k} من غير قيمة"));
        }
        let low = v.to_ascii_lowercase();
        // (3.6.20) a theme may carry its own picture, embedded: url("data:image/...;base64,...")
        // is allowed, any other url( still is not - the file must never reach the network.
        let mut rest = low.as_str();
        let mut external_url = false;
        while let Some(i) = rest.find("url(") {
            let after = rest[i + 4..].trim_start_matches(['"', '\'']);
            if !(after.starts_with("data:image/png;base64,")
                || after.starts_with("data:image/jpeg;base64,")
                || after.starts_with("data:image/webp;base64,"))
            {
                external_url = true;
                break;
            }
            rest = &rest[i + 4..];
        }
        if v.contains('{') || v.contains('}') || v.contains('<') || v.contains('>') || v.contains('@') || v.contains('\\')
            || external_url || low.contains("expression") || low.contains("javascript:")
        {
            return Err(format!("قيمة {k} فيها حاجة مش مسموحة"));
        }
        out.push_str(&format!("  {k}: {v};\n"));
    }
    if out.is_empty() {
        return Err("الملف مفيهوش أي قيمة".into());
    }
    Ok((format!("[data-theme=\"{name}\"] {{\n{out}}}\n"), name.to_string()))
}

fn strip_comments(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find("/*") {
        out.push_str(&rest[..i]);
        match rest[i + 2..].find("*/") {
            Some(j) => rest = &rest[i + 2 + j + 2..],
            None => return out,
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn a_good_theme_round_trips() {
        let (css, name) = parse("/* hi */ [data-theme=\"mine\"] {\n --th-bg: #101014;\n --th-text: #fff;\n --fill-1: rgba(0,0,0,.05);\n}\n").unwrap();
        assert_eq!(name, "mine");
        assert!(css.starts_with("[data-theme=\"mine\"] {"));
        assert!(css.contains("--th-bg: #101014;"));
    }

    #[test]
    fn a_body_selector_is_fine() {
        assert!(parse("body[data-theme=\"mine\"] { --th-bg: #000; }").is_ok());
    }

    #[test]
    fn an_embedded_picture_is_fine() {
        assert!(parse("[data-theme=\"mine\"] { --th-bg: url(\"data:image/jpeg;base64,/9j/4AAQ\"); }").is_ok());
        assert!(parse("[data-theme=\"mine\"] { --th-bg: url(data:image/png;base64,iVBORw0KGgo=); }").is_ok());
        assert!(parse("[data-theme=\"mine\"] { --th-bg: url(\"data:text/html;base64,PHNjcmlwdD4=\"); }").is_err());
    }

    #[test]
    fn code_is_refused() {
        assert!(parse("[data-theme=\"x\"] { --th-bg: url(https://evil.example/a.png); }").is_err());
        assert!(parse("[data-theme=\"x\"] { background: red; }").is_err());
        assert!(parse("[data-theme=\"x\"] { --th-bg: #000 } [data-theme=\"y\"] { --th-bg: #fff }").is_err());
        assert!(parse("@import url(x.css);").is_err());
        assert!(parse("[data-theme=\"x\"] { --th-bg: #000; } body { display: none }").is_err());
        assert!(parse("[data-theme=\"BAD NAME\"] { --th-bg: #000; }").is_err());
        // an empty declaration between two semicolons is legal CSS, and the name has to be two
        // characters or more (the "x" this line used was refused for its length, not its values)
        assert!(parse("[data-theme=\"xy\"] { --th-bg: #000;; }").is_ok());
    }
}
