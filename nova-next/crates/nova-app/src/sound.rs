//! (3.6.21) The radio's sound, played by the app itself.
//! (3.6.22) play() never blocks its caller: in 3.6.21 it waited up to 12 s for the decoder on
//! the thread that serves the page, so the whole app hung on "connecting" and wrote nothing to
//! the log. Now every step logs before it runs, the opening happens on background threads with a
//! watchdog, and the page reads the phase (connecting / playing / error) from shared state.
//!
//! WebView2's media stack never started a live stream on the owner's machine - not through the
//! page's own network, not through the loopback proxy - while the app's own WinHTTP path works
//! (updates, weather, the stream fetch itself). So the stream is decoded and played here, on
//! cpal/WASAPI through rodio, and the page only sends commands and reads the state back. Nothing
//! in the page owns audio any more.
use std::{
    io::{Read, Seek, SeekFrom},
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc::{channel, Receiver, RecvTimeoutError, Sender},
        Arc, Mutex, OnceLock,
    },
    time::Duration,
};

use serde_json::{json, Value};

/// What the page can ask the player. The sink lives on its own thread (a cpal stream is not Send),
/// so every command travels to it.
enum Cmd {
    Stop,
    Volume(f32),
}

/// Where playback stands, read by the page without ever blocking on the player thread.
#[derive(Clone)]
struct Phase {
    connecting: bool,
    playing: bool,
    error: Option<String>,
}

struct Playing {
    tx: Sender<Cmd>,
    stop: Arc<AtomicBool>,
    bytes: Arc<AtomicU64>,
    phase: Arc<Mutex<Phase>>,
    url: String,
}

static CURRENT: OnceLock<Mutex<Option<Playing>>> = OnceLock::new();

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

/// Fetch the station in the app and hand its bytes to the decoder. A closed station is opened again
/// after 300 ms; the thread ends only when the player stops or the decoder goes away.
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
/// decoder all open on background threads, each step logged before it runs, and the page reads
/// the outcome from state() - connecting, playing, or the Arabic reason it failed. (3.6.21
/// waited here for the decoder, on the page's own thread, and the app hung silent.)
pub fn play(url: &str, volume: f32) -> Value {
    nova_core::log::info(&format!("[radio] native: play asked for {url} at volume {volume:.2}"));
    stop();
    let stop_flag = Arc::new(AtomicBool::new(false));
    let bytes = Arc::new(AtomicU64::new(0));
    let phase = Arc::new(Mutex::new(Phase { connecting: true, playing: false, error: None }));
    let (tx_audio, rx_audio) = channel::<Cmd>();
    let (tx_bytes, rx_bytes) = channel::<Vec<u8>>();

    // the fetcher: station bytes in, on its own thread
    let (url_f, stop_f, bytes_f, phase_f) = (url.to_string(), stop_flag.clone(), bytes.clone(), phase.clone());
    std::thread::spawn(move || feed(url_f, tx_bytes, stop_f, bytes_f, phase_f));

    // the player: sound card, sink and decoder, on their own thread (a cpal stream is not Send)
    let live = Live { rx: Arc::new(Mutex::new(rx_bytes)), buf: Vec::new(), at: 0, pos: 0, stop: stop_flag.clone() };
    let volume = volume.clamp(0.0, 1.0);
    let (phase_a, stop_a, url_a) = (phase.clone(), stop_flag.clone(), url.to_string());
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
        nova_core::log::info(&format!("[radio] native: opening the decoder on the stream: {url_a}"));
        match rodio::Decoder::new(live) {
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
        while let Ok(cmd) = rx_audio.recv() {
            match cmd {
                Cmd::Stop => {
                    sink.stop();
                    break;
                }
                Cmd::Volume(v) => sink.set_volume(v.clamp(0.0, 1.0)),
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

    *current().lock().unwrap() = Some(Playing { tx: tx_audio, stop: stop_flag, bytes, phase, url: url.to_string() });
    nova_core::log::info(&format!("[radio] native: connecting to {url} in the background"));
    json!({ "ok": true, "connecting": true })
}

pub fn stop() {
    let old = current().lock().unwrap().take();
    if let Some(p) = old {
        nova_core::log::info(&format!("[radio] native: stopping {}", p.url));
        let _ = p.tx.send(Cmd::Stop);
        p.stop.store(true, Ordering::Relaxed);
    }
}

pub fn set_volume(v: f32) {
    if let Some(p) = current().lock().unwrap().as_ref() {
        let _ = p.tx.send(Cmd::Volume(v.clamp(0.0, 1.0)));
    }
}

/// What the page shows: connecting, playing or the reason it failed, and how many bytes came
/// in. Read from shared state, so it answers at once even while the decoder is still opening.
pub fn state() -> Value {
    let guard = current().lock().unwrap();
    match guard.as_ref() {
        None => json!({ "playing": false, "connecting": false, "bytes": 0, "error": Value::Null, "url": "" }),
        Some(p) => {
            let phase = p.phase.lock().map(|p| p.clone()).unwrap_or(Phase { connecting: false, playing: false, error: None });
            json!({
                "playing": phase.playing && phase.error.is_none(),
                "connecting": phase.connecting && phase.error.is_none(),
                "bytes": p.bytes.load(Ordering::Relaxed),
                "error": phase.error,
                "url": p.url,
            })
        }
    }
}
