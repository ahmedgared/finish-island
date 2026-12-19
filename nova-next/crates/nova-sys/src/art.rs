//! (3.3.73) The artwork for what is playing, from the file itself.
//!
//! The media session hands over a thumbnail only when the player publishes one: VLC playing an
//! mp4 publishes nothing, so the island fell back to its music-note placeholder. This reads the
//! file's own cover (MP4 `covr`, ID3 `APIC`, FLAC `PICTURE`) and, for a video with no cover, leaves
//! it to the page to grab a frame. Everything here is bounded and quiet: a file that is too big, on
//! a slow path, or not the shape we expect simply answers None and the placeholder stays.
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;

/// Bigger than this and we do not read it for tags: a video's cover lives near the front anyway,
/// and a 4 GB file must not be pulled into memory on the status thread.
const MAX_TAG_READ: u64 = 48 * 1024 * 1024;

/// One cache entry per file, so switching back to a track does not read it again.
static CACHE: Mutex<Vec<(String, Option<(String, Vec<u8>)>)>> = Mutex::new(Vec::new());

fn key(path: &Path) -> String {
    let md = std::fs::metadata(path).ok();
    let size = md.as_ref().map(|m| m.len()).unwrap_or(0);
    let mtime = md
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("{}|{}|{}", path.display(), size, mtime)
}

/// Where the file that is playing lives, when we can tell. Only the players this build knows how
/// to read: VLC keeps its recent items in its own settings file, the island's own player already
/// holds the paths, and a title that is itself a path is used as it is.
pub fn path_for(app: &str, title: &str) -> Option<PathBuf> {
    let t = title.trim();
    if t.is_empty() {
        return None;
    }
    let direct = PathBuf::from(t);
    if direct.is_absolute() && direct.is_file() {
        return Some(direct);
    }
    let is_vlc = app.to_ascii_lowercase().contains("vlc");
    if is_vlc {
        if let Some(p) = vlc_recent(t) {
            return Some(p);
        }
    }
    None
}

/// VLC's own list of recent items: `[RecentsMRL] list=...` in its settings file. The entries are
/// full paths or file:// URLs; the one whose file name matches the title wins.
fn vlc_recent(title: &str) -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA").map(PathBuf::from)?;
    let ini = base.join("vlc").join("vlc-qt-interface.ini");
    let text = std::fs::read_to_string(ini).ok()?;
    let want = title.trim().to_lowercase();
    for line in text.lines() {
        let line = line.trim();
        let Some((_, rest)) = line.split_once('=') else { continue };
        for item in rest.split(',') {
            let item = item.trim().trim_matches('"');
            if item.is_empty() {
                continue;
            }
            let path = if let Some(rest) = item.strip_prefix("file:///") {
                let decoded = percent_decode(rest);
                PathBuf::from(decoded.replace('/', "\\"))
            } else {
                PathBuf::from(item)
            };
            let name = path.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
            let stem = name.rsplit_once('.').map(|(a, _)| a.to_string()).unwrap_or(name.clone());
            if name == want || stem == want || stem.contains(&want) || want.contains(&stem) {
                if path.is_file() {
                    return Some(path);
                }
            }
        }
    }
    None
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            let hex = std::str::from_utf8(&b[i + 1..i + 3]).ok().and_then(|h| u8::from_str_radix(h, 16).ok());
            if let Some(v) = hex {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

/// The cover inside a media file: (mime, bytes). None when the file has none, is too big, or is
/// not a shape this build reads.
pub fn cover(path: &Path) -> Option<(String, Vec<u8>)> {
    let k = key(path);
    if let Ok(c) = CACHE.lock() {
        if let Some((_, hit)) = c.iter().find(|(ck, _)| *ck == k) {
            return hit.clone();
        }
    }
    let found = read_cover(path);
    if let Ok(mut c) = CACHE.lock() {
        if c.len() > 64 {
            c.remove(0);
        }
        c.push((k, found.clone()));
    }
    found
}

fn read_cover(path: &Path) -> Option<(String, Vec<u8>)> {
    let md = std::fs::metadata(path).ok()?;
    if md.len() == 0 || md.len() > MAX_TAG_READ {
        return None;
    }
    let data = std::fs::read(path).ok()?;
    let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    match ext.as_str() {
        "mp4" | "m4a" | "m4v" | "mov" => mp4_cover(&data),
        "mp3" => id3_cover(&data),
        "flac" => flac_cover(&data),
        _ => None,
    }
}

fn be32(d: &[u8], at: usize) -> Option<u32> {
    let s = d.get(at..at + 4)?;
    Some(u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}

/// Walk the MP4 boxes for `covr` and take the image inside its `data` box.
fn mp4_cover(d: &[u8]) -> Option<(String, Vec<u8>)> {
    fn walk(d: &[u8], from: usize, to: usize, depth: u32) -> Option<(String, Vec<u8>)> {
        if depth > 8 {
            return None;
        }
        let mut at = from;
        while at + 8 <= to {
            let size = be32(d, at)? as usize;
            let kind = d.get(at + 4..at + 8)?;
            let end = if size == 0 { to } else { (at + size).min(to) };
            if end <= at + 8 {
                break;
            }
            if kind == b"covr" {
                // inside: one or more `data` boxes: 4 size, 4 'data', 4 type, 4 locale, payload
                let mut p = at + 8;
                while p + 16 <= end {
                    let dsize = be32(d, p)? as usize;
                    let dkind = d.get(p + 4..p + 8)?;
                    if dkind == b"data" && dsize >= 16 {
                        let ty = be32(d, p + 8)?;
                        let body = d.get(p + 16..(p + dsize).min(end))?;
                        let mime = match ty {
                            13 => "image/jpeg",
                            14 => "image/png",
                            _ => "image/jpeg",
                        };
                        return Some((mime.to_string(), body.to_vec()));
                    }
                    if dsize < 8 {
                        break;
                    }
                    p += dsize;
                }
            }
            if kind == b"moov" || kind == b"udta" || kind == b"meta" || kind == b"ilst" {
                // `meta` carries a 4-byte version/flags before its children
                let start = if kind == b"meta" { at + 12 } else { at + 8 };
                if let Some(hit) = walk(d, start.min(end), end, depth + 1) {
                    return Some(hit);
                }
            }
            at = end;
        }
        None
    }
    let len = d.len();
    walk(d, 0, len, 0)
}

/// An ID3v2 APIC frame: the attached picture.
fn id3_cover(d: &[u8]) -> Option<(String, Vec<u8>)> {
    if d.len() < 10 || &d[0..3] != b"ID3" {
        return None;
    }
    let ver = d[3];
    let flags = d[5];
    let size = ((d[6] as usize & 0x7f) << 21) | ((d[7] as usize & 0x7f) << 14) | ((d[8] as usize & 0x7f) << 7) | (d[9] as usize & 0x7f);
    let mut at = 10usize;
    if flags & 0x40 != 0 {
        // extended header: its own size field
        let ext = be32(d, at)? as usize;
        at += if ver >= 4 { ext } else { ext + 4 };
    }
    let end = (10 + size).min(d.len());
    while at + 10 <= end {
        let id = &d[at..at + 4];
        if id.iter().all(|b| *b == 0) {
            break;
        }
        let fsize = if ver >= 4 {
            ((d[at + 4] as usize & 0x7f) << 21) | ((d[at + 5] as usize & 0x7f) << 14) | ((d[at + 6] as usize & 0x7f) << 7) | (d[at + 7] as usize & 0x7f)
        } else {
            be32(d, at + 4)? as usize
        };
        let body = at + 10;
        let fend = (body + fsize).min(end);
        if id == b"APIC" && fsize > 4 {
            let enc = d[body];
            let mut p = body + 1;
            // mime: latin-1, null-terminated
            let mime_start = p;
            while p < fend && d[p] != 0 {
                p += 1;
            }
            let mime = String::from_utf8_lossy(&d[mime_start..p]).to_string();
            p += 1; // the null
            p += 1; // picture type
            // description: null-terminated, two bytes per character in UTF-16
            if enc == 1 || enc == 2 {
                while p + 1 < fend && !(d[p] == 0 && d[p + 1] == 0) {
                    p += 2;
                }
                p += 2;
            } else {
                while p < fend && d[p] != 0 {
                    p += 1;
                }
                p += 1;
            }
            if p < fend {
                let mime = if mime.is_empty() { "image/jpeg".to_string() } else { mime };
                return Some((mime, d[p..fend].to_vec()));
            }
        }
        if fsize == 0 {
            break;
        }
        at = body + fsize;
    }
    None
}

/// A FLAC PICTURE metadata block.
fn flac_cover(d: &[u8]) -> Option<(String, Vec<u8>)> {
    if d.len() < 8 || &d[0..4] != b"fLaC" {
        return None;
    }
    let mut at = 4usize;
    while at + 4 <= d.len() {
        let header = d[at];
        let last = header & 0x80 != 0;
        let ty = header & 0x7f;
        let len = ((d[at + 1] as usize) << 16) | ((d[at + 2] as usize) << 8) | d[at + 3] as usize;
        let body = at + 4;
        let end = (body + len).min(d.len());
        if ty == 6 && len > 32 {
            let mlen = be32(d, body + 4)? as usize;
            let mime = String::from_utf8_lossy(d.get(body + 8..body + 8 + mlen)?).to_string();
            let mut p = body + 8 + mlen;
            let dlen = be32(d, p)? as usize;
            p += 4 + dlen + 16;
            let ilen = be32(d, p)? as usize;
            p += 4;
            if p + ilen <= end {
                return Some((if mime.is_empty() { "image/jpeg".into() } else { mime }, d[p..p + ilen].to_vec()));
            }
        }
        if last {
            break;
        }
        at = body + len;
    }
    None
}
