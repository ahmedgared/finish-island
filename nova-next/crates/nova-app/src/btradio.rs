//! The Bluetooth radio itself (3.3.22): on, off, and whether this app is allowed to change it.
//!
//! This runs in our own process on purpose. The radio permission Windows hands out is per app, so
//! asking from a spawned powershell.exe would ask for PowerShell, not for Finish Island - the app
//! would never appear in the radios privacy setting and the answer would be about the wrong program.
//! Microsoft's flow (Radio.SetStateAsync remarks): call RequestAccessAsync once per session, check
//! the result is Allowed, and only then call SetStateAsync. Reading state needs no permission.
//!
//! Everything here runs on a worker thread with COM initialised, never on the window's thread.
use serde_json::{json, Value};
use std::sync::Mutex;
use windows::Devices::Radios::{Radio, RadioAccessStatus, RadioKind, RadioState};
use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};

fn asked() -> &'static Mutex<Option<RadioAccessStatus>> {
    static ASKED: Mutex<Option<RadioAccessStatus>> = Mutex::new(None);
    &ASKED
}

fn com() {
    // a worker thread has no apartment yet; WinRT activation needs one
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
}

fn access_name(a: RadioAccessStatus) -> &'static str {
    if a == RadioAccessStatus::Allowed {
        "Allowed"
    } else if a == RadioAccessStatus::DeniedByUser {
        "DeniedByUser"
    } else if a == RadioAccessStatus::DeniedBySystem {
        "DeniedBySystem"
    } else {
        "Unspecified"
    }
}

fn state_name(s: RadioState) -> &'static str {
    if s == RadioState::On {
        "On"
    } else if s == RadioState::Off {
        "Off"
    } else {
        "Disabled"
    }
}

/// The Bluetooth radios on this machine, if WinRT will hand them over.
fn radios() -> Result<Vec<Radio>, String> {
    com();
    let list = Radio::GetRadiosAsync()
        .map_err(|e| e.to_string())?
        .get()
        .map_err(|e| e.to_string())?;
    let n = list.Size().map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for i in 0..n {
        let Ok(r) = list.GetAt(i) else { continue };
        if r.Kind().map(|k| k == RadioKind::Bluetooth).unwrap_or(false) {
            out.push(r);
        }
    }
    Ok(out)
}

/// Ask once per session, then remember the answer. Microsoft's documented first step.
fn ensure_access() -> RadioAccessStatus {
    if let Ok(guard) = asked().lock() {
        if let Some(a) = *guard {
            return a;
        }
    }
    com();
    let a = Radio::RequestAccessAsync()
        .and_then(|op| op.get())
        .unwrap_or(RadioAccessStatus::Unspecified);
    if let Ok(mut guard) = asked().lock() {
        *guard = Some(a);
    }
    a
}

/// { found, access: "Allowed"|"DeniedByUser"|"DeniedBySystem"|"Unspecified", canSet, state }
pub fn snapshot() -> Value {
    let access = ensure_access();
    let list = match radios() {
        Ok(v) => v,
        Err(e) => {
            return json!({ "found": false, "access": access_name(access), "canSet": false, "state": "", "error": e })
        }
    };
    let Some(r) = list.first() else {
        return json!({ "found": false, "access": access_name(access), "canSet": false, "state": "" });
    };
    json!({
        "found": true,
        "access": access_name(access),
        "canSet": r.CanSetState().unwrap_or(false),
        "state": r.State().map(state_name).unwrap_or(""),
    })
}

/// { ok, access, state, reason?: "access"|"denied"|"no-radio" }
/// ok is only true when Windows reported Allowed for the change and the radio really moved.
pub fn set(on: bool) -> Value {
    let access = ensure_access();
    if access != RadioAccessStatus::Allowed {
        return json!({ "ok": false, "access": access_name(access), "state": "", "reason": "access" });
    }
    let list = match radios() {
        Ok(v) if !v.is_empty() => v,
        _ => return json!({ "ok": false, "access": access_name(access), "state": "", "reason": "no-radio" }),
    };
    let want = if on { RadioState::On } else { RadioState::Off };
    let mut allowed = false;
    let mut last = RadioAccessStatus::Unspecified;
    for r in &list {
        if let Ok(op) = r.SetStateAsync(want) {
            if let Ok(st) = op.get() {
                last = st;
                if st == RadioAccessStatus::Allowed {
                    allowed = true;
                }
            }
        }
    }
    // Windows returns as soon as the request is queued: read the state back before claiming it moved
    let mut state = String::new();
    for _ in 0..10 {
        std::thread::sleep(std::time::Duration::from_millis(120));
        if let Ok(v) = radios() {
            if let Some(r) = v.first() {
                if let Ok(s) = r.State() {
                    state = state_name(s).to_string();
                    if (on && s == RadioState::On) || (!on && s == RadioState::Off) {
                        break;
                    }
                }
            }
        }
    }
    let moved = (on && state == "On") || (!on && state == "Off");
    json!({
        "ok": allowed && moved,
        "access": access_name(last),
        "state": state,
        "reason": if allowed && !moved { "policy" } else { "" },
    })
}
