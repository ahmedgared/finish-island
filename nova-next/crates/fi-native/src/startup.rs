//! "Start with Windows": Finish Island's line in the user's Run list, as Windows' own Startup
//! apps page sees it (nova-app startup.rs). Only ever written when the user turns it on or off,
//! and moved to this exe at start when it points at an old install folder (the 1.7 fix).
//! The Microsoft Store's package may not write that list: it has a startup task of its own.
use windows::{
    core::{w, HSTRING, PCWSTR},
    ApplicationModel::{StartupTask, StartupTaskState},
    Win32::{Storage::Packaging::Appx::GetCurrentPackageFullName, System::Registry::*},
};

/// Running as the Store's package, which Windows installs, starts and updates.
pub fn store() -> bool {
    let mut len = 0;
    // 15700: no package
    unsafe { GetCurrentPackageFullName(&mut len, None) }.0 != 15700
}

/// The package's startup task, named in store\AppxManifest.xml. The id is the manifest's to
/// change with it: renamed here alone, the Store build would find no task at all.
fn task() -> Option<StartupTask> {
    nova_sys::media::wait(StartupTask::GetAsync(&HSTRING::from("NotchyStartup")), 3000)
}

const RUN: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
/// 3 in front: turned off in Task Manager
const APPROVED: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run");
const NAME: PCWSTR = w!("Finish Island");
/// (3.3.15) the Run value's name until that build: moved to NAME at start, then removed.
const OLD_NAME: PCWSTR = w!("electron.app.Nova Island");

fn exe() -> String {
    std::env::current_exe().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default()
}

/// Only an installed build changes the registry: a copy run from where Cargo built it (its exe
/// sits next to "deps") never touches it.
fn installed() -> bool {
    !cfg!(debug_assertions)
        && std::env::current_exe().map(|p| !p.to_string_lossy().contains("nova-next-target") && !p.parent().is_some_and(|d| d.join("deps").is_dir())).unwrap_or(false)
}

fn read(key: PCWSTR, name: PCWSTR) -> Option<Vec<u8>> {
    let mut buf = vec![0u8; 2048];
    let mut size = buf.len() as u32;
    unsafe { RegGetValueW(HKEY_CURRENT_USER, key, name, RRF_RT_ANY, None, Some(buf.as_mut_ptr() as *mut _), Some(&mut size)) }.ok().ok()?;
    buf.truncate(size as usize);
    Some(buf)
}

fn line(key: PCWSTR, name: PCWSTR) -> Option<String> {
    let units: Vec<u16> = read(key, name)?.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).take_while(|c| *c != 0).collect();
    Some(String::from_utf16_lossy(&units))
}

/// What a Run command points at: the quoted path, or its first word.
fn target(cmd: &str) -> &str {
    match cmd.strip_prefix('"') {
        Some(r) => r.split('"').next().unwrap_or(""),
        None => cmd.split(' ').next().unwrap_or(""),
    }
}

pub fn on() -> bool {
    if store() {
        return task().and_then(|t| t.State().ok()).is_some_and(|s| s == StartupTaskState::Enabled || s == StartupTaskState::EnabledByPolicy);
    }
    line(RUN, NAME).is_some_and(|l| target(&l).eq_ignore_ascii_case(&exe())) && read(APPROVED, NAME).is_none_or(|b| b.first() != Some(&3))
}

pub fn set(on: bool) {
    if store() {
        // turned off in Task Manager, it stays off: Windows lets only the user turn it back
        if let Some(t) = task() {
            if on {
                let _ = nova_sys::media::wait(t.RequestEnableAsync(), 10_000);
            } else {
                let _ = t.Disable();
            }
        }
        return;
    }
    write(RUN, NAME, on);
    if on {
        // turned on here after being turned off in Task Manager: its mark goes too
        write(APPROVED, NAME, false);
    }
}

fn write(key: PCWSTR, name: PCWSTR, on: bool) {
    unsafe {
        if on {
            let v = HSTRING::from(format!("\"{}\"", exe()));
            let _ = RegSetKeyValueW(HKEY_CURRENT_USER, key, name, REG_SZ.0, Some(v.as_ptr() as *const _), (v.len() as u32 + 1) * 2);
        } else {
            let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, key, name);
        }
    }
}

/// Writes a value as it stands: text for the Run list, the same bytes for StartupApproved.
fn put(key: PCWSTR, name: PCWSTR, kind: u32, bytes: &[u8]) {
    unsafe {
        let _ = RegSetKeyValueW(HKEY_CURRENT_USER, key, name, kind, Some(bytes.as_ptr() as *const _), bytes.len() as u32);
    }
}

/// (3.3.15) The Run value was named after the upstream app; Task Manager showed that name.
/// Moves it to this build's name, keeping what it pointed at and whether it was turned off.
fn rename_old_run_value() {
    let Some(cmd) = line(RUN, OLD_NAME) else { return };
    if line(RUN, NAME).is_none() && !cmd.is_empty() {
        let v: Vec<u16> = cmd.encode_utf16().chain([0]).collect();
        let bytes: Vec<u8> = v.iter().flat_map(|u| u.to_le_bytes()).collect();
        put(RUN, NAME, REG_SZ.0, &bytes);
    }
    if let Some(approved) = read(APPROVED, OLD_NAME) {
        put(APPROVED, NAME, REG_BINARY.0, &approved);
        write(APPROVED, OLD_NAME, false);
    }
    write(RUN, OLD_NAME, false);
    nova_core::log::info("start with Windows: the entry is now Finish Island");
}

/// At start: the old name becomes this one's, and an entry left pointing at an old install
/// folder follows this exe, keeping it disabled if the user turned it off in Task Manager.
pub fn refresh() {
    if !installed() || store() {
        return;
    }
    rename_old_run_value();
    let Some(cmd) = line(RUN, NAME) else { return };
    let old = target(&cmd).to_string();
    if old.is_empty() || old.eq_ignore_ascii_case(&exe()) {
        return;
    }
    write(RUN, NAME, true);
    let disabled = read(APPROVED, NAME).is_some_and(|b| b.first() == Some(&3));
    nova_core::log::info(&format!("start with Windows: moved the entry from {old} to {}{}", exe(), if disabled { " (kept disabled)" } else { "" }));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_of_its_own() {
        // a made-up key: the real list is left alone
        let key = w!(r"Software\FinishIslandTest");
        write(key, NAME, true);
        assert_eq!(line(key, NAME), Some(format!("\"{}\"", exe())));
        write(key, NAME, false);
        assert_eq!(line(key, NAME), None);
        let _ = unsafe { RegDeleteKeyW(HKEY_CURRENT_USER, key) };
    }
}
