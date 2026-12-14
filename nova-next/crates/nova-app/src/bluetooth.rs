//! Paired Bluetooth devices (3.3.18). The island shows what is connected and what is only paired,
//! and never connects or disconnects anything: Windows keeps the list, and PowerShell reads it
//! (Get-PnpDevice). A paired device that is switched off is simply not present, which is how the
//! two groups are told apart.
use serde_json::{json, Value};

const SCRIPT: &str = "$ErrorActionPreference='SilentlyContinue';\
$all = @(Get-PnpDevice -Class Bluetooth);\
$radio = @($all | Where-Object { $_.InstanceId -like 'USB\\*' -or $_.InstanceId -like 'BTH\\MS_BTHBRB*' -or $_.FriendlyName -match 'Radio|Adapter' });\
$dev = @($all | Where-Object { $_.FriendlyName -and $_.InstanceId -notlike 'BTH\\MS_*' -and $_.FriendlyName -notmatch 'Radio|Adapter|Enumerator|Protocol|Service|Transport|Microsoft' } | Select-Object @{n='name';e={$_.FriendlyName}}, @{n='ok';e={$_.Status -eq 'OK'}}, @{n='present';e={[bool]$_.Present}});\
@{ radio = ($radio.Count -gt 0); devices = $dev } | ConvertTo-Json -Compress -Depth 4";

/// { devices: [{name, ok, present}], radio: bool, error: "no-powershell"|null }
/// Connected devices come first, then the paired ones that are out of range or switched off.
pub fn list() -> Value {
    let out = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", SCRIPT])
        .output();
    let Ok(out) = out else {
        return json!({ "devices": [], "radio": false, "error": "no-powershell" });
    };
    let text = String::from_utf8_lossy(&out.stdout);
    let Ok(parsed) = serde_json::from_str::<Value>(text.trim()) else {
        return json!({ "devices": [], "radio": false, "error": "no-powershell" });
    };
    let radio = parsed["radio"].as_bool().unwrap_or(false);
    let mut devices: Vec<Value> = parsed["devices"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter(|d| d["name"].as_str().map(|n| !n.trim().is_empty()).unwrap_or(false))
        .collect();
    let connected = |d: &Value| d["present"].as_bool().unwrap_or(false) && d["ok"].as_bool().unwrap_or(false);
    devices.sort_by_key(|d| !connected(d));
    json!({ "devices": devices, "radio": radio || !devices.is_empty(), "error": Value::Null })
}
