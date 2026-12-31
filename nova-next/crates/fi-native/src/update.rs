//! Finish Island's updates (3.6.52): the same updater the WebView2 build used
//! (nova_services::updater) — latest.yml from this fork's GitHub releases, the installer
//! downloaded in the background and checked against its SHA-512, notes.md beside it, and the
//! installer run only when the user says so. Notchy's signed-exe updater is gone: no ed25519,
//! no other project's feed, and nothing here replaces the running exe itself.
//!
//! One service per process. The island starts it (its scheduled checks, its failed-update
//! report); Settings only asks it (check now / what is ready), so opening Settings never
//! consumes the marker a failed update left for the island to announce.
use std::{
    path::PathBuf,
    sync::{Arc, Mutex, OnceLock},
};

use nova_services::{ctx::Ctx, updater::Updater};
use serde_json::Value;

pub const FEED: &str = nova_services::updater::FEED;
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// A downloaded, verified update waiting to be installed.
#[derive(Clone)]
pub struct Release {
    pub version: String,
    /// notes.md as the release wrote it ("" when the release has none)
    pub notes: String,
}

static SERVICE: OnceLock<Arc<Updater>> = OnceLock::new();
/// What the service said ("update" / "update-check"), for a caller that polls instead of
/// being called back: the island, once a second from its own loop.
static EVENTS: Mutex<Vec<(String, Value)>> = Mutex::new(Vec::new());

/// The island's ear: queue it, the island drains it on its loop.
pub fn queue_event(channel: &str, data: Value) {
    if let Ok(mut q) = EVENTS.lock() {
        q.push((channel.to_string(), data));
    }
}

pub fn drain_events() -> Vec<(String, Value)> {
    EVENTS.lock().map(|mut q| std::mem::take(&mut *q)).unwrap_or_default()
}

/// Start (once) this process's updater. `feed` overrides the release feed for a test run;
/// `emit` hears "update" and "update-check" exactly as nova_services::updater sends them;
/// `start` runs its scheduled checks and its failed-update report (the island only).
pub fn init(dir: PathBuf, features: Value, feed: Option<String>, emit: Arc<dyn Fn(&str, Value) + Send + Sync>, start: bool) -> Arc<Updater> {
    SERVICE
        .get_or_init(|| {
            // the same pending folder the WebView2 build used, so an installer one process
            // downloaded is the one the other finds ready (and verifies again before running)
            let pending = match &feed {
                Some(_) => dir.join("updater-pending"),
                None => PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join("nova-island-updater").join("pending"),
            };
            let ctx = Ctx { emit, dir, features: Arc::new(Mutex::new(features)) };
            let first_ms = feed.as_ref().map(|_| 3000);
            let updater = Updater::new(ctx, feed.as_deref().unwrap_or(FEED), pending, first_ms);
            if start {
                updater.start();
            }
            updater
        })
        .clone()
}

fn service() -> Option<Arc<Updater>> {
    SERVICE.get().cloned()
}

/// Auto-update switched in Settings: the island follows it without a restart.
pub fn set_enabled(on: bool) {
    if let Some(u) = service() {
        u.set_enabled(on);
    }
}

/// A check at once (Settings' "Check now", the island's daily look, "Update now" with nothing
/// downloaded yet). A newer version is downloaded and SHA-512-checked first; the answer comes
/// back through `emit` as "update-check" {state: ready|latest|failed, version, reason, notes,
/// url}, and a ready one also as "update" {version, notes, url}.
pub fn check_now() {
    if let Some(u) = service() {
        u.check_now();
    }
}

/// What is downloaded, verified and waiting, if anything.
pub fn ready() -> Option<Release> {
    let u = service()?;
    u.ready_version().map(|version| Release { version, notes: u.ready_notes() })
}

/// Run the waiting installer (silent, --force-run reopens the app, the file re-verified just
/// before it runs — all inside nova_services::updater). The caller then quits the island.
/// False when nothing is waiting or the installer would not start.
pub fn install() -> bool {
    service().is_some_and(|u| u.install())
}

/// The app is quitting: a ready update goes in now, while auto-update is on.
#[allow(dead_code)]
pub fn install_on_quit() {
    if let Some(u) = service() {
        u.install_on_quit();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn this_forks_feed_only() {
        assert_eq!(FEED, "https://github.com/ahmedgared/finish-island/releases/latest/download/");
        assert!(!VERSION.is_empty());
    }

    #[test]
    fn events_queue_in_order() {
        let _ = drain_events();
        queue_event("update", json!({ "version": "9.9.9" }));
        queue_event("update-check", json!({ "state": "ready" }));
        let got = drain_events();
        assert_eq!(got.len(), 2);
        assert_eq!(got[0].0, "update");
        assert_eq!(got[1].1["state"], json!("ready"));
        assert!(drain_events().is_empty());
    }
}
