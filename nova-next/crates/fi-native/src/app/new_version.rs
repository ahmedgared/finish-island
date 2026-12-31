//! A new version (3.6.52): Finish Island's own updater (crate::update over
//! nova_services::updater — latest.yml, the installer downloaded in the background and
//! SHA-512-checked, notes.md), asked about on the notch, and installed only on "Update".
//! The service also checks on its own schedule (a minute after start, then every 6 hours,
//! while auto-update is on); what it finds is queued and read here once a second.
use super::*;
use crate::update;

const DAY: Duration = Duration::from_secs(24 * 3600);
const HOUR: Duration = Duration::from_secs(3600);

pub enum News {
    /// Downloaded, verified and waiting: offer it (or install it, if that was asked for).
    Found(Release),
    /// A check that couldn't be made, or found nothing newer after "Update now".
    Unreached,
    /// The installer didn't start, or an earlier update didn't finish.
    Failed(String),
}
pub use update::Release;

impl App {
    /// A hidden trial asks only a server of its own; the real app asks this fork's releases.
    fn feed(&self) -> Option<String> {
        if self.trial.hidden { std::env::var("FINISH_ISLAND_UPDATE_FEED").ok() } else { Some(update::FEED.into()) }
    }

    /// The updater, started once. False when there is nowhere to ask (a hidden trial with no
    /// feed of its own) or the Store updates this copy itself.
    fn updater(&mut self) -> bool {
        if startup::store() {
            return false;
        }
        let Some(feed) = self.feed() else { return false };
        let test_feed = self.trial.hidden.then_some(feed);
        update::init(self.dir.clone(), self.features.get(), test_feed, std::sync::Arc::new(update::queue_event), true);
        update::set_enabled(self.features.bool("autoUpdate"));
        true
    }

    /// Each second: what the updater said, a check when it is time, and the user once the
    /// notch is free.
    pub(super) fn look_for_update(&mut self, now: Instant) {
        if !self.updater() {
            return;
        }
        for (channel, v) in update::drain_events() {
            self.update_event(now, &channel, &v);
        }
        // switched off, unless the user asked just now
        if !self.features.bool("autoUpdate") && !self.updating && !self.install_now {
            self.update = None;
            return;
        }
        if now >= self.update_at && !self.full && !self.updating {
            self.update_at = now + DAY;
            update::check_now();
        }
        let free = self.shown && !self.full && (self.mode < Mode::Toast || (self.kept_open() && !self.active && !self.facts.lists.typing)) && self.toast_until.is_none() && self.card.is_none() && !self.quiet() && !self.busy();
        let Some(r) = self.update.as_ref().filter(|_| free && !self.updating && now >= self.ask_at) else { return };
        let label = format!("تحديث Finish Island {} جاهز", r.version);
        // no answer is "Later"
        self.ask_at = now + DAY;
        self.toast(now, Toast { note: Note::Update, stays: true, label, value: format!("عندك {}", update::VERSION), ..Default::default() }, 30_000);
    }

    /// What nova_services::updater sends: "update" {version, notes, url} when one is ready,
    /// {version: null, failed, wanted, reason} when an earlier update didn't finish,
    /// {version, failed} when the installer wouldn't start; "update-check" {state, version,
    /// reason, notes} after a check that was asked for.
    fn update_event(&mut self, now: Instant, channel: &str, v: &Value) {
        let version = v["version"].as_str().unwrap_or_default().to_string();
        let notes = v["notes"].as_str().unwrap_or_default().to_string();
        match channel {
            "update" if v["failed"] == true && version.is_empty() => {
                let wanted = v["wanted"].as_str().unwrap_or_default();
                let reason = v["reason"].as_str().unwrap_or_default();
                let text = if reason.is_empty() { format!("التحديث لـ {wanted} ما كملش") } else { format!("التحديث لـ {wanted} ما كملش: {reason}") };
                self.update_news(now, News::Failed(text));
            }
            "update" if v["failed"] == true => self.update_news(now, News::Failed(format!("Finish Island {version} ما بدأش التثبيت"))),
            "update" if !version.is_empty() => self.update_news(now, News::Found(Release { version, notes })),
            "update-check" => match v["state"].as_str() {
                Some("ready") if !version.is_empty() => self.update_news(now, News::Found(Release { version, notes })),
                Some("latest") => {
                    if std::mem::take(&mut self.install_now) {
                        self.toast(now, Toast { note: Note::Words, label: format!("عندك أحدث نسخة ({})", update::VERSION), ..Default::default() }, 4000);
                    }
                }
                _ => self.update_news(now, News::Unreached),
            },
            _ => {}
        }
    }

    /// A restart would end a recording, a timer or what the phone is sending.
    fn busy(&self) -> bool {
        self.take.is_some() || self.phone.is_some() || self.timer.active() || self.alarm.is_some()
    }

    /// "Update now" in Settings (its process tells the island: the island is the one replaced).
    pub(super) fn update_now(&mut self) {
        if self.updating || !self.updater() {
            return;
        }
        self.install_now = true;
        // already downloaded (by either process): straight to installing, once nothing a
        // restart would end is running
        if let Some(r) = update::ready() {
            self.update_news(Instant::now(), News::Found(r));
        } else {
            update::check_now();
        }
    }

    /// The waiting installer, run detached by the service; this island then makes way for it.
    fn install(&mut self, now: Instant) {
        let Some(r) = self.update.clone() else { return };
        self.updating = true;
        self.toast(now, Toast { note: Note::Words, label: format!("بينزل تحديث Finish Island {}", r.version), ..Default::default() }, 300_000);
        if update::install() {
            let _ = unsafe { DestroyWindow(self.hwnd) };
        } else {
            self.updating = false;
            self.toast(now, Toast { note: Note::Words, label: "مش قادر أحدّث. هيسألك تاني".into(), ..Default::default() }, 4000);
        }
    }

    /// A press on the question: its Update button, and anywhere else is "Later".
    pub(super) fn press_update(&mut self, now: Instant, (x, y): (f32, f32)) {
        (self.down, self.hover) = (None, false);
        let yes = came_buttons(&self.kit, self.island(now), &self.facts.toast).iter().any(|(b, r)| *b == "حدّث" && r.has(x, y));
        self.toast_until = None;
        self.ask_at = now + DAY;
        if yes {
            self.install(now);
        }
    }

    pub(super) fn update_news(&mut self, now: Instant, n: News) {
        match n {
            News::Found(r) => {
                self.update = Some(r);
                if std::mem::take(&mut self.install_now) {
                    // with something running that a restart would end, it asks when that is over
                    if self.busy() {
                        self.ask_at = now;
                    } else {
                        self.install(now);
                    }
                }
            }
            // no internet just then: again in an hour, not tomorrow
            News::Unreached => {
                self.update_at = now + HOUR;
                if std::mem::take(&mut self.install_now) {
                    self.toast(now, Toast { note: Note::Words, label: "مش قادر أتحقق من التحديثات".into(), ..Default::default() }, 4000);
                }
            }
            News::Failed(text) => {
                self.updating = false;
                self.install_now = false;
                self.toast(now, Toast { note: Note::Words, label: text, ..Default::default() }, 8000);
            }
        }
    }
}
