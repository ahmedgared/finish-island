//! (3.6.52) The Qur'an radio as a native tab of the island: Finish Island's own 59 Islamic
//! stations (nova-services plugins.rs offers them: the 12 checked live ones first, then the
//! bundle's 47), played by the app itself through rodio, exactly as nova-app's sound.rs played
//! them for the page. Both decoders are a standing invariant (Cargo.toml): without AAC the
//! Sharjah and Kuwait stations never play. The volume is the volume only: set_volume touches
//! the sink and nothing else, never the station and never the stream (3.6.38).
use std::{
    io::{Read, Seek, SeekFrom},
    sync::{
        atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering},
        mpsc::{channel, Receiver, RecvTimeoutError, Sender},
        Arc, Mutex, OnceLock,
    },
    time::Duration,
};

use nova_services::plugins::Plugins;
use serde_json::Value;

/// One station as the tab shows it.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Station {
    pub id: String,
    pub name: String,
    pub url: String,
    pub group: String,
}

/// A line of the list: a section's name, or a station (its place in `stations`).
#[derive(Clone, PartialEq, Debug)]
pub enum Row {
    Head(String),
    Station(usize),
}

/// What the Radio tab shows.
#[derive(Clone, PartialEq, Debug)]
pub struct View {
    pub stations: Vec<Station>,
    pub rows: Vec<Row>,
    /// the first row in sight
    pub at: usize,
    /// the chosen station: the saved one, else the playing one, else the first
    pub picked: usize,
    /// the station the player was asked for, until it is stopped
    pub playing: Option<usize>,
    pub connecting: bool,
    pub error: Option<String>,
    /// 0..1, the plugin's own volume setting
    pub volume: f32,
    /// the radio plugin is installed and switched on
    pub enabled: bool,
    /// the plugin's setting: stop when a prayer's time comes
    pub pause_at_prayer: bool,
    /// station ids he marked with the heart in the picker (radio-favourites.json)
    pub favourites: Vec<String>,
}

/// A line of the station picker beside the island (3.6.57): a section's pill (its place
/// in `sections()`), or a station (its place in `stations`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PickRow {
    Head(usize),
    Station(usize),
}
impl Default for View {
    fn default() -> View {
        View { stations: vec![], rows: vec![], at: 0, picked: 0, playing: None, connecting: false, error: None, volume: 0.8, enabled: false, pause_at_prayer: false, favourites: vec![] }
    }
}
impl View {
    /// It is playing (or on its way): the closed notch says so.
    pub fn on(&self) -> bool {
        self.playing.is_some() && self.error.is_none()
    }
    /// The station the top of the tab names: the playing one, else the chosen one.
    pub fn station(&self) -> Option<&Station> {
        self.stations.get(self.playing.unwrap_or(self.picked))
    }
    /// How far the list can scroll: its last first row.
    pub fn last(&self) -> usize {
        self.rows.len().saturating_sub(crate::scene::RADIO_ROWS)
    }
    /// The chosen station in sight, a couple of rows down from the top.
    pub fn show_picked(&mut self) {
        if let Some(i) = self.rows.iter().position(|r| *r == Row::Station(self.picked)) {
            self.at = i.saturating_sub(2).min(self.last());
        }
    }
    /// The sections in the order the stations bring them, each with its stations.
    pub fn sections(&self) -> Vec<(String, Vec<usize>)> {
        let mut out: Vec<(String, Vec<usize>)> = Vec::new();
        for (i, st) in self.stations.iter().enumerate() {
            match out.iter_mut().find(|(g, _)| *g == st.group) {
                Some((_, list)) => list.push(i),
                None => out.push((st.group.clone(), vec![i])),
            }
        }
        out
    }
    pub fn is_favourite(&self, n: usize) -> bool {
        self.stations.get(n).is_some_and(|st| self.favourites.iter().any(|id| id == &st.id))
    }
    /// The heart on a station: on becomes off and the other way. True when it is on now.
    pub fn toggle_favourite(&mut self, n: usize) -> bool {
        let Some(id) = self.stations.get(n).map(|st| st.id.clone()) else { return false };
        if let Some(at) = self.favourites.iter().position(|f| f == &id) {
            self.favourites.remove(at);
            false
        } else {
            self.favourites.push(id);
            true
        }
    }
    /// The picker's lines: every section's pill, and under an open one its stations.
    /// With the heart filter on, only favourite stations show and a section with none
    /// of them goes away altogether.
    pub fn pick_rows(&self, open: &[bool], favourites_only: bool) -> Vec<PickRow> {
        let mut out = Vec::new();
        for (si, (_, list)) in self.sections().iter().enumerate() {
            let shown: Vec<usize> = list.iter().copied().filter(|n| !favourites_only || self.is_favourite(*n)).collect();
            if favourites_only && shown.is_empty() {
                continue;
            }
            out.push(PickRow::Head(si));
            if open.get(si).copied().unwrap_or(false) {
                out.extend(shown.into_iter().map(PickRow::Station));
            }
        }
        out
    }
    /// Which sections stand open when the picker opens: the chosen station's own.
    pub fn pick_open(&self) -> Vec<bool> {
        let group = self.stations.get(self.picked).map(|st| st.group.clone()).unwrap_or_default();
        self.sections().iter().map(|(g, _)| *g == group).collect()
    }
}

/// The stations and the saved choice, from the plugin as the app offers it. The choice is the
/// saved station first, then the one playing, then the first (views/radio.js apply()): a plugin
/// update must never put him back on the first station while he listens.
pub fn load(plugins: &Plugins, playing_id: Option<&str>, favourites: Vec<String>) -> View {
    let active = plugins.active();
    let Some(p) = active.as_array().and_then(|l| l.iter().find(|p| p["kind"] == "radio")) else { return View::default() };
    let stations: Vec<Station> = p["stations"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter(|s| !s["url"].as_str().unwrap_or("").is_empty())
                .map(|s| Station {
                    id: s["id"].as_str().unwrap_or("").into(),
                    name: s["name"].as_str().unwrap_or("").into(),
                    url: s["url"].as_str().unwrap_or("").into(),
                    group: s["group"].as_str().unwrap_or("").into(),
                })
                .collect()
        })
        .unwrap_or_default();
    // the sections in the order the stations bring them, each named once over its own
    let mut rows = Vec::new();
    let mut group = "";
    for (i, s) in stations.iter().enumerate() {
        if s.group != group {
            group = &s.group;
            if !group.is_empty() {
                rows.push(Row::Head(group.into()));
            }
        }
        rows.push(Row::Station(i));
    }
    let saved = p["values"]["station"].as_str();
    let picked = saved
        .and_then(|id| stations.iter().position(|s| s.id == id))
        .or_else(|| playing_id.and_then(|id| stations.iter().position(|s| s.id == id)))
        .unwrap_or(0);
    let playing = playing_id.and_then(|id| stations.iter().position(|s| s.id == id));
    let mut v = View {
        stations,
        rows,
        at: 0,
        picked,
        playing,
        connecting: false,
        error: None,
        volume: (p["values"]["volume"].as_f64().unwrap_or(80.0) as f32 / 100.0).clamp(0.0, 1.0),
        enabled: true,
        pause_at_prayer: p["values"]["pauseAtPrayer"] == Value::Bool(true),
        favourites,
    };
    v.show_picked();
    v
}

// ---- the player (nova-app sound.rs, 3.6.21-3.6.38) ----

/// How many readers one silence may cost before the station is called ended.
const REBUILD_MAX: u32 = 12;

enum Cmd {
    Stop,
    Volume(f32),
}

#[derive(Clone)]
struct Phase {
    connecting: bool,
    playing: bool,
    error: Option<String>,
}

struct Playing {
    tx: Sender<Cmd>,
    stop: Arc<AtomicBool>,
    phase: Arc<Mutex<Phase>>,
    url: String,
}

static CURRENT: OnceLock<Mutex<Option<Playing>>> = OnceLock::new();
/// The last volume that reached the log, in whole percent (one line per 5% while dragged).
static LOGGED_VOLUME: AtomicU32 = AtomicU32::new(u32::MAX);

fn current() -> &'static Mutex<Option<Playing>> {
    CURRENT.get_or_init(|| Mutex::new(None))
}

/// A live HTTP stream as something a decoder can read: it blocks until bytes arrive, and when the
/// station closes it opens it again rather than ending, so the decoder never sees the end of the
/// stream. A seek cannot go anywhere on a live stream, so it reports where it already is.
struct Live {
    rx: Arc<Mutex<Receiver<Vec<u8>>>>,
    buf: Vec<u8>,
    at: usize,
    pos: u64,
    stop: Arc<AtomicBool>,
}

impl Read for Live {
    fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
        loop {
            if self.at < self.buf.len() {
                let n = (self.buf.len() - self.at).min(out.len());
                out[..n].copy_from_slice(&self.buf[self.at..self.at + n]);
                self.at += n;
                self.pos += n as u64;
                return Ok(n);
            }
            if self.stop.load(Ordering::Relaxed) {
                return Ok(0);
            }
            let next = self.rx.lock().map(|rx| rx.recv_timeout(Duration::from_millis(250)));
            match next.unwrap_or(Err(RecvTimeoutError::Disconnected)) {
                Ok(chunk) => {
                    self.buf = chunk;
                    self.at = 0;
                }
                Err(RecvTimeoutError::Timeout) => continue,
                Err(RecvTimeoutError::Disconnected) => return Ok(0),
            }
        }
    }
}

impl Seek for Live {
    fn seek(&mut self, _from: SeekFrom) -> std::io::Result<u64> {
        Ok(self.pos)
    }
}

/// Fetch the station in the app and hand its bytes to the decoder. A closed station is opened
/// again after 300 ms; the thread ends only when the player stops or the decoder goes away.
fn feed(url: String, tx: Sender<Vec<u8>>, stop: Arc<AtomicBool>, bytes: Arc<AtomicU64>, phase: Arc<Mutex<Phase>>) {
    let mut empty_runs = 0u32;
    while !stop.load(Ordering::Relaxed) {
        nova_core::log::info(&format!("[radio] native: fetching the station: {url}"));
        let before = bytes.load(Ordering::Relaxed);
        let r = nova_core::http::stream(
            &url,
            &mut |status, content_type| {
                nova_core::log::info(&format!("[radio] native: the station answered {status} {content_type}: {url}"));
                (200..300).contains(&status)
            },
            &mut |chunk| {
                bytes.fetch_add(chunk.len() as u64, Ordering::Relaxed);
                tx.send(chunk.to_vec()).is_ok() && !stop.load(Ordering::Relaxed)
            },
        );
        if stop.load(Ordering::Relaxed) {
            break;
        }
        match r {
            Ok(_) => nova_core::log::info(&format!("[radio] native: the station closed after {} bytes; opening it again", bytes.load(Ordering::Relaxed))),
            Err(e) => {
                nova_core::log::warn(&format!("[radio] native: the stream failed ({e}); opening it again"));
                if bytes.load(Ordering::Relaxed) == 0 {
                    if let Ok(mut p) = phase.lock() {
                        if p.error.is_none() {
                            p.error = Some(format!("مش قادر أوصل للمحطة: {e}"));
                            p.connecting = false;
                        }
                    }
                }
            }
        }
        if bytes.load(Ordering::Relaxed) == before {
            empty_runs += 1;
            if empty_runs >= 8 {
                nova_core::log::error("[radio] native: the station keeps closing without audio");
                if let Ok(mut p) = phase.lock() {
                    if p.error.is_none() {
                        p.error = Some("المحطة مش بتبعت صوت".to_string());
                        p.connecting = false;
                    }
                    p.playing = false;
                }
                break;
            }
        } else {
            empty_runs = 0;
        }
        std::thread::sleep(Duration::from_millis(300));
    }
    nova_core::log::info("[radio] native: the fetcher has stopped");
}

/// Play `url` at `volume` (0.0 - 1.0). Returns at once: the fetching, the sound card and the
/// decoder all open on background threads, each step logged before it runs, and the tab reads
/// the outcome from state() - connecting, playing, or the Arabic reason it failed.
pub fn play(url: &str, volume: f32) {
    nova_core::log::info(&format!("[radio] native: play asked for {url} at volume {volume:.2}"));
    stop();
    let stop_flag = Arc::new(AtomicBool::new(false));
    let bytes = Arc::new(AtomicU64::new(0));
    let phase = Arc::new(Mutex::new(Phase { connecting: true, playing: false, error: None }));
    let (tx_audio, rx_audio) = channel::<Cmd>();
    let (tx_bytes, rx_bytes) = channel::<Vec<u8>>();

    let (url_f, stop_f, bytes_f, phase_f) = (url.to_string(), stop_flag.clone(), bytes.clone(), phase.clone());
    std::thread::spawn(move || feed(url_f, tx_bytes, stop_f, bytes_f, phase_f));

    // the player: sound card, sink and decoder, on their own thread (a cpal stream is not Send).
    // The byte stream is one receiver shared with the fetcher, so a new reader can be built on
    // the same bytes when the decoder ends (3.6.37): a fresh ADTS/MP3 reader resyncs on the next
    // header, so a reconnect or a bad stretch heals instead of ending the station.
    let rx_live = Arc::new(Mutex::new(rx_bytes));
    let volume = volume.clamp(0.0, 1.0);
    let (phase_a, stop_a, url_a, bytes_a) = (phase.clone(), stop_flag.clone(), url.to_string(), bytes.clone());
    let rx_live_a = rx_live.clone();
    std::thread::spawn(move || {
        let fail = |phase: &Arc<Mutex<Phase>>, msg: String| {
            if let Ok(mut p) = phase.lock() {
                if p.error.is_none() {
                    p.error = Some(msg);
                }
                p.connecting = false;
                p.playing = false;
            }
        };
        nova_core::log::info("[radio] native: opening the sound device");
        let (stream, handle) = match rodio::OutputStream::try_default() {
            Ok(v) => v,
            Err(e) => {
                nova_core::log::error(&format!("[radio] native: no audio device: {e}"));
                fail(&phase_a, format!("مفيش جهاز صوت: {e}"));
                return;
            }
        };
        nova_core::log::info("[radio] native: opening the sink");
        let sink = match rodio::Sink::try_new(&handle) {
            Ok(s) => s,
            Err(e) => {
                nova_core::log::error(&format!("[radio] native: the sink would not open: {e}"));
                fail(&phase_a, format!("مش قادر أفتح الصوت: {e}"));
                return;
            }
        };
        sink.set_volume(volume);
        let open = |rx: &Arc<Mutex<Receiver<Vec<u8>>>>, stop: &Arc<AtomicBool>| rodio::Decoder::new(Live { rx: rx.clone(), buf: Vec::new(), at: 0, pos: 0, stop: stop.clone() });
        nova_core::log::info(&format!("[radio] native: opening the decoder on the stream: {url_a}"));
        match open(&rx_live_a, &stop_a) {
            Ok(dec) => {
                nova_core::log::info(&format!("[radio] native: the decoder is open, playing: {url_a}"));
                sink.append(dec);
                if let Ok(mut p) = phase_a.lock() {
                    p.connecting = false;
                    p.playing = true;
                }
            }
            Err(e) => {
                nova_core::log::error(&format!("[radio] native: the decoder would not open: {e}: {url_a}"));
                fail(&phase_a, format!("مش قادر أفك ترميز الصوت: {e}"));
                stop_a.store(true, Ordering::Relaxed);
                return;
            }
        }
        // recv_timeout, not recv: while no command comes, the player also watches the sink.
        // rodio ends a decoder at the first packet error, so a quiet sink with playback still
        // wanted means the reader has ended. Build a reader again on the same bytes.
        let mut quiet = 0u32;
        let mut sound = 0u32;
        let mut rebuilds = 0u32;
        let mut dead = 0u32;
        loop {
            match rx_audio.recv_timeout(Duration::from_millis(400)) {
                Ok(Cmd::Stop) => {
                    sink.stop();
                    break;
                }
                Ok(Cmd::Volume(v)) => sink.set_volume(v.clamp(0.0, 1.0)),
                Err(RecvTimeoutError::Disconnected) => break,
                Err(RecvTimeoutError::Timeout) => {
                    if stop_a.load(Ordering::Relaxed) {
                        break;
                    }
                    if !sink.empty() {
                        quiet = 0;
                        sound += 1;
                        if sound >= 5 {
                            rebuilds = 0;
                            dead = 0;
                        }
                        continue;
                    }
                    quiet += 1;
                    if quiet < 2 {
                        continue;
                    }
                    if rebuilds >= REBUILD_MAX {
                        nova_core::log::error(&format!("[radio] native: {rebuilds} readers later the sink is still empty; the station has ended: {url_a}"));
                        fail(&phase_a, "انتهى البث: المحطة مبقتش بتبعت صوت".to_string());
                        stop_a.store(true, Ordering::Relaxed);
                        break;
                    }
                    rebuilds += 1;
                    // bytes that piled up while nothing read them are stale: drop them
                    let mut stale = 0usize;
                    if let Ok(rx) = rx_live_a.lock() {
                        while let Ok(chunk) = rx.try_recv() {
                            stale += chunk.len();
                        }
                    }
                    nova_core::log::warn(&format!(
                        "[radio] native: the sink went quiet after {} bytes; building the decoder again ({rebuilds}), {stale} stale bytes dropped",
                        bytes_a.load(Ordering::Relaxed)
                    ));
                    match open(&rx_live_a, &stop_a) {
                        Ok(dec) => {
                            sink.append(dec);
                            quiet = 0;
                            sound = 0;
                            dead = 0;
                            if let Ok(mut p) = phase_a.lock() {
                                p.connecting = false;
                                p.playing = true;
                            }
                        }
                        Err(e) => {
                            dead += 1;
                            nova_core::log::warn(&format!("[radio] native: the next header has not arrived, the decoder would not open again ({e})"));
                            if dead >= REBUILD_MAX {
                                nova_core::log::error(&format!("[radio] native: no header in {dead} tries; the station has ended: {url_a}"));
                                fail(&phase_a, "انتهى البث: المحطة مبقتش بتبعت صوت".to_string());
                                stop_a.store(true, Ordering::Relaxed);
                                break;
                            }
                        }
                    }
                }
            }
        }
        stop_a.store(true, Ordering::Relaxed);
        drop(stream);
        nova_core::log::info("[radio] native: the player has stopped");
    });

    // the watchdog: a station that never sends, or a decoder that never opens, becomes a
    // visible error instead of an endless "connecting"
    let (phase_w, stop_w, bytes_w, url_w) = (phase.clone(), stop_flag.clone(), bytes.clone(), url.to_string());
    std::thread::spawn(move || {
        for waited in 0..20 {
            std::thread::sleep(Duration::from_secs(1));
            if stop_w.load(Ordering::Relaxed) {
                return;
            }
            let done = phase_w.lock().map(|p| p.playing || p.error.is_some()).unwrap_or(true);
            if done {
                return;
            }
            if waited == 14 && bytes_w.load(Ordering::Relaxed) == 0 {
                nova_core::log::error(&format!("[radio] native: no bytes from the station in 15 s: {url_w}"));
                if let Ok(mut p) = phase_w.lock() {
                    if p.error.is_none() {
                        p.error = Some("المحطة مش بترد".to_string());
                        p.connecting = false;
                    }
                }
                stop_w.store(true, Ordering::Relaxed);
                return;
            }
        }
        nova_core::log::error(&format!("[radio] native: the decoder did not open in 20 s: {url_w}"));
        if let Ok(mut p) = phase_w.lock() {
            if p.error.is_none() && !p.playing {
                p.error = Some("الصوت ما بدأش".to_string());
                p.connecting = false;
            }
        }
        stop_w.store(true, Ordering::Relaxed);
    });

    *current().lock().unwrap() = Some(Playing { tx: tx_audio, stop: stop_flag, phase, url: url.to_string() });
    nova_core::log::info(&format!("[radio] native: connecting to {url} in the background"));
}

pub fn stop() {
    let old = current().lock().unwrap().take();
    if let Some(p) = old {
        nova_core::log::info(&format!("[radio] native: stopping {}", p.url));
        let _ = p.tx.send(Cmd::Stop);
        p.stop.store(true, Ordering::Relaxed);
    }
}

/// The volume is the volume: no station, no reader, no stream is touched here (3.6.38), and
/// the log line says so.
pub fn set_volume(v: f32) {
    let v = v.clamp(0.0, 1.0);
    let pct = (v * 100.0).round() as u32;
    let last = LOGGED_VOLUME.load(Ordering::Relaxed);
    if last == u32::MAX || last.abs_diff(pct) >= 5 {
        LOGGED_VOLUME.store(pct, Ordering::Relaxed);
        nova_core::log::info(&format!("[radio] native: volume {pct}%, the station is not touched and the stream is not restarted"));
    }
    if let Some(p) = current().lock().unwrap().as_ref() {
        let _ = p.tx.send(Cmd::Volume(v));
    }
}

/// Where playback stands: connecting, playing, or the Arabic reason it failed.
pub fn state() -> (bool, bool, Option<String>) {
    let guard = current().lock().unwrap();
    match guard.as_ref() {
        None => (false, false, None),
        Some(p) => {
            let phase = p.phase.lock().map(|p| p.clone()).unwrap_or(Phase { connecting: false, playing: false, error: None });
            (phase.connecting && phase.error.is_none(), phase.playing && phase.error.is_none(), phase.error)
        }
    }
}

#[cfg(test)]
mod pick_tests {
    use super::*;

    fn view() -> View {
        let stations = [("a", "إذاعة القرآن الكريم من القاهرة", "إذاعات القرآن الكريم"), ("b", "إذاعة القرآن الكريم من مكة", "إذاعات القرآن الكريم"), ("c", "أذكار الصباح", "الأذكار والدعاء"), ("d", "أذكار المساء", "الأذكار والدعاء"), ("e", "مشاري راشد العفاسي", "القرّاء والشيوخ")]
            .iter()
            .map(|(id, name, group)| Station { id: id.to_string(), name: name.to_string(), url: String::new(), group: group.to_string() })
            .collect();
        View { stations, picked: 2, enabled: true, ..Default::default() }
    }

    #[test]
    fn sections_keep_their_order() {
        let v = view();
        let sections = v.sections();
        let names: Vec<&str> = sections.iter().map(|(g, _)| g.as_str()).collect();
        assert_eq!(names, ["إذاعات القرآن الكريم", "الأذكار والدعاء", "القرّاء والشيوخ"]);
        assert_eq!(v.sections()[0].1, [0, 1]);
    }

    #[test]
    fn the_chosen_stations_section_opens() {
        let v = view();
        assert_eq!(v.pick_open(), [false, true, false]);
        assert_eq!(v.pick_rows(&v.pick_open(), false), [PickRow::Head(0), PickRow::Head(1), PickRow::Station(2), PickRow::Station(3), PickRow::Head(2)]);
    }

    #[test]
    fn collapsing_hides_only_that_section() {
        let v = view();
        assert_eq!(v.pick_rows(&[true, false, true], false), [PickRow::Head(0), PickRow::Station(0), PickRow::Station(1), PickRow::Head(1), PickRow::Head(2), PickRow::Station(4)]);
        assert_eq!(v.pick_rows(&[false, false, false], false).len(), 3);
    }

    #[test]
    fn favourites_filter_and_toggle() {
        let mut v = view();
        assert!(!v.is_favourite(0));
        assert!(v.toggle_favourite(0));
        assert!(v.toggle_favourite(3));
        assert_eq!(v.pick_rows(&[true, true, true], true), [PickRow::Head(0), PickRow::Station(0), PickRow::Head(1), PickRow::Station(3)]);
        assert!(!v.toggle_favourite(0));
        assert_eq!(v.favourites, ["d"]);
        assert!(!v.toggle_favourite(99));
    }
}
