//! (1.8.7) The adhan's sound: Settings › Prayer & Dhikr › "Adhan sound" plays it with the prayer
//! alert (pages/views/adhan.js), and the alert lasts as long as the adhan. Two of them: the Fajr
//! adhan ("الصلاة خير من النوم") and the one for the other prayers. Each is Nova's own
//! (pages/sounds/adhan.mp3, adhan-fajr.mp3) unless one is chosen; a chosen one is copied into
//! Nova's data folder as adhan-custom.<ext> / adhan-fajr-custom.<ext>, its original name in the
//! .txt beside it. Without a Fajr file of its own, Fajr uses the other one. The pages play
//! https://nova.island/adhan-audio and /adhan-fajr-audio, which nova-web answers from here.
use std::path::PathBuf;

use serde_json::{json, Value};

const EXTS: &[&str] = &["mp3", "m4a", "ogg", "opus", "wav", "aac"];
/// a few minutes of audio is well under this
const MAX_BYTES: u64 = 30 * 1024 * 1024;

/// "fajr" or the others ("")
fn stem(fajr: bool) -> &'static str {
    if fajr {
        "adhan-fajr-custom"
    } else {
        "adhan-custom"
    }
}

pub fn custom(fajr: bool) -> Option<PathBuf> {
    let dir = crate::data_dir();
    EXTS.iter().map(|e| dir.join(format!("{}.{e}", stem(fajr)))).find(|p| p.is_file())
}

/// Points nova-web at the chosen files (or back at Nova's own). At start and after a change.
pub fn apply() {
    nova_web::set_adhan_file(false, custom(false));
    nova_web::set_adhan_file(true, custom(true));
}

fn one(fajr: bool) -> Value {
    let name = custom(fajr).map(|_| std::fs::read_to_string(crate::data_dir().join(format!("{}.txt", stem(fajr)))).unwrap_or_else(|_| "adhan".into()));
    let own = nova_web::asset(if fajr { "sounds/adhan-fajr.mp3" } else { "sounds/adhan.mp3" }).is_some();
    let muezzin = chosen_id(fajr);
    json!({ "name": name, "custom": name.is_some(), "hasDefault": own, "muezzin": if muezzin.is_empty() { Value::Null } else { Value::String(muezzin) } })
}

/// {main: {name, custom, hasDefault, muezzin}, fajr: {...}, muezzins: [...], cached: [ids]} for Settings.
pub fn info() -> Value {
    let cached: Vec<String> = muezzins()["recordings"].as_array().map(|a| a.iter().filter_map(|r| r["id"].as_str()).filter(|id| cached_ok(id)).map(str::to_string).collect()).unwrap_or_default();
    json!({ "main": one(false), "fajr": one(true), "muezzins": muezzins()["recordings"].clone(), "cached": cached })
}

fn clear(fajr: bool) {
    let dir = crate::data_dir();
    for e in EXTS {
        let _ = std::fs::remove_file(dir.join(format!("{}.{e}", stem(fajr))));
    }
    let _ = std::fs::remove_file(dir.join(format!("{}.txt", stem(fajr))));
    set_id(fajr, "");
}

/// Takes a file the user picked: {ok} or {error}.
pub fn set_file(fajr: bool, path: &str) -> Value {
    let p = PathBuf::from(path);
    let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    if !EXTS.contains(&ext.as_str()) {
        return json!({ "error": "type" });
    }
    if std::fs::metadata(&p).map(|m| m.len()).unwrap_or(u64::MAX) > MAX_BYTES {
        return json!({ "error": "size" });
    }
    clear(fajr);
    let dir = crate::data_dir();
    if std::fs::copy(&p, dir.join(format!("{}.{ext}", stem(fajr)))).is_err() {
        clear(fajr);
        return json!({ "error": "copy" });
    }
    let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("adhan").to_string();
    let _ = std::fs::write(dir.join(format!("{}.txt", stem(fajr))), name);
    set_id(fajr, "");
    nova_core::log::info(if fajr { "adhan: own Fajr file chosen" } else { "adhan: own file chosen" });
    apply();
    json!({ "ok": true })
}

/// Back to Nova's own adhan.
pub fn reset(fajr: bool) {
    clear(fajr);
    apply();
}

// --- (3.3.13) the muezzin picker -------------------------------------------------------------
// Settings › Prayer & Dhikr › Muezzin: recordings whose licences were checked one by one on
// Wikimedia Commons, kept in assets/muezzins.json with the author, the licence, the source page
// and the SHA-256 of the MP3 built from it. Nothing is bundled: the one that is picked is fetched
// once from this build's release assets (adhan-audio-v1) into the data folder, checked against
// that SHA-256, and played from there ever after. A pick is remembered in adhan-muezzin.txt (and
// adhan-muezzin-fajr.txt), so Settings shows which one it is and the file can be fetched again.

const MUEZZINS: &str = include_str!("../assets/muezzins.json");

/// The recordings the picker offers (assets/muezzins.json).
pub fn muezzins() -> Value {
    serde_json::from_str::<Value>(MUEZZINS).unwrap_or_else(|_| json!({ "version": 0, "recordings": [] }))
}

fn record(id: &str) -> Option<Value> {
    muezzins()["recordings"].as_array()?.iter().find(|r| r["id"].as_str() == Some(id)).cloned()
}

fn id_stem(fajr: bool) -> &'static str {
    if fajr {
        "adhan-muezzin-fajr"
    } else {
        "adhan-muezzin"
    }
}

/// The muezzin recording picked for this adhan ("" when none).
fn chosen_id(fajr: bool) -> String {
    std::fs::read_to_string(crate::data_dir().join(format!("{}.txt", id_stem(fajr)))).unwrap_or_default().trim().to_string()
}

fn set_id(fajr: bool, id: &str) {
    let p = crate::data_dir().join(format!("{}.txt", id_stem(fajr)));
    if id.is_empty() {
        let _ = std::fs::remove_file(p);
    } else {
        let _ = std::fs::write(p, id);
    }
}

/// Where a fetched recording is kept, one file per recording so switching back needs no network.
fn cached_path(id: &str) -> PathBuf {
    crate::data_dir().join(format!("adhan-{id}.mp3"))
}

fn sha256_hex(b: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect()
}

/// A cached file that still matches the manifest's SHA-256 (a half-written file does not).
fn cached_ok(id: &str) -> bool {
    let want = record(id).and_then(|r| r["sha256"].as_str().map(str::to_string)).unwrap_or_default();
    !want.is_empty() && std::fs::read(cached_path(id)).map(|b| sha256_hex(&b) == want).unwrap_or(false)
}

/// Fetches a recording into the data folder (once), checking it against the manifest. Blocking:
/// call it from a worker thread. {ok} or {error, detail?}.
pub fn fetch(id: &str) -> Value {
    let Some(rec) = record(id) else {
        return json!({ "error": "unknown" });
    };
    if cached_ok(id) {
        return json!({ "ok": true, "cached": true });
    }
    let (Some(url), Some(want)) = (rec["url"].as_str(), rec["sha256"].as_str()) else {
        return json!({ "error": "unknown" });
    };
    nova_core::log::info(&format!("adhan: fetching {id}"));
    let r = match nova_core::http::get(url, 120_000) {
        Ok(r) => r,
        Err(e) => {
            nova_core::log::info(&format!("adhan: fetch of {id} failed: {e}"));
            return json!({ "error": "net", "detail": e });
        }
    };
    if !r.ok() {
        nova_core::log::info(&format!("adhan: fetch of {id} answered HTTP {}", r.status));
        return json!({ "error": "http", "status": r.status });
    }
    let got = sha256_hex(&r.body);
    if got != want {
        nova_core::log::info(&format!("adhan: fetch of {id} failed the checksum ({} bytes)", r.body.len()));
        return json!({ "error": "checksum", "bytes": r.body.len() });
    }
    if std::fs::write(cached_path(id), &r.body).is_err() {
        return json!({ "error": "write" });
    }
    nova_core::log::info(&format!("adhan: {id} kept ({} bytes)", r.body.len()));
    json!({ "ok": true, "bytes": r.body.len() })
}

/// Makes a fetched recording this adhan's file ("" puts Finish Island's own back). {ok} or {error}.
pub fn use_muezzin(fajr: bool, id: &str) -> Value {
    if id.is_empty() {
        // back to no muezzin: the recording goes, a file of the user's own stays
        if !chosen_id(fajr).is_empty() {
            reset(fajr);
        }
        return json!({ "ok": true });
    }
    let Some(rec) = record(id) else {
        return json!({ "error": "unknown" });
    };
    let src = cached_path(id);
    if !cached_ok(id) {
        return json!({ "error": "missing" });
    }
    clear(fajr);
    let dir = crate::data_dir();
    if std::fs::copy(&src, dir.join(format!("{}.mp3", stem(fajr)))).is_err() {
        clear(fajr);
        return json!({ "error": "copy" });
    }
    let name = match (rec["nameAr"].as_str(), rec["placeAr"].as_str()) {
        (Some(n), Some(p)) if !p.is_empty() => format!("{n} — {p}"),
        (Some(n), _) => n.to_string(),
        _ => "adhan".to_string(),
    };
    let _ = std::fs::write(dir.join(format!("{}.txt", stem(fajr))), &name);
    set_id(fajr, id);
    nova_core::log::info(&format!("adhan: muezzin {id} chosen{}", if fajr { " (Fajr)" } else { "" }));
    apply();
    json!({ "ok": true })
}

/// The Commons page a recording came from (Settings › Muezzin › Source).
pub fn source(id: &str) -> Option<String> {
    record(id).and_then(|r| r["source"].as_str().map(str::to_string))
}
