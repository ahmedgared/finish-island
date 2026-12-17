//! Bluetooth (3.3.18, reworked 3.3.20). The island shows what is connected and what is only
//! paired, and switches the Bluetooth radio itself on and off.
//!
//! Three rules this file follows, each learned from a real failure:
//!  * nothing runs on the window's thread: PowerShell takes a second or more, and the island
//!    cannot repaint while that thread waits (that was the "tap the tab and it freezes" bug);
//!  * every PowerShell runs with CREATE_NO_WINDOW: the app has no console of its own, so a plain
//!    spawn pops a black terminal window on top of the island;
//!  * every read is bounded, so a wedged driver cannot leave the tab reading forever.
use serde_json::{json, Value};
use std::io::Read;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

/// CREATE_NO_WINDOW: the child gets no console, so no terminal window appears over the island.
#[cfg(windows)]
const NO_WINDOW: u32 = 0x0800_0000;

const LIST_SCRIPT: &str = "$ErrorActionPreference='SilentlyContinue';\
$all = @(Get-PnpDevice -Class Bluetooth);\
$radio = @($all | Where-Object { $_.InstanceId -like 'USB\\*' -or $_.InstanceId -like 'BTH\\MS_BTHBRB*' -or $_.FriendlyName -match 'Radio|Adapter' });\
$dev = @($all | Where-Object { $_.FriendlyName -and $_.InstanceId -notlike 'BTH\\MS_*' -and $_.FriendlyName -notmatch 'Radio|Adapter|Enumerator|Protocol|Service|Transport|Microsoft|Intel|Realtek|Qualcomm|MediaTek|Broadcom|Personal Area Network' } | Select-Object @{n='name';e={$_.FriendlyName}}, @{n='ok';e={$_.Status -eq 'OK'}}, @{n='present';e={[bool]$_.Present}});\
@{ radio = ($radio.Count -gt 0); devices = $dev } | ConvertTo-Json -Compress -Depth 4";

// The Windows Runtime radio API, the same one Windows' own Bluetooth switch uses. PowerShell
// cannot await a WinRT operation directly, hence the AsTask/Await helper.
const RADIO_HEAD: &str = "$ErrorActionPreference='SilentlyContinue';\
Add-Type -AssemblyName System.Runtime.WindowsRuntime;\
$null = [Windows.Devices.Radios.Radio,Windows.System.Devices,ContentType=WindowsRuntime];\
$m = ([System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object { $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1' })[0];\
function Await($t, $rt) { $a = $m.MakeGenericMethod($rt); $n = $a.Invoke($null, @($t)); $n.Wait(-1) | Out-Null; $n.Result };\
$rs = Await ([Windows.Devices.Radios.Radio]::GetRadiosAsync()) ([System.Collections.Generic.IReadOnlyList[Windows.Devices.Radios.Radio]]);\
$bt = @($rs | Where-Object { $_.Kind -eq 'Bluetooth' });\
if (-not $bt.Count) { '{\"found\":false}' } else { $r = $bt[0]; ";

/// { found, state: "On"|"Off", canSet: bool }
const RADIO_READ: &str =
    "@{ found = $true; state = \"$($r.State)\"; canSet = [bool]$r.CanSetState } | ConvertTo-Json -Compress }";

/// How long a read gets before the tab says Windows did not answer.
const WAIT: Duration = Duration::from_secs(6);
/// A device list stays fresh this long, so a second tap does not start another PowerShell.
const FRESH: Duration = Duration::from_secs(10);

fn cache() -> &'static Mutex<Option<(Instant, Value)>> {
    static CACHE: OnceLock<Mutex<Option<(Instant, Value)>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(None))
}

/// Run one PowerShell script with no console window and a hard time limit.
fn run(script: &str, wait: Duration) -> Option<Value> {
    let mut cmd = std::process::Command::new("powershell");
    cmd.args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", script])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null());
    #[cfg(windows)]
    cmd.creation_flags(NO_WINDOW);
    let mut child = cmd.spawn().ok()?;

    // read the pipe on its own thread so a slow answer cannot hold the caller
    let (tx, rx) = std::sync::mpsc::channel::<Vec<u8>>();
    if let Some(mut out) = child.stdout.take() {
        std::thread::spawn(move || {
            let mut buf = Vec::new();
            let _ = out.read_to_end(&mut buf);
            let _ = tx.send(buf);
        });
    }
    let buf = match rx.recv_timeout(wait) {
        Ok(buf) => buf,
        Err(_) => {
            let _ = child.kill();
            let _ = child.wait();
            return None;
        }
    };
    let _ = child.wait();
    let text = String::from_utf8_lossy(&buf);
    serde_json::from_str::<Value>(text.trim()).ok()
}

/// { devices: [{name, ok, present}], radio: bool, error: "no-powershell"|"timeout"|null }
/// Connected devices come first, then the paired ones that are out of range or switched off.
pub fn list() -> Value {
    if let Ok(guard) = cache().lock() {
        if let Some((at, v)) = guard.as_ref() {
            if at.elapsed() < FRESH {
                return v.clone();
            }
        }
    }
    let v = match run(LIST_SCRIPT, WAIT) {
        Some(parsed) => shape(parsed),
        None => fail("timeout"),
    };
    if let Ok(mut guard) = cache().lock() {
        *guard = Some((Instant::now(), v.clone()));
    }
    v
}

fn shape(parsed: Value) -> Value {
    let radio = parsed["radio"].as_bool().unwrap_or(false);
    let connected = |d: &Value| d["present"].as_bool().unwrap_or(false) && d["ok"].as_bool().unwrap_or(false);
    let mut devices: Vec<Value> = parsed["devices"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter(|d| d["name"].as_str().map(|n| !n.trim().is_empty()).unwrap_or(false))
        .collect();
    devices.sort_by_key(|d| !connected(d));
    // one row per device: Windows lists the same name once per profile it knows about
    let mut seen: Vec<String> = Vec::new();
    devices.retain(|d| {
        let name = d["name"].as_str().unwrap_or("").trim().to_lowercase();
        if seen.contains(&name) {
            return false;
        }
        seen.push(name);
        true
    });
    json!({ "devices": devices, "radio": radio || !devices.is_empty(), "error": Value::Null })
}

fn fail(why: &str) -> Value {
    json!({ "devices": [], "radio": false, "error": why })
}

/// { found: bool, state: "On"|"Off", canSet: bool, error?: str } - the radio itself, not a device.
pub fn radio() -> Value {
    let script = format!("{}{}", RADIO_HEAD, RADIO_READ);
    match run(&script, WAIT) {
        Some(v) => v,
        None => json!({ "found": false, "state": "", "canSet": false, "error": "timeout" }),
    }
}

/// Turn the Bluetooth radio on or off. { ok: bool, state, access, error?: str }
pub fn set_radio(on: bool) -> Value {
    let want = if on { "On" } else { "Off" };
    let tail = format!(
        "$a = Await ($r.SetStateAsync('{}')) ([Windows.Devices.Radios.RadioAccessStatus]);\
@{{ ok = ($a -eq 'Allowed'); state = \"$($r.State)\"; access = \"$a\" }} | ConvertTo-Json -Compress }}",
        want
    );
    let script = format!("{}{}", RADIO_HEAD, tail);
    let v = match run(&script, Duration::from_secs(10)) {
        Some(v) => v,
        None => json!({ "ok": false, "state": "", "access": "", "error": "timeout" }),
    };
    // the device list changes with the radio: drop the cached copy so the next read is fresh
    if let Ok(mut guard) = cache().lock() {
        *guard = None;
    }
    v
}
