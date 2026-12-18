//! (3.3.50) The per-app volume mixer: every app that has an audio session on the default speaker,
//! with its own volume and mute, plus the device's. Core Audio only - the same interfaces the
//! media panel already uses - and the device is looked up on every call, so headphones and speakers
//! are followed without extra work.
use serde_json::{json, Value};
use windows::{
    core::{GUID, HSTRING, Interface},
    Win32::{
        Foundation::CloseHandle,
        Media::Audio::{
            eMultimedia, eRender,
            Endpoints::IAudioEndpointVolume,
            IAudioSessionControl2, IAudioSessionManager2, ISimpleAudioVolume, IMMDeviceEnumerator, MMDeviceEnumerator,
        },
        System::{
            Com::{CoCreateInstance, CLSCTX_ALL},
            Threading::{OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION},
        },
    },
};

fn manager() -> windows::core::Result<IAudioSessionManager2> {
    unsafe {
        let en: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let dev = en.GetDefaultAudioEndpoint(eRender, eMultimedia)?;
        dev.Activate(CLSCTX_ALL, None)
    }
}

fn endpoint() -> windows::core::Result<IAudioEndpointVolume> {
    unsafe {
        let en: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let dev = en.GetDefaultAudioEndpoint(eRender, eMultimedia)?;
        dev.Activate(CLSCTX_ALL, None)
    }
}

/// The app behind a process id: its file name without .exe, and the full path for its icon.
fn app_of(pid: u32) -> (String, String) {
    if pid == 0 {
        return ("النظام".into(), String::new());
    }
    unsafe {
        let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return (format!("عملية {pid}"), String::new());
        };
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, windows::core::PWSTR(buf.as_mut_ptr()), &mut len).is_ok();
        let _ = CloseHandle(h);
        if !ok {
            return (format!("عملية {pid}"), String::new());
        }
        let path = String::from_utf16_lossy(&buf[..len as usize]);
        let stem = path
            .rsplit(['\\', '/'])
            .next()
            .unwrap_or("")
            .trim_end_matches(".exe")
            .trim_end_matches(".EXE")
            .to_string();
        let name = if stem.is_empty() { format!("عملية {pid}") } else { stem };
        (name, path)
    }
}

/// Every session on the default speaker that has an app behind it, loudest-name-first stable order.
pub fn list() -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    let Ok(mgr) = manager() else { return out };
    let Ok(list) = (unsafe { mgr.GetSessionEnumerator() }) else { return out };
    let count = unsafe { list.GetCount() }.unwrap_or(0);
    for i in 0..count {
        let Ok(ctrl) = (unsafe { list.GetSession(i) }) else { continue };
        let Ok(c2) = ctrl.cast::<IAudioSessionControl2>() else { continue };
        let Ok(pid) = (unsafe { c2.GetProcessId() }) else { continue };
        // (3.3.52) the system-sounds session is the one with no process behind it. It is NOT skipped
        // with IsSystemSoundsSession(): that answers S_OK for the system session and S_FALSE for the
        // rest, and this binding reports both as Ok, so filtering on it dropped every session there
        // was - the reason the mixer found nothing while Windows listed Telegram.
        if pid == 0 {
            continue;
        }
        if out.iter().any(|v| v["pid"].as_u64() == Some(pid as u64)) {
            continue;
        }
        let Ok(vol) = ctrl.cast::<ISimpleAudioVolume>() else { continue };
        let level = unsafe { vol.GetMasterVolume() }.unwrap_or(1.0);
        let muted = unsafe { vol.GetMute() }.map(|b| b.as_bool()).unwrap_or(false);
        let (name, path) = app_of(pid);
        // the app's own icon, the shell's large icon as a PNG data URL
        let icon = if path.is_empty() { String::new() } else { crate::icons::file_icon(&path) };
        out.push(json!({
            "pid": pid,
            "name": name,
            "path": path,
            "icon": icon,
            "volume": level,
            "muted": muted,
        }));
    }
    out.sort_by(|a, b| a["name"].as_str().unwrap_or("").to_lowercase().cmp(&b["name"].as_str().unwrap_or("").to_lowercase()));
    out
}

/// The default speaker's own volume and mute.
pub fn device() -> Value {
    let Ok(ep) = endpoint() else {
        return json!({ "ok": false });
    };
    let volume = unsafe { ep.GetMasterVolumeLevelScalar() }.unwrap_or(1.0);
    let muted = unsafe { ep.GetMute() }.map(|b| b.as_bool()).unwrap_or(false);
    json!({ "ok": true, "volume": volume, "muted": muted })
}

/// Set one app's volume and/or mute. The session is looked up again, so a slider works on the
/// session as it is now, not as it was when the list was drawn.
pub fn set_app(pid: u32, volume: Option<f32>, mute: Option<bool>) -> bool {
    let Ok(mgr) = manager() else { return false };
    let Ok(list) = (unsafe { mgr.GetSessionEnumerator() }) else { return false };
    let count = unsafe { list.GetCount() }.unwrap_or(0);
    for i in 0..count {
        let Ok(ctrl) = (unsafe { list.GetSession(i) }) else { continue };
        let Ok(c2) = ctrl.cast::<IAudioSessionControl2>() else { continue };
        if unsafe { c2.GetProcessId() }.ok() != Some(pid) {
            continue;
        }
        let Ok(vol) = ctrl.cast::<ISimpleAudioVolume>() else { continue };
        if let Some(v) = volume {
            let v = v.clamp(0.0, 1.0);
            if unsafe { vol.SetMasterVolume(v, &GUID::zeroed()) }.is_err() {
                return false;
            }
        }
        if let Some(m) = mute {
            if unsafe { vol.SetMute(m, &GUID::zeroed()) }.is_err() {
                return false;
            }
        }
        return true;
    }
    false
}

/// Set the device volume and/or mute.
pub fn set_device(volume: Option<f32>, mute: Option<bool>) -> bool {
    let Ok(ep) = endpoint() else { return false };
    if let Some(v) = volume {
        if unsafe { ep.SetMasterVolumeLevelScalar(v.clamp(0.0, 1.0), &GUID::zeroed()) }.is_err() {
            return false;
        }
    }
    if let Some(m) = mute {
        if unsafe { ep.SetMute(m, &GUID::zeroed()) }.is_err() {
            return false;
        }
    }
    true
}

#[allow(dead_code)]
fn _unused(h: HSTRING) -> String {
    h.to_string()
}
