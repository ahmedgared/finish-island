//! Updates from the GitHub releases (updater.js, electron-updater): latest.yml is checked a minute
//! after start and every 6 hours, a newer version is downloaded in the background and checked
//! against its SHA-512, then offered on the island ("Update ready · Restart"). An update that is
//! never accepted is installed when the app quits. Only the installed app updates; the Microsoft
//! Store version is updated by the Store.
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{Arc, Mutex},
};

use serde_json::json;
use sha2::{Digest, Sha512};

use crate::ctx::{now_ms, Ctx, Wake};

// (3.0.1) this fork's own releases, never the upstream project's: upstream publishes a build
// that would replace this one. Until a release here carries latest.yml (electron-builder's
// manifest), a check finds nothing to offer and offers nothing.
pub const FEED: &str = "https://github.com/ahmedgared/finish-island/releases/latest/download/";

/// (3.3.33) What the release says about itself: `notes.md`, published beside latest.yml in the
/// release. Written in Arabic and English, and shown inside the app, so an update explains itself
/// instead of sending the user to GitHub. A release without it simply has no notes to show.
pub const NOTES: &str = "notes.md";

/// (3.6.10) How much of a release's notes the app keeps. Counted in characters, not bytes: the
/// notes are Arabic and English, and the cap used to be applied with `String::truncate`, which cuts
/// at a byte and panicked inside a letter (updater.rs:374 in 3.6.9, on start, every start).
const NOTES_CHARS: usize = 20000;

/// The release page for a version, for "open on GitHub" beside the notes.
pub fn release_url(version: &str) -> String {
    format!("https://github.com/ahmedgared/finish-island/releases/tag/v{version}")
}

/// %LOCALAPPDATA%\FinishIsland\update.log: what the installer and this app did on an update, in
/// one file the user can send. Empty when there is no %LOCALAPPDATA% (never on Windows).
pub fn update_log_path() -> PathBuf {
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_default().join("FinishIsland").join("update.log")
}

/// Appends one line to update.log. Failures are ignored: the update itself must not depend on it.
pub fn update_log(line: &str) {
    let path = update_log_path();
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
        use std::io::Write;
        let _ = writeln!(f, "{} {line}", nova_core::log::iso_now());
    }
}

/// Starts the installer outside this process's tree (and out of its job object when Windows allows
/// it), so the installer's own "close the app" step can't close the installer too.
#[cfg(windows)]
fn spawn_detached(file: &std::path::Path, args: &[String]) -> std::io::Result<std::process::Child> {
    use std::os::windows::process::CommandExt;
    const DETACHED_PROCESS: u32 = 0x0000_0008;
    const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
    const CREATE_BREAKAWAY_FROM_JOB: u32 = 0x0100_0000;
    std::process::Command::new(file)
        .args(args)
        .creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP | CREATE_BREAKAWAY_FROM_JOB)
        .spawn()
}

#[cfg(not(windows))]
fn spawn_detached(file: &std::path::Path, args: &[String]) -> std::io::Result<std::process::Child> {
    std::process::Command::new(file).args(args).spawn()
}
const FIRST_MS: u64 = 60 * 1000;
const EVERY_MS: u64 = 6 * 60 * 60 * 1000;
const DAY_MS: f64 = 24.0 * 60.0 * 60.0 * 1000.0;

/// What latest.yml says about the newest release.
#[derive(Debug, PartialEq)]
pub struct Release {
    pub version: String,
    pub path: String,
    pub sha512: String,
    /// the installer's size, when the manifest states it
    pub size: Option<u64>,
}

/// The top-level `version`, `path` and `sha512` of latest.yml (electron-builder writes them flat).
pub fn parse_latest(yml: &str) -> Option<Release> {
    let mut get = HashMap::new();
    for line in yml.lines() {
        if line.starts_with([' ', '-', '#']) {
            continue;
        }
        if let Some((k, v)) = line.split_once(':') {
            get.insert(k.trim().to_string(), v.trim().trim_matches(['\'', '"']).to_string());
        }
    }
    let r = Release {
        version: get.remove("version")?,
        path: get.remove("path")?,
        sha512: get.remove("sha512")?,
        size: get.remove("size").and_then(|v| v.parse::<u64>().ok()),
    };
    (!r.version.is_empty() && !r.path.is_empty() && !r.sha512.is_empty()).then_some(r)
}

/// semver: a.b.c newer than the running version (a pre-release is older than its release)
/// (3.6.51) Whether a start should announce the update its marker names as failed: only while that
/// version is still ahead of the one running. A marker for the same build, or for a build this start
/// has already gone past (a manual install over an older failed attempt), is stale and stays quiet.
pub fn report_wanted(want: &str, now: &str) -> bool {
    !want.is_empty() && newer(want, now)
}

pub fn newer(a: &str, b: &str) -> bool {
    let split = |s: &str| {
        // build metadata (+...) has no say in the order
        let s = s.split_once('+').map_or(s, |(v, _)| v);
        let (core, pre) = s.split_once('-').unwrap_or((s, ""));
        let n: Vec<u64> = core.split('.').map(|p| p.parse().unwrap_or(0)).collect();
        ((n.first().copied().unwrap_or(0), n.get(1).copied().unwrap_or(0), n.get(2).copied().unwrap_or(0)), pre.to_string())
    };
    let ((ca, pa), (cb, pb)) = (split(a), split(b));
    if ca != cb {
        return ca > cb;
    }
    match (pa.is_empty(), pb.is_empty()) {
        (true, false) => true,
        (false, true) | (true, true) => false,
        (false, false) => pre_newer(&pa, &pb),
    }
}

/// (1.8.7) SemVer's pre-release order: part by part, numbers as numbers (beta.10 after beta.2),
/// a number before a word, and more parts after fewer when the rest is the same.
fn pre_newer(a: &str, b: &str) -> bool {
    let (mut x, mut y) = (a.split('.'), b.split('.'));
    loop {
        match (x.next(), y.next()) {
            (Some(p), Some(q)) => {
                let o = match (p.parse::<u64>(), q.parse::<u64>()) {
                    (Ok(m), Ok(n)) => m.cmp(&n),
                    (Ok(_), Err(_)) => std::cmp::Ordering::Less,
                    (Err(_), Ok(_)) => std::cmp::Ordering::Greater,
                    (Err(_), Err(_)) => p.cmp(q),
                };
                if o != std::cmp::Ordering::Equal {
                    return o == std::cmp::Ordering::Greater;
                }
            }
            (Some(_), None) => return true,
            (None, _) => return false,
        }
    }
}

fn sha512_b64(bytes: &[u8]) -> String {
    nova_sys::media::base64(&Sha512::digest(bytes))
}

fn sha512_hex(bytes: &[u8]) -> String {
    Sha512::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

fn short_hash(s: &str) -> String {
    s.chars().take(12).collect()
}

/// (3.3.59) A manifest hash is compared the way it was written: electron-builder writes base64,
/// other tools write hex, either case, and a trailing newline or a quote is not part of it. Before
/// this the app compared its own base64 with the manifest string as-is, so one stray character - or
/// a hex manifest - failed a file that was perfectly good, and said "checksum mismatch".
fn same_hash(bytes: &[u8], want: &str) -> bool {
    let want: String = want
        .trim()
        .trim_matches(['\'', '"'])
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .to_ascii_lowercase();
    if want.is_empty() {
        return false;
    }
    want == sha512_b64(bytes).to_ascii_lowercase() || want == sha512_hex(bytes)
}

/// A file name from latest.yml, kept to a plain name in the pending folder.
fn safe_name(p: &str) -> Option<String> {
    let name = p.rsplit(['/', '\\']).next()?;
    (!name.is_empty() && name.ends_with(".exe") && !name.contains("..")).then(|| name.to_string())
}

struct State {
    /// the newest release's notes.md, as it was when the update was found ("" when there is none)
    notes: String,
    enabled: bool,
    ready: Option<(String, PathBuf, String)>, // version, file, its sha512 (latest.yml's)
    installing: bool,
    check_failed: bool,
    check_reason: String,
    logged: HashMap<String, f64>,
}

pub struct Updater {
    ctx: Ctx,
    feed: String,
    pending: PathBuf,
    /// written before the installer runs, cleared when a start sees the new version
    marker: PathBuf,
    first_ms: u64,
    st: Mutex<State>,
    wake: Wake,
}

impl Updater {
    /// `feed`: the folder holding latest.yml and the installers; `pending`: where downloads wait.
    pub fn new(ctx: Ctx, feed: &str, pending: PathBuf, first_ms: Option<u64>) -> Arc<Updater> {
        let on = ctx.on("autoUpdate");
        let marker = update_log_path().with_file_name("update.pending");
        Arc::new(Updater {
            ctx,
            feed: feed.to_string(),
            pending,
            marker,
            first_ms: first_ms.unwrap_or(FIRST_MS),
            st: Mutex::new(State { notes: String::new(), enabled: on, ready: None, installing: false, check_failed: false, check_reason: String::new(), logged: HashMap::new() }),
            wake: Wake::new(),
        })
    }

    /// (3.3.17) an update was started and this app is still the old version: the installer didn't
    /// finish. The island says so in words, and update.log holds the steps that got there.
    fn report_failed_update(&self) {
        let Ok(text) = std::fs::read_to_string(&self.marker) else { return };
        let _ = std::fs::remove_file(&self.marker);
        let want = serde_json::from_str::<serde_json::Value>(&text).ok()
            .and_then(|j| j["version"].as_str().map(str::to_string))
            .unwrap_or_default();
        let now = env!("CARGO_PKG_VERSION");
        // (3.6.51) Only announce a failure while the version the marker names is still newer than
        // this start. He installed 3.6.50 by hand from the setup link over a marker left by an
        // earlier attempt, and the next start told him "Update didn't start" about a version he had
        // already gone past. `want == now` covered only the exact match.
        if !report_wanted(&want, now) {
            return;
        }
        update_log(&format!("this start is {now}: the update to {want} didn't finish"));
        nova_core::log::error(&format!("update {want} didn't finish (still {now})"));
        // the last lines of update.log say why: the installer writes its own steps there
        let tail = std::fs::read_to_string(update_log_path()).unwrap_or_default();
        let reason: Vec<&str> = tail.lines().rev().take(3).collect::<Vec<_>>().into_iter().rev().collect();
        std::thread::sleep(std::time::Duration::from_secs(4));
        self.ctx.send("update", json!({
            "version": null,
            "failed": true,
            "wanted": want,
            "reason": reason.join(" | "),
            "log": update_log_path().to_string_lossy(),
        }));
    }

    pub fn start(self: &Arc<Self>) {
        let me = self.clone();
        std::thread::spawn(move || {
            me.report_failed_update();
            let mut first = true;
            loop {
                if !me.st.lock().unwrap_or_else(|p| p.into_inner()).enabled {
                    me.wake.sleep(60 * 60 * 1000);
                    first = true;
                    continue;
                }
                // turned on (again): the first check a minute later, like setEnabled
                if me.wake.sleep(if first { me.first_ms } else { EVERY_MS }) {
                    first = true;
                    continue;
                }
                first = false;
                me.check_safely();
            }
        });
    }

    /// One short line per kind of failure, at most once a day; none while offline.
    fn log_error(&self, what: &str, msg: &str) {
        let mut st = self.st.lock().unwrap_or_else(|p| p.into_inner());
        st.check_failed = true;
        st.check_reason = format!("{what}: {msg}");
        let offline = ["fetch failed", "timeout", "network unavailable", "12007", "12029", "12002"].iter().any(|w| msg.contains(w));
        if offline {
            return;
        }
        let key = format!("{what}: {msg}");
        if now_ms() - st.logged.get(&key).copied().unwrap_or(0.0) < DAY_MS {
            return;
        }
        st.logged.insert(key.clone(), now_ms());
        drop(st);
        nova_core::log::info(&format!("update {key}"));
    }

    /// (3.6.10) A check must never be able to take the app down. The notes are Arabic text off the
    /// network, so anything inside a check that panics is caught here, written to nova.log, and
    /// counted as a failed check: the island keeps running and the next check tries again.
    fn check_safely(&self) {
        let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.check()));
        let Err(cause) = ran else { return };
        let what = cause
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| cause.downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "unknown panic".to_string());
        nova_core::log::error(&format!("update check stopped by a panic: {what}"));
        let mut st = self.st.lock().unwrap_or_else(|p| p.into_inner());
        st.check_failed = true;
        st.check_reason = format!("check: {what}");
    }

    fn check(&self) {
        // a ready update is offered again on every check until it is installed
        let (ready, notes) = {
            let st = self.st.lock().unwrap_or_else(|p| p.into_inner());
            (st.ready.as_ref().map(|r| r.0.clone()), st.notes.clone())
        };
        if let Some(v) = ready {
            self.ctx.send("update", json!({ "version": v, "notes": notes, "url": release_url(&v) }));
            return;
        }
        {
            let mut st = self.st.lock().unwrap_or_else(|p| p.into_inner());
            st.check_failed = false;
            st.check_reason.clear();
        }
        let yml = match nova_core::http::get(&format!("{}latest.yml", self.feed), 30000) {
            Ok(r) if r.ok() => r.text(),
            // (3.0.1) no latest.yml in the feed: nothing has been published there yet. That is
            // "nothing newer", not a failure, so a check says the app is up to date.
            Ok(r) if r.status == 404 => {
                nova_core::log::info("update check: no latest.yml in the feed, nothing to offer");
                return;
            }
            Ok(r) => return self.log_error("http", &format!("latest.yml answered HTTP {}", r.status)),
            Err(e) => return self.log_error("network", &e),
        };
        let Some(rel) = parse_latest(&yml) else { return self.log_error("manifest", "latest.yml can't be read") };
        if !newer(&rel.version, crate::news::VERSION) {
            return;
        }
        let Some(name) = safe_name(&rel.path) else { return self.log_error("manifest", "bad file name in latest.yml") };
        let file = self.pending.join(&name);
        // already downloaded earlier (the app was closed before installing it)
        let have = std::fs::read(&file).ok().filter(|b| same_hash(b, &rel.sha512));
        if have.is_none() {
            nova_core::log::info(&format!("update {} available, downloading", rel.version));
            let url = format!("{}{}", self.feed, nova_core::http::encode_component(&name));
            let mut body = Vec::new();
            let mut failure: Option<(&str, String)> = None;
            // (3.3.59) two attempts: a transfer that stopped early, or one corrupted byte, is worth a
            // clean retry before the user is told anything. Each attempt names its own failure.
            for attempt in 1..=2u32 {
                let r = match nova_core::http::get(&url, 10 * 60 * 1000) {
                    Ok(r) if r.ok() => r,
                    Ok(r) => return self.log_error("http", &format!("the installer answered HTTP {}", r.status)),
                    Err(e) => return self.log_error("network", &e),
                };
                // the size is checked before the hash: a short file is a short file, not a bad checksum
                let want_len = rel.size.map(|v| v as usize).filter(|v| *v > 0).unwrap_or(r.content_length);
                if want_len > 0 && r.body.len() != want_len {
                    let why = format!("downloaded {} of {} bytes", r.body.len(), want_len);
                    nova_core::log::info(&format!("update {} attempt {attempt}: {why}", rel.version));
                    body = r.body;
                    failure = Some(("size", why));
                    continue;
                }
                if !same_hash(&r.body, &rel.sha512) {
                    let got = sha512_b64(&r.body);
                    let why = format!("file is {} bytes, sha512 {} is not the {} the release lists", r.body.len(), short_hash(&got), short_hash(&rel.sha512));
                    nova_core::log::info(&format!("update {} attempt {attempt}: {why}", rel.version));
                    body = r.body;
                    failure = Some(("checksum", why));
                    continue;
                }
                body = r.body;
                failure = None;
                break;
            }
            if let Some((kind, why)) = failure {
                return self.log_error(kind, &why);
            }
            let _ = std::fs::remove_dir_all(&self.pending);
            if let Err(e) = std::fs::create_dir_all(&self.pending).and_then(|_| std::fs::write(&file, &body)) {
                return self.log_error("write", &e.to_string());
            }
            // what lands on disk is what gets verified later, so it is read back and checked here too
            if std::fs::read(&file).ok().map(|b| same_hash(&b, &rel.sha512)) != Some(true) {
                return self.log_error("write", "the file did not read back the same after writing it");
            }
        }
        // (3.3.33) the release's own notes, so the app can explain the update without GitHub.
        // Best effort: an old release without notes.md just has nothing to show.
        // (3.3.36) capped: a release note is a page of text, and a slow answer must never hold the
        // updater up for long (it runs on its own thread, but a stuck check delays the offer)
        let notes = match nova_core::http::get(&format!("{}{}", self.feed, NOTES), 8000) {
            Ok(r) if r.ok() => {
                let body = r.text();
                // (3.6.10) by character: the notes are Arabic, and a byte cut inside a letter
                // panicked here and took the whole app down before it could open
                nova_core::text::clip_chars(&body, NOTES_CHARS).to_string()
            }
            _ => String::new(),
        };
        nova_core::log::info(&format!("update {} ready ({} bytes of notes)", rel.version, notes.len()));
        {
            let mut st = self.st.lock().unwrap_or_else(|p| p.into_inner());
            st.notes = notes.clone();
            st.ready = Some((rel.version.clone(), file, rel.sha512.clone()));
        }
        self.ctx.send("update", json!({ "version": rel.version, "notes": notes, "url": release_url(&rel.version) }));
    }

    /// Settings' "Check now": a check at once, on its own thread (even with auto-update off),
    /// then "update-check" says how it went: { state: "latest" | "ready" | "failed", version }.
    /// A newer version is downloaded first, as a scheduled check does ("update" follows).
    pub fn check_now(self: &Arc<Self>) {
        let me = self.clone();
        std::thread::spawn(move || {
            me.check_safely();
            let st = me.st.lock().unwrap_or_else(|p| p.into_inner());
            let (state, version) = match (&st.ready, st.check_failed) {
                (Some(r), _) => ("ready", r.0.clone()),
                (None, true) => ("failed", String::new()),
                (None, false) => ("latest", crate::news::VERSION.to_string()),
            };
            let reason = st.check_reason.clone();
            let notes = st.notes.clone();
            drop(st);
            me.ctx.send("update-check", json!({ "state": state, "version": version, "reason": reason, "notes": notes, "url": release_url(&version) }));
        });
    }

    /// The version downloaded and waiting to be installed, if any (Settings' update bar).
    pub fn ready_version(&self) -> Option<String> {
        self.st.lock().unwrap_or_else(|p| p.into_inner()).ready.as_ref().map(|r| r.0.clone())
    }

    /// What the waiting release says about itself (Settings' update bar and its "What's new").
    pub fn ready_notes(&self) -> String {
        self.st.lock().unwrap_or_else(|p| p.into_inner()).notes.clone()
    }

    pub fn set_enabled(&self, on: bool) {
        self.st.lock().unwrap_or_else(|p| p.into_inner()).enabled = on;
        self.wake.wake();
    }

    /// After sleep or a lost connection: a check that failed is tried again a minute later.
    pub fn retry_soon(self: &Arc<Self>) {
        let st = self.st.lock().unwrap_or_else(|p| p.into_inner());
        if st.enabled && st.check_failed {
            drop(st);
            let me = self.clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(60 * 1000));
                me.check();
            });
        }
    }

    /// Runs the downloaded installer: silent, as an update, and (`reopen`) starting the app after.
    /// The caller quits the app. False when there is nothing to install.
    fn run_installer(&self, reopen: bool) -> bool {
        let mut st = self.st.lock().unwrap_or_else(|p| p.into_inner());
        let Some((v, file, sha)) = st.ready.clone() else { return false };
        if st.installing {
            return false;
        }
        st.installing = true;
        drop(st);
        // (1.8.7) the file is checked again just before it runs: it waited in a folder the user
        // can write to since it was downloaded. Gone or changed: downloaded again at the next check.
        if std::fs::read(&file).ok().map(|b| same_hash(&b, &sha)) != Some(true) {
            nova_core::log::error(&format!("update {v}: the downloaded file is gone or changed"));
            let mut st = self.st.lock().unwrap_or_else(|p| p.into_inner());
            st.ready = None;
            st.installing = false;
            drop(st);
            self.ctx.send("update", json!({ "version": null, "failed": true }));
            self.wake.wake();
            return false;
        }
        if reopen {
            nova_core::log::info(&format!("update {v} installing, will reopen"));
        } else {
            nova_core::log::info(&format!("update {v} installing on quit"));
        }
        // (3.3.17) the installer must never be in this process's tree: it closes the app with
        // taskkill, and a tree kill took the installer down with it, so the island closed and
        // nothing was installed. It gets the pid to close, and it runs detached from us.
        let mut args = vec!["--updated".to_string(), "/S".to_string(), format!("--kill-pid={}", std::process::id())];
        if reopen {
            args.push("--force-run".to_string());
        }
        update_log(&format!("installer start: version={v} reopen={reopen} file={}", file.display()));
        // the marker is what tells the next start that this attempt didn't take
        let _ = std::fs::write(&self.marker, json!({ "version": v, "at": now_ms() }).to_string());
        let spawned = spawn_detached(&file, &args).or_else(|e| {
            update_log(&format!("detached start failed ({e}), trying a plain start"));
            std::process::Command::new(&file).args(&args).spawn()
        });
        match spawned {
            Ok(_) => true,
            Err(e) => {
                // (1.8.7) blocked (an antivirus) or gone: "Update now" works again, and the pages
                // stop waiting for a restart that isn't coming
                nova_core::log::error(&format!("update {v} didn't start: {e}"));
                update_log(&format!("installer didn't start: {e}"));
                let _ = std::fs::remove_file(&self.marker);
                self.st.lock().unwrap_or_else(|p| p.into_inner()).installing = false;
                self.ctx.send("update", json!({ "version": v, "failed": true }));
                false
            }
        }
    }

    /// "Restart" on the island.
    pub fn install(&self) -> bool {
        self.run_installer(true)
    }

    /// The app is quitting: a ready update goes in now (autoInstallOnAppQuit), while updates are on.
    pub fn install_on_quit(&self) {
        if self.st.lock().unwrap_or_else(|p| p.into_inner()).enabled {
            self.run_installer(false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stale_marker_does_not_announce_a_failure() {
        // (3.6.51) the marker is written before the installer runs and removed on the next start.
        // He installed 3.6.50 by hand over a marker for 3.6.49 and the app still said the update
        // didn't start; only a version still ahead of this start is worth saying.
        assert!(report_wanted("3.6.50", "3.6.49"));
        assert!(report_wanted("3.7.0", "3.6.51"));
        assert!(!report_wanted("3.6.49", "3.6.50"));
        assert!(!report_wanted("3.6.50", "3.6.50"));
        assert!(!report_wanted("", "3.6.51"));
    }

    #[test]
    fn latest_yml() {
        let y = "version: 1.9.1\nfiles:\n  - url: Nova-Island-Setup-1.9.1.exe\n    sha512: abc==\n    size: 5\npath: Nova-Island-Setup-1.9.1.exe\nsha512: abc==\nreleaseDate: '2026-11-03T00:00:00.000Z'\n";
        assert_eq!(parse_latest(y), Some(Release { version: "1.9.1".into(), path: "Nova-Island-Setup-1.9.1.exe".into(), sha512: "abc==".into(), size: None }));
        assert_eq!(parse_latest("files:\n  - url: x\n"), None);
    }

    #[test]
    fn a_manifest_hash_is_read_the_way_it_was_written() {
        // (3.3.59) electron-builder writes base64, other tools write hex, and a stray newline or
        // quote is not part of the value. All of them are the same file.
        let bytes = b"finish island 3.3.58";
        let b64 = sha512_b64(bytes);
        let hex = sha512_hex(bytes);
        assert!(same_hash(bytes, &b64));
        assert!(same_hash(bytes, &format!("  {b64}\n")));
        assert!(same_hash(bytes, &format!("'{b64}'")));
        assert!(same_hash(bytes, &hex));
        assert!(same_hash(bytes, &hex.to_uppercase()));
        assert!(!same_hash(bytes, &"A".repeat(88)));
        assert!(!same_hash(bytes, ""));
        assert!(!same_hash(b"finish island 3.3.57", &b64));
    }

    #[test]
    fn arabic_notes_are_cut_at_every_byte_without_a_panic() {
        // (3.6.10) the release notes are Arabic first: 21,931 bytes of it killed the app on start
        // when they were cut at byte 20,000. Cut at every byte index there is, and check the result
        // is still whole text.
        let notes = "تحديث فينش آيلاند 3.6.10\n\nالإذاعة بقت بتشتغل: التطبيق بيحل تحويل المحطة لاتصال آمن قبل ما يشغلها.\n\nFinish Island 3.6.10\n\nThe radio plays again.";
        for max in 0..=notes.len() + 4 {
            let cut = nova_core::text::clip_chars(&notes, max);
            assert!(cut.is_char_boundary(0) && cut.is_char_boundary(cut.len()));
            assert!(notes.starts_with(cut));
            assert_eq!(cut.chars().count(), max.min(notes.chars().count()));
        }
        // and the cap the updater actually uses, over a body longer than it
        let long = format!("{notes}{}", "حي على الفلاح ".repeat(2000));
        assert!(long.len() > 20000);
        let kept = nova_core::text::clip_chars(&long, NOTES_CHARS);
        assert_eq!(kept.chars().count(), NOTES_CHARS);
        assert!(long.starts_with(kept));
    }

    #[test]
    fn versions() {
        assert!(newer("1.9.1", "1.9.0") && newer("2.1.0", "1.9.9") && newer("10.0.0", "9.9.9"));
        assert!(!newer("1.9.0", "1.9.0") && !newer("1.7.0", "1.9.0"));
        assert!(newer("1.9.0", "1.9.0-beta.1") && !newer("1.9.0-beta.1", "1.9.0"));
        // (1.8.7) numbers in a pre-release compare as numbers; build metadata is left out
        assert!(newer("1.9.0-beta.10", "1.9.0-beta.2") && !newer("1.9.0-beta.2", "1.9.0-beta.10"));
        assert!(newer("1.9.0-rc.1", "1.9.0-beta.9") && newer("1.9.0-beta.1.1", "1.9.0-beta.1") && newer("1.9.0-beta", "1.9.0-1"));
        assert!(!newer("1.9.0+build.5", "1.9.0+build.4") && !newer("1.9.0-beta.1", "1.9.0-beta.1"));
        assert_eq!(safe_name("Nova-Island-Setup-1.9.1.exe").as_deref(), Some("Nova-Island-Setup-1.9.1.exe"));
        assert_eq!(safe_name("x/../evil.bat"), None);
    }
}
