//! Nearby Bluetooth devices (3.3.23): a short, user-started scan for devices that are discoverable
//! right now, so the drawer can tell "available to add" apart from "paired" and "connected".
//!
//! Windows' supported way to do this is a DeviceWatcher over the unpaired Bluetooth selector: the
//! watcher is what makes the radio scan, and the results are exactly the devices Windows' own
//! "Add device" dialog would offer. Enumeration needs no capability; this build never pairs,
//! connects or disconnects - that stays in Windows.
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use windows::Devices::Bluetooth::BluetoothDevice;
use windows::Devices::Enumeration::{DeviceInformation, DeviceWatcher};
use windows::Foundation::TypedEventHandler;
use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};

/// A scan runs for this long unless the caller asks for less. Long enough for most devices to
/// answer, short enough not to leave the radio scanning in the background.
pub const DEFAULT_SECONDS: u64 = 15;
pub const MAX_SECONDS: u64 = 30;

/// { devices: [name], seconds, error } - names only: the list says what is around, not what to pair.
pub fn scan(seconds: u64) -> Value {
    let seconds = seconds.clamp(3, MAX_SECONDS);
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
    let selector = match BluetoothDevice::GetDeviceSelectorFromPairingState(false) {
        Ok(s) => s,
        Err(e) => return json!({ "devices": [], "seconds": seconds, "error": e.to_string() }),
    };
    let watcher: DeviceWatcher = match DeviceInformation::CreateWatcherAqsFilter(&selector) {
        Ok(w) => w,
        Err(e) => return json!({ "devices": [], "seconds": seconds, "error": e.to_string() }),
    };

    let found: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let sink = found.clone();
    let added = TypedEventHandler::<DeviceWatcher, DeviceInformation>::new(move |_, info| {
        if let Some(info) = info.as_ref() {
            if let Ok(name) = info.Name() {
                let name = name.to_string();
                let name = name.trim().to_string();
                if !name.is_empty() {
                    if let Ok(mut v) = sink.lock() {
                        if !v.contains(&name) {
                            v.push(name);
                        }
                    }
                }
            }
        }
        Ok(())
    });
    if watcher.Added(&added).is_err() {
        return json!({ "devices": [], "seconds": seconds, "error": "handler" });
    }
    if let Err(e) = watcher.Start() {
        return json!({ "devices": [], "seconds": seconds, "error": e.to_string() });
    }
    std::thread::sleep(std::time::Duration::from_secs(seconds));
    let _ = watcher.Stop();

    let devices = found.lock().map(|v| v.clone()).unwrap_or_default();
    json!({ "devices": devices, "seconds": seconds, "error": Value::Null })
}
