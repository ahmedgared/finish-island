//! Finish Island without a browser inside the island (3.6.52, adapted from Notchy, GPL-3.0):
//! the island is drawn by the app itself; Settings, the mini player and the radio/tasks
//! windows are WebView2 pages in child processes of their own.
//!   --shots <ref/out> <out>   draws each reference state and says how far it is from the page's
//!   --settings <window> <dir> the Settings window of the island whose window that is
//!   --radio <window> <dir>    the Quran Radio window (it plays the station itself)
//!   --tasks <window> <dir>    the Tasks window
//!   --mini <id> <s> <title> <dir> the mini player with that video
//!   --record <file> [<l,t,r,b> <sound> <mic>]  the screen's part to an mp4, until its input ends
//!   --pick                    asks which files, and writes their paths
//!   --hidden [<film dir>]     runs without showing itself; each moving frame is saved there
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#[path = "../../nova-app/src/adhan.rs"]
mod adhan;
mod ai;
mod apps_tab;
mod picker;
mod closed;
mod egypt;
mod fx;
mod game;
mod app;
mod area;
#[path = "../../nova-app/src/banners.rs"]
mod banners;
mod blur;
mod boost;
mod call;
mod card;
#[path = "../../nova-app/src/files.rs"]
#[allow(dead_code)]
mod files;
/// The radio's sound: nova-app's rodio player, unchanged (mp3 + aac; set_volume never
/// touches the station or restarts the stream). Played by the --radio process.
#[path = "../../nova-app/src/sound.rs"]
#[allow(dead_code)]
mod radio_player;
/// A theme from a file the user picked: nova-app's validator, unchanged (data, never code).
#[path = "../../nova-app/src/theme_import.rs"]
#[allow(dead_code)]
mod theme_import;
mod grab;
mod inbox;
mod leveldb;
mod lists;
mod matches;
mod mini;
mod motion;
mod names;
mod paint;
mod phone;
mod prayer;
mod pro_tab;
mod qr;
mod radio_tab;
mod radio_window;
mod record;
mod scene;
mod settings;
mod shots;
mod song;
mod sound;
mod startup;
mod system;
mod tasks_window;
mod text;
mod theme;
mod tools_files;
mod tools_logic;
mod tools_tab;
mod timer;
mod tray;
mod update;

/// The app's own folder, once the island or Settings has started in it.
static FOLDER: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();
fn data_dir() -> std::path::PathBuf {
    FOLDER.get().cloned().unwrap_or_default()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    use windows::Win32::System::Com::*;
    // a start that fails must not be silent: the app would just be gone
    let (start, seen) = (std::time::Instant::now(), matches!(args.get(1).map(String::as_str), None | Some("--updated" | "--settings")) && args.len() < 5);
    std::panic::set_hook(Box::new(move |why| fail(&why.to_string(), seen && start.elapsed().as_secs() < 60)));
    let page = args.get(1).is_some_and(|a| a == "--settings" || a == "--mini" || a == "--pick" || a == "--radio" || a == "--tasks");
    unsafe {
        let _ = CoInitializeEx(None, if page { COINIT_APARTMENTTHREADED } else { COINIT_MULTITHREADED });
    }
    match args.get(1).map(String::as_str) {
        Some("--shots") => shots::run(&args[2], &args[3]).expect("shots"),
        Some("--theme-shots") => shots::theme_shots(&args[2], args.get(3).and_then(|a| a.parse().ok()).unwrap_or(0)).expect("theme shots"),
        Some("--record") => {
            record::run(&args[2..]).expect("the recorder");
            // the file is finished: not a second more for the drivers to leave
            end();
        }
        Some("--pick") => {
            for f in phone::pick().unwrap_or_default() {
                println!("{f}");
            }
            end();
        }
        Some("--settings") => settings::run(args[2].parse().expect("a window"), args[3].clone().into(), args.get(4).map(String::as_str)).expect("settings"),
        Some("--radio") => radio_window::run(args[2].parse().expect("a window"), args[3].clone().into()).expect("radio"),
        Some("--tasks") => tasks_window::run(args[2].parse().expect("a window"), args[3].clone().into()).expect("tasks"),
        Some("--mini") if !cfg!(feature = "store") => mini::run(&args[2], args[3].parse().unwrap_or(0.0), &args[4], args[5].clone().into()).expect("the mini player"),
        // the version before made way: once it is gone, this one is the notch
        Some("--updated") => {
            app::wait_for(args[2].parse().unwrap_or(0));
            // only when the file's name changed with the version: a new file that writes itself into the
            // startup list for nothing is what Defender takes for malware
            if args.get(3).is_some_and(|a| a == "1") && !startup::on() {
                startup::set(true);
            }
            app::run(app::Trial { hidden: args.len() > 4, film: args.get(4).cloned() }).expect("the island");
            end();
        }
        a => {
            if a != Some("--hidden") {
                install_ping();
            }
            app::run(app::Trial { hidden: a == Some("--hidden"), film: args.get(2).cloned() }).expect("the island");
            // all is saved and put back by now; at once, because what the desktop's widgets drew with
            // (a thread's own, freed while Windows takes the DLLs down) made a normal exit crash
            end();
        }
    }
}

/// Why it ended: to error.txt in the app's folder, and on the screen if it had only just started.
fn fail(why: &str, show: bool) {
    use windows::{core::{w, HSTRING}, Win32::UI::WindowsAndMessaging::*};
    let build = nova_sys::taskbar::windows_build();
    let text = format!("Finish Island couldn't open on this computer.\n\n{why}\n\nFinish Island {}, Windows build {build}\nA picture of this message helps to fix it: github.com/ahmedgared/finish-island/issues", env!("CARGO_PKG_VERSION"));
    eprintln!("{why}");
    if let Some(dir) = FOLDER.get() {
        let _ = std::fs::write(dir.join("error.txt"), &text);
    }
    // on a thread of its own: this one may be in the middle of anything. Not while Windows shuts down.
    if show && unsafe { GetSystemMetrics(SM_SHUTTINGDOWN) } == 0 {
        let _ = std::thread::spawn(move || unsafe { MessageBoxW(None, &HSTRING::from(text), w!("Finish Island"), MB_OK | MB_ICONERROR | MB_TOPMOST | MB_SETFOREGROUND) }).join();
    }
}

fn end() {
    use windows::Win32::System::Threading::*;
    unsafe {
        let _ = TerminateProcess(GetCurrentProcess(), 0);
    }
}

/// (3.6.36, native in 3.6.52) The install ping, once a day on island start: the owner panel
/// counts who installed the tool, with the device name every account call already sends
/// (pages/views/install-ping.js did this from the island page; there is no page now). On a
/// thread of its own, failure silent, and the day is only marked once the service answered.
fn install_ping() {
    std::thread::spawn(|| {
        let dir = std::path::PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join(app::folder());
        let today = nova_core::log::iso_now()[..10].to_string();
        let marker = dir.join("install-ping.txt");
        if std::fs::read_to_string(&marker).is_ok_and(|d| d.trim() == today) {
            return;
        }
        let base = nova_core::features::Features::load(nova_core::settings::Store::new(dir.clone())).get()["acctBase"].as_str().unwrap_or("").to_string();
        let body = serde_json::json!({ "version": env!("CARGO_PKG_VERSION") });
        let r = nova_services::accounts::call_via(&base, "/api/install", Some(body), "");
        if r["status"].as_u64().is_some_and(|s| (200..300).contains(&s)) {
            let _ = std::fs::create_dir_all(&dir);
            let _ = std::fs::write(&marker, today);
        }
    });
}
