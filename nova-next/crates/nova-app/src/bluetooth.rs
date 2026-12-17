//! Bluetooth (3.3.18, reworked 3.3.21). What is actually connected, what is only paired, and the
//! radio itself.
//!
//! Three rules this file follows, each learned from a real failure:
//!  * nothing runs on the window's thread: PowerShell takes a second or more, and the island
//!    cannot repaint while that thread waits (that was the "tap the tab and it freezes" bug);
//!  * every PowerShell runs with CREATE_NO_WINDOW: the app has no console of its own, so a plain
//!    spawn pops a black terminal window on top of the island;
//!  * "connected" comes only from the Windows Runtime, which is what Windows' own panel shows.
//!    Get-PnpDevice says Present/OK for a paired device that is switched off, so it cannot tell
//!    the two apart and must never be used to claim a device is connected.
use serde_json::{json, Value};
use std::io::Read;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

/// CREATE_NO_WINDOW: the child gets no console, so no terminal window appears over the island.
#[cfg(windows)]
const NO_WINDOW: u32 = 0x0800_0000;

// One script, one round trip: the radio's state and whether Windows lets an app switch it, the
// devices Windows itself reports as connected, and the paired list.
const SCRIPT: &str = "$ErrorActionPreference='SilentlyContinue';\
Add-Type -AssemblyName System.Runtime.WindowsRuntime;\
$null = [Windows.Devices.Radios.Radio,Windows.System.Devices,ContentType=WindowsRuntime];\
$null = [Windows.Devices.Bluetooth.BluetoothDevice,Windows.Devices.Bluetooth,ContentType=WindowsRuntime];\
$null = [Windows.Devices.Enumeration.DeviceInformation,Windows.Devices.Enumeration,ContentType=WindowsRuntime];\
$m = ([System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object { $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1' })[0];\
function Await($t, $rt) { $a = $m.MakeGenericMethod($rt); $n = $a.Invoke($null, @($t)); $n.Wait(-1) | Out-Null; $n.Result };\
$rs = Await ([Windows.Devices.Radios.Radio]::GetRadiosAsync()) ([System.Collections.Generic.IReadOnlyList[Windows.Devices.Radios.Radio]]);\
$r = @($rs | Where-Object { $_.Kind -eq 'Bluetooth' })[0];\
$state = if ($r) { \"$($r.State)\" } else { '' };\
$can = if ($r) { [bool]$r.CanSetState } else { $false };\
$conn = @(); $winrt = $true;\
try { $sel = [Windows.Devices.Bluetooth.BluetoothDevice]::GetDeviceSelectorFromConnectionStatus('Connected');\
$infos = Await ([Windows.Devices.Enumeration.DeviceInformation]::FindAllAsync($sel)) ([Windows.Devices.Enumeration.DeviceInformationCollection]);\
$conn = @($infos | ForEach-Object { $_.Name } | Where-Object { $_ }) } catch { $winrt = $false };\
$all = @(Get-PnpDevice -Class Bluetooth);\
$radio = @($all | Where-Object { $_.InstanceId -like 'USB\\*' -or $_.InstanceId -like 'BTH\\MS_BTHBRB*' -or $_.FriendlyName -match 'Radio|Adapter' });\
$dev = @($all | Where-Object { $_.FriendlyName -and $_.InstanceId -notlike 'BTH\\MS_*' -and $_.FriendlyName -notmatch 'Radio|Adapter|Enumerator|Protocol|Service|Transport|Microsoft|Intel|Realtek|Qualcomm|MediaTek|Broadcom|Personal Area Network' } | Select-Object @{n='name';e={$_.FriendlyName}});\
@{ radio = ($radio.Count -gt 0); state = $state; canSet = $can; winrt = $winrt; connected = $conn; devices = $dev } | ConvertTo-Json -Compress -Depth 4";

/// How long a read gets before the tab says Windows did not answer.
const WAIT: Duration = Duration::from_secs(8);
/// A result stays fresh this long, so a second tap does not start another PowerShell.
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

/// { devices: [{name, connected}], state: "On"|"Off"|"", canSet, winrt, radio, error }
/// Connected first, then the paired ones; a device is only marked connected when Windows says so.
pub fn list() -> Value {
    if let Ok(guard) = cache().lock() {
        if let Some((at, v)) = guard.as_ref() {
            if at.elapsed() < FRESH {
                return v.clone();
            }
        }
    }
    let v = match run(SCRIPT, WAIT) {
        Some(parsed) => shape(parsed),
        None => fail("timeout"),
    };
    if let Ok(mut guard) = cache().lock() {
        *guard = Some((Instant::now(), v.clone()));
    }
    v
}

fn shape(parsed: Value) -> Value {
    let connected: Vec<String> = parsed["connected"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str())
                .map(|s| s.trim().to_lowercase())
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default();
    let mut rows: Vec<Value> = parsed["devices"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|d| {
            let name = d["name"].as_str()?.trim().to_string();
            if name.is_empty() {
                return None;
            }
            let on = connected.contains(&name.to_lowercase());
            Some(json!({ "name": name, "connected": on }))
        })
        .collect();
    // one row per device, and the connected ones first
    let mut seen: Vec<String> = Vec::new();
    rows.retain(|d| {
        let name = d["name"].as_str().unwrap_or("").to_lowercase();
        if seen.contains(&name) {
            return false;
        }
        seen.push(name);
        true
    });
    rows.sort_by_key(|d| !d["connected"].as_bool().unwrap_or(false));
    json!({
        "devices": rows,
        "state": parsed["state"].as_str().unwrap_or(""),
        "canSet": parsed["canSet"].as_bool().unwrap_or(false),
        "winrt": parsed["winrt"].as_bool().unwrap_or(false),
        "radio": parsed["radio"].as_bool().unwrap_or(false),
        "error": Value::Null,
    })
}

fn fail(why: &str) -> Value {
    json!({ "devices": [], "state": "", "canSet": false, "winrt": false, "radio": false, "error": why })
}

/// Turn the Bluetooth radio on or off. { ok, state, access, error?: str }
/// Windows decides: an adapter that cannot be switched reports CanSetState false, and SetState
/// answers DeniedBy* - both are reported as they are, never as success.
pub fn set_radio(on: bool) -> Value {
    let want = if on { "On" } else { "Off" };
    let head = "$ErrorActionPreference='SilentlyContinue';\
Add-Type -AssemblyName System.Runtime.WindowsRuntime;\
$null = [Windows.Devices.Radios.Radio,Windows.System.Devices,ContentType=WindowsRuntime];\
$m = ([System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object { $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1' })[0];\
function Await($t, $rt) { $a = $m.MakeGenericMethod($rt); $n = $a.Invoke($null, @($t)); $n.Wait(-1) | Out-Null; $n.Result };\
$rs = Await ([Windows.Devices.Radios.Radio]::GetRadiosAsync()) ([System.Collections.Generic.IReadOnlyList[Windows.Devices.Radios.Radio]]);\
$r = @($rs | Where-Object { $_.Kind -eq 'Bluetooth' })[0];\
if (-not $r) { '{\"ok\":false,\"access\":\"NoRadio\"}' } else { ";
    let tail = format!(
        "$a = Await ($r.SetStateAsync('{}')) ([Windows.Devices.Radios.RadioAccessStatus]);\
@{{ ok = ($a -eq 'Allowed'); state = \"$($r.State)\"; access = \"$a\" }} | ConvertTo-Json -Compress }}",
        want
    );
    let script = format!("{}{}", head, tail);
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
