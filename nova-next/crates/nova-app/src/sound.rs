//! (3.6.21) The radio's sound, played by the app itself.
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
    State(Sender<Value>),
}

struct Playing {
    tx: Sender<Cmd>,
    stop: Arc<AtomicBool>,
    bytes: Arc<AtomicU64>,
    error: Arc<Mutex<Option<String>>>,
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
fn feed(url: String, tx: Sender<Vec<u8>>, stop: Arc<AtomicBool>, bytes: Arc<AtomicU64>, error: Arc<Mutex<Option<String>>>) {
    let mut empty_runs = 0u32;
    while !stop.load(Ordering::Relaxed) {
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
                    if let Ok(mut slot) = error.lock() {
                        *slot = Some(format!("مش قادر أوصل للمحطة: {e}"));
                    }
                }
            }
        }
        if bytes.load(Ordering::Relaxed) == before {
            empty_runs += 1;
            if empty_runs >= 8 {
                nova_core::log::error("[radio] native: the station keeps closing without audio");
                if let Ok(mut slot) = error.lock() {
                    if slot.is_none() {
                        *slot = Some("المحطة مش بتبعت صوت".to_string());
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

/// Play `url` at `volume` (0.0 - 1.0). The station is fetched on a worker thread, the sound card and
/// the sink are opened on their own thread, and the page is told at once whether that worked.
pub fn play(url: &str, volume: f32) -> Value {
    stop();
    let stop_flag = Arc::new(AtomicBool::new(false));
    let bytes = Arc::new(AtomicU64::new(0));
    let error: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
    let (tx_audio, rx_audio) = channel::<Cmd>();
    let (tx_bytes, rx_bytes) = channel::<Vec<u8>>();
    let (tx_ready, rx_ready) = channel::<Result<(), String>>();

    let (url_s, stop_c, bytes_c, error_c) = (url.to_string(), stop_flag.clone(), bytes.clone(), error.clone());
    std::thread::spawn(move || feed(url_s, tx_bytes, stop_c, bytes_c, error_c));

    let live = Live { rx: Arc::new(Mutex::new(rx_bytes)), buf: Vec::new(), at: 0, pos: 0, stop: stop_flag.clone() };
    let volume = volume.clamp(0.0, 1.0);
    let error_a = error.clone();
    let stop_a = stop_flag.clone();
    let bytes_a = bytes.clone();
    let url_a = url.to_string();
    std::thread::spawn(move || {
        // the stream object must outlive the sink and is not Send: it lives and dies with this thread
        let (stream, handle) = match rodio::OutputStream::try_default() {
            Ok(v) => v,
            Err(e) => {
                let msg = format!("مفيش جهاز صوت: {e}");
                nova_core::log::error(&format!("[radio] native: no audio device: {e}"));
                if let Ok(mut slot) = error_a.lock() {
                    *slot = Some(msg.clone());
                }
                let _ = tx_ready.send(Err(msg));
                return;
            }
        };
        let sink = match rodio::Sink::try_new(&handle) {
            Ok(s) => s,
            Err(e) => {
                let msg = format!("مش قادر أفتح الصوت: {e}");
                nova_core::log::error(&format!("[radio] native: the sink would not open: {e}"));
                if let Ok(mut slot) = error_a.lock() {
                    *slot = Some(msg.clone());
                }
                let _ = tx_ready.send(Err(msg));
                return;
            }
        };
        sink.set_volume(volume);
        match rodio::Decoder::new(live) {
            Ok(dec) => {
                nova_core::log::info(&format!("[radio] native: the decoder is open, playing: {url_a}"));
                sink.append(dec);
                let _ = tx_ready.send(Ok(()));
            }
            Err(e) => {
                let msg = format!("مش قادر أفك ترميز الصوت: {e}");
                nova_core::log::error(&format!("[radio] native: the decoder would not open: {e}: {url_a}"));
                if let Ok(mut slot) = error_a.lock() {
                    *slot = Some(msg.clone());
                }
                let _ = tx_ready.send(Err(msg));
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
                Cmd::State(reply) => {
                    let err = error_a.lock().ok().and_then(|e| e.clone());
                    let _ = reply.send(json!({
                        "playing": !sink.empty() && err.is_none(),
                        "bytes": bytes_a.load(Ordering::Relaxed),
                        "error": err,
                        "url": url_a,
                    }));
                }
            }
        }
        stop_a.store(true, Ordering::Relaxed);
        drop(stream);
        nova_core::log::info("[radio] native: the player has stopped");
    });

    let ready = rx_ready.recv_timeout(Duration::from_secs(12)).unwrap_or_else(|_| Err("مفيش رد من الصوت".to_string()));
    if let Err(msg) = &ready {
        stop_flag.store(true, Ordering::Relaxed);
        return json!({ "ok": false, "error": msg });
    }
    *current().lock().unwrap() = Some(Playing { tx: tx_audio, stop: stop_flag, bytes, error, url: url.to_string() });
    nova_core::log::info(&format!("[radio] native: playing {url} at volume {volume:.2}"));
    json!({ "ok": true })
}

pub fn stop() {
    let old = current().lock().unwrap().take();
    if let Some(p) = old {
        let _ = p.tx.send(Cmd::Stop);
        p.stop.store(true, Ordering::Relaxed);
        nova_core::log::info("[radio] native: stopped");
    }
}

pub fn set_volume(v: f32) {
    if let Some(p) = current().lock().unwrap().as_ref() {
        let _ = p.tx.send(Cmd::Volume(v.clamp(0.0, 1.0)));
        nova_core::log::info(&format!("[radio] native: volume {:.2}", v.clamp(0.0, 1.0)));
    }
}

/// What the page shows: playing or not, how many bytes came in, and the reason if it failed.
pub fn state() -> Value {
    let (tx, rx) = channel::<Value>();
    let sent = {
        let guard = current().lock().unwrap();
        match guard.as_ref() {
            None => return json!({ "playing": false, "bytes": 0, "error": Value::Null, "url": "" }),
            Some(p) => p.tx.send(Cmd::State(tx)).is_ok(),
        }
    };
    if !sent {
        return json!({ "playing": false, "bytes": 0, "error": Value::Null, "url": "" });
    }
    rx.recv_timeout(Duration::from_millis(400)).unwrap_or_else(|_| json!({ "playing": false, "bytes": 0, "error": Value::Null, "url": "" }))
}
