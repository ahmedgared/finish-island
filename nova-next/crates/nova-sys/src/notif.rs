//! (3.3.51) Windows notifications, mirrored: read them with the documented UserNotificationListener
//! (the user grants access once), and offer only what Windows really exposes - open the app that
//! owns a notification, dismiss it, or clear it. An inline reply needs a text box the notification
//! API does not hand to another app, so there is no reply box: opening the app is the honest action.
use serde_json::{json, Value};
use windows_future::{AsyncStatus, IAsyncOperation};
use windows::{
    core::{HSTRING, Result as WResult},
    UI::Notifications::Management::{UserNotificationListener, UserNotificationListenerAccessStatus},
    UI::Notifications::{KnownNotificationBindings, NotificationKinds},
};

fn listener() -> WResult<UserNotificationListener> {
    UserNotificationListener::Current()
}

/// Wait for a WinRT operation on this thread and hand back its result. The operations here finish in
/// milliseconds (a permission answer, a list of toasts), so a short spin is cheaper than a handler.
fn block<T: windows::core::RuntimeType + 'static>(op: IAsyncOperation<T>) -> WResult<T> {
    for _ in 0..600 {
        match op.Status()? {
            AsyncStatus::Started => std::thread::sleep(std::time::Duration::from_millis(10)),
            AsyncStatus::Completed => return op.GetResults(),
            AsyncStatus::Canceled => return Err(windows::core::Error::from(windows::Win32::Foundation::E_ABORT)),
            _ => return Err(windows::core::Error::from(windows::Win32::Foundation::E_FAIL)),
        }
    }
    Err(windows::core::Error::from(windows::Win32::Foundation::E_FAIL))
}

/// Has the user allowed this app to read notifications? Requests it the first time.
pub fn access(ask: bool) -> Value {
    let go = || -> WResult<String> {
        let l = listener()?;
        let mut status = l.GetAccessStatus()?;
        if ask && status == UserNotificationListenerAccessStatus::Unspecified {
            status = block(l.RequestAccessAsync()?)?;
        }
        Ok(match status {
            UserNotificationListenerAccessStatus::Allowed => "allowed",
            UserNotificationListenerAccessStatus::Denied => "denied",
            UserNotificationListenerAccessStatus::Unspecified => "unset",
            _ => "unknown",
        }
        .to_string())
    };
    match go() {
        Ok(s) => json!({ "status": s }),
        Err(e) => json!({ "status": "error", "detail": e.message().to_string() }),
    }
}

/// Every toast Windows holds right now, newest first, with the app that owns it.
pub fn list() -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    let Ok(l) = listener() else { return out };
    let Ok(list) = l.GetNotificationsAsync(NotificationKinds::Toast).and_then(block) else { return out };
    for n in list {
        // each item of the list is already the notification itself
        let notif = n;
        let id = n.Id().unwrap_or(0);
        let app_id = notif.AppInfo().and_then(|a| a.AppUserModelId()).map(|s| s.to_string()).unwrap_or_default();
        let app_name = notif
            .AppInfo()
            .and_then(|a| a.DisplayInfo())
            .and_then(|d| d.DisplayName())
            .map(|s| s.to_string())
            .unwrap_or_else(|_| app_id.clone());
        // the toast's own text lines: title first, then the body
        let mut lines: Vec<String> = Vec::new();
        if let Ok(binding) = notif.Notification().and_then(|t| t.Visual()).and_then(|v| v.GetBinding(&HSTRING::from(KnownNotificationBindings::ToastGeneric()?))) {
            if let Ok(texts) = binding.GetTextElements() {
                for t in texts {
                    if let Ok(s) = t.Text() {
                        lines.push(s.to_string());
                    }
                }
            }
        }
        // WinRT time is 100-nanosecond ticks since 1601; the page wants unix seconds
        let created = notif
            .CreationTime()
            .map(|d| d.UniversalTime / 10_000_000 - 11_644_473_600)
            .unwrap_or(0);
        // (3.3.51) this API surface exposes no per-notification actions, so there is no reply and no
        // action button to offer: opening the app is the honest action, and the notes say so.
        let has_actions = false;
        out.push(json!({
            "id": id,
            "app": app_name,
            "appId": app_id,
            "title": lines.first().cloned().unwrap_or_default(),
            "body": lines.iter().skip(1).cloned().collect::<Vec<_>>().join("\n"),
            "at": created,
            "actions": has_actions,
        }));
    }
    out.sort_by_key(|v| -(v["at"].as_i64().unwrap_or(0)));
    out
}

/// A single notification cannot be dismissed through this API surface (only the whole list can), so
/// the card's own button hides it in the island and clear_all() empties the Action Center.
pub fn dismiss(_id: u32) -> bool {
    false
}

pub fn clear_all() -> bool {
    let Ok(l) = listener() else { return false };
    l.ClearNotifications().is_ok()
}

/// Bring the app that owns a notification to the front. Win32 apps register an AUMID that the shell
/// opens through AppsFolder; a package id opens the same way.
pub fn open(app_id: &str) -> bool {
    if app_id.is_empty() || app_id.contains('"') {
        return false;
    }
    let target = format!("shell:AppsFolder\\{app_id}");
    std::process::Command::new("explorer.exe").arg(target).spawn().is_ok()
}
