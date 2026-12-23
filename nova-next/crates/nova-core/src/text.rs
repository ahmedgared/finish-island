//! (3.6.10) Cutting text without splitting a letter.
//!
//! `String::truncate` and `&s[..n]` count bytes, and every Arabic letter is two of them, so a byte
//! cut lands in the middle of a letter and panics on `is_char_boundary`. The updater did exactly
//! that to the release notes (Arabic first, 21,931 bytes, cut at 20,000) and the app died on start.
//! Every cut of a piece of text in this app goes through one of these two functions.

/// At most `max` bytes of `s`, ending on a character boundary so it is still whole text.
/// Never longer than `max`, and it may stop up to three bytes short when `max` falls inside a
/// character (an Arabic letter is 2 bytes, an emoji up to 4).
pub fn clip_bytes(s: &str, max: usize) -> &str {
    if s.len() <= max {
        return s;
    }
    let mut end = max;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

/// The first `max` characters of `s` (not bytes), as a borrowed slice.
pub fn clip_chars(s: &str, max: usize) -> &str {
    match s.char_indices().nth(max) {
        Some((i, _)) => &s[..i],
        None => s,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The class of bug this module exists for: a byte cut inside a multi-byte letter.
    #[test]
    fn a_byte_cut_never_splits_a_letter() {
        let s = "حي على الفلاح، تحديث فينش آيلاند 3.6.10: الإذاعة بقت بتشتغل، ووقت الصلاة بصيغة ١٢ ساعة، والدوك اتشال خالص.";
        for max in 0..=s.len() + 4 {
            let cut = clip_bytes(s, max);
            assert!(cut.len() <= max, "cut at {max} is {} bytes", cut.len());
            assert!(s.starts_with(cut), "cut at {max} is not the start of the text");
            if max < s.len() {
                assert!(max - cut.len() < 4, "cut at {max} stopped {} bytes short", max - cut.len());
            }
        }
        assert_eq!(clip_bytes(s, s.len()), s);
        assert_eq!(clip_bytes(s, 0), "");
        assert_eq!(clip_bytes("", 10), "");
    }

    #[test]
    fn characters_are_counted_not_bytes() {
        let s = "حي على الفلاح";
        assert_eq!(clip_chars(s, 2), "حي");
        assert_eq!(clip_chars(s, 1000), s);
        assert_eq!(clip_chars(s, 0), "");
        // an emoji is one character and four bytes: a byte cut would split it, a char cut cannot
        let e = "ok 👍🏽 done";
        assert_eq!(clip_bytes(e, 4), "ok ");
        assert_eq!(clip_chars(e, 4), "ok 👍");
    }
}
