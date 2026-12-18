//! (3.3.48) A network diagnostic the Settings page can show as text: two plain GETs, one to a host
//! that certainly answers from any PC and one to the accounts service, each timed and each with the
//! exact failure. It exists because "no answer" told us nothing for two builds.
use serde_json::{json, Value};
use std::time::Instant;

pub fn run() -> Value {
    let mut out = String::new();
    out.push_str(&format!("Finish Island {}\n", env!("CARGO_PKG_VERSION")));
    out.push_str(&format!("host: {}\n", std::env::var("COMPUTERNAME").unwrap_or_else(|_| "?".into())));
    let probes = [
        ("github.com", "https://github.com/"),
        ("service /api/themes", "https://finish-island-accounts.finish-island.workers.dev/api/themes"),
    ];
    for (label, url) in probes {
        let t0 = Instant::now();
        match nova_core::http::request("GET", url, "content-type: application/json\r\n", None, 8000) {
            Ok(r) => out.push_str(&format!("{label}: HTTP {} in {} ms\n", r.status, t0.elapsed().as_millis())),
            Err(e) => out.push_str(&format!("{label}: FAILED in {} ms - {e}\n", t0.elapsed().as_millis())),
        }
    }
    out.push_str(&format!("proxy: {}\n", proxy_hint()));
    nova_core::log::info(&format!("diag: {}", out.replace('\n', " | ")));
    json!({ "text": out })
}

/// What Windows says the proxy is, in one line - a system proxy is the most likely reason the app
/// and the browser disagree.
fn proxy_hint() -> String {
    let out = std::process::Command::new("reg")
        .args(["query", r"HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings", "/v", "ProxyEnable"])
        .output();
    let enabled = match out {
        Ok(o) => String::from_utf8_lossy(&o.stdout).contains("0x1"),
        Err(_) => false,
    };
    if !enabled {
        return "system proxy off".into();
    }
    let server = std::process::Command::new("reg")
        .args(["query", r"HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings", "/v", "ProxyServer"])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default();
    let s = server.split("ProxyServer").nth(1).unwrap_or("").trim().to_string();
    format!("system proxy ON {s}")
}
