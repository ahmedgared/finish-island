//! (3.3.51) Windows notifications, mirrored: read them with the documented UserNotificationListener
//! (the user grants access once), and offer only what Windows really exposes - open the app that
//! owns a notification, dismiss it, or clear it. An inline reply needs a text box the notification
//! API does not hand to another app, so there is no reply box: opening the app is the honest action.
use serde_json::{json, Value};
use windows::{
    core::{HSTRING, Result as WResult},
    UI::Notifications::Management::{UserNotificationListener, UserNotificationListenerAccessStatus},
    UI::Notifications::{KnownNotificationBindings, NotificationKinds},
};

fn listener() -> WResult<UserNotificationListener> {
    UserNotificationListener::Current()
}

/// Has the user allowed this app to read notifications? Requests it the first time.
pub fn access(ask: bool) -> Value {
    let go = || -> WResult<String> {
        let l = listener()?;
        let mut status = l.GetAccessStatus()?;
        if ask && status == UserNotificationListenerAccessStatus::Unspecified {
            status = l.RequestAccessAsync()?.get()?;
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
    let Ok(kind) = NotificationKinds::Toast else { return out };
    let Ok(list) = l.GetNotificationsAsync(kind).and_then(|op| op.get()) else { return out };
    for n in list {
        let Ok(notif) = n.UserNotification() else { continue };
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
        let created = notif.CreationTime().map(|d| d.unix_timestamp()).unwrap_or(0);
        // a reply action exists on the notification, but Windows gives no way to fill its text box
        let has_actions = notif.Notification().ok().and_then(|t| t.Actions().ok()).map(|a| a.Size().unwrap_or(0)).unwrap_or(0) > 0;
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

pub fn dismiss(id: u32) -> bool {
    let Ok(l) = listener() else { return false };
    l.DismissNotification(id).is_ok()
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
