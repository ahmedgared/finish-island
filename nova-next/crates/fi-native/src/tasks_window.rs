//! The Tasks window (3.6.52): the FI tasks page (pages/tasks) in a WebView2 process of its
//! own, on the radio window's harness. The list lives in nova_services::tasks (tasks.json in
//! the data folder, everything the page sends checked there). Reminders are the island's to
//! fire, so this process does not start the service's reminder loop — it only edits the list,
//! and every change is written to disk before the page is told.
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
};

use nova_core::{features::Features, settings::Store};
use nova_services::{ctx::Ctx, tasks::Tasks};
use nova_web::Bridge;
use serde_json::{json, Value};
use windows::core::{w, PCWSTR};

use crate::radio_window::{queue, run_window, window_action, Spec, Win};

pub const CLASS: PCWSTR = w!("FinishIslandTasks");

pub fn run(island: isize, dir: PathBuf) -> Result<(), String> {
    let spec = Spec { class: CLASS, title: w!("Tasks"), page: "tasks/index.html", bridge: Bridge::Tasks, size: (980, 640), min: (700, 480) };
    let dir2 = dir.clone();
    run_window(spec, island, dir, move |later, hwnd| {
        let features = Features::load(Store::new(dir2.clone()));
        let lang = features.get().get("prefsLang").cloned().unwrap_or(json!("en"));
        let clock24 = features.bool("clock24");
        // every committed change comes back as the whole list ("tasks"), as the page expects
        let hwnd = hwnd.0 as isize;
        let emit: Arc<dyn Fn(&str, Value) + Send + Sync> = Arc::new(move |channel, data| {
            if channel == "tasks" {
                queue(&later, hwnd, "tasks", data);
            }
        });
        let ctx = Ctx { emit, dir: dir2, features: Arc::new(Mutex::new(features.get())) };
        let tasks = Tasks::new(ctx);
        Box::new(move |win: &mut Win, channel: &str, args: &[Value], _id: Option<u64>| {
            let arg = args.first().cloned().unwrap_or(Value::Null);
            let id_of = |v: &Value| v.as_str().filter(|s| (1..=40).contains(&s.len())).map(str::to_string);
            let v = match channel {
                "tasks-data" => json!({
                    "tasks": tasks.list(),
                    "tags": nova_services::tasks::TAGS,
                    "reminders": nova_services::tasks::REMINDERS,
                    "lang": lang.clone(),
                    "clock24": clock24,
                }),
                "tasks-add" => {
                    let v = tasks.add(&arg);
                    win.tell(0);
                    v
                }
                "tasks-update" => {
                    let done = id_of(&arg).is_some_and(|id| tasks.update(&id, args.get(1).unwrap_or(&Value::Null)));
                    win.tell(0);
                    json!(done)
                }
                "tasks-remove" => {
                    let done = id_of(&arg).is_some_and(|id| tasks.remove(&id));
                    win.tell(0);
                    json!(done)
                }
                "tasks-clear-done" => {
                    tasks.clear_done();
                    win.tell(0);
                    Value::Null
                }
                "tasks-window" => {
                    window_action(win.hwnd, arg.as_str());
                    Value::Null
                }
                _ => {
                    nova_core::log::warn(&format!("[tasks] unhandled channel {channel}"));
                    Value::Null
                }
            };
            Some(v)
        })
    })
}
