//! Paired Bluetooth devices (3.3.18). The island shows what is connected and what is only paired,
//! and never connects or disconnects anything: Windows keeps the list, and PowerShell reads it
//! (Get-PnpDevice). A paired device that is switched off is simply not present, which is how the
//! two groups are told apart.
//!
//! (3.3.19) Two things used to hang the whole island: the query ran on the window's own thread, and
//! nothing bounded how long PowerShell could take. It now runs on a worker (router: `later`), gives
//! up after a few seconds, and a result is reused for ten so tapping the tab twice does not start a
//! second PowerShell.
use serde_json::{json, Value};
use std::io::Read;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

const SCRIPT: &str = "$ErrorActionPreference='SilentlyContinue';\
$all = @(Get-PnpDevice -Class Bluetooth);\
$radio = @($all | Where-Object { $_.InstanceId -like 'USB\\*' -or $_.InstanceId -like 'BTH\\MS_BTHBRB*' -or $_.FriendlyName -match 'Radio|Adapter' });\
$dev = @($all | Where-Object { $_.FriendlyName -and $_.InstanceId -notlike 'BTH\\MS_*' -and $_.FriendlyName -notmatch 'Radio|Adapter|Enumerator|Protocol|Service|Transport|Microsoft|Intel|Realtek|Qualcomm|MediaTek|Broadcom|Personal Area Network' } | Select-Object @{n='name';e={$_.FriendlyName}}, @{n='ok';e={$_.Status -eq 'OK'}}, @{n='present';e={[bool]$_.Present}});\
@{ radio = ($radio.Count -gt 0); devices = $dev } | ConvertTo-Json -Compress -Depth 4";

/// How long PowerShell gets before the tab says Windows did not answer.
const WAIT: Duration = Duration::from_secs(6);
/// A result stays fresh this long, so a second tap does not start another PowerShell.
const FRESH: Duration = Duration::from_secs(10);

fn cache() -> &'static Mutex<Option<(Instant, Value)>> {
    static CACHE: OnceLock<Mutex<Option<(Instant, Value)>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(None))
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
    let v = read();
    if let Ok(mut guard) = cache().lock() {
        *guard = Some((Instant::now(), v.clone()));
    }
    v
}

fn read() -> Value {
    let spawned = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", SCRIPT])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn();
    let mut child = match spawned {
        Ok(c) => c,
        Err(_) => return fail("no-powershell"),
    };

    // read the pipe on its own thread so a slow answer cannot hold the caller
    let (tx, rx) = std::sync::mpsc::channel::<Vec<u8>>();
    if let Some(mut out) = child.stdout.take() {
        std::thread::spawn(move || {
            let mut buf = Vec::new();
            let _ = out.read_to_end(&mut buf);
            let _ = tx.send(buf);
        });
    }
    let buf = match rx.recv_timeout(WAIT) {
        Ok(buf) => buf,
        Err(_) => {
            let _ = child.kill();
            let _ = child.wait();
            return fail("timeout");
        }
    };
    let _ = child.wait();

    let text = String::from_utf8_lossy(&buf);
    let Ok(parsed) = serde_json::from_str::<Value>(text.trim()) else {
        return fail("no-powershell");
    };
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
