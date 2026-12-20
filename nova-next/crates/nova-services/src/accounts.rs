//! (3.3.26) Finish Island accounts.
//!
//! One call into the service that owns accounts and plans (a Cloudflare Worker): the page says which
//! path and body, this does the request, and the answer comes back whole - status and JSON. Nothing
//! here decides what a plan allows: the service does, on every request, so a tampered app cannot
//! grant itself anything.
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

/// The service the app talks to. The first host is the one the service was deployed on; the rest are
/// tried in order when it cannot be reached, because a single host is a single point of failure on
/// networks that block or poison a name (some Egyptian ISPs do this to *.workers.dev).
pub const BASE: &str = "https://finish-island-accounts.finish-island.workers.dev";
/// (3.3.46) spare hosts, tried after BASE. Filled when a second address exists for the same service.
pub const SPARE: &[&str] = &[];
/// The longest JSON answer worth reading. (3.3.90) It used to cover every answer, theme css
/// included, and the biggest answer the service gives is a premium theme's stylesheet: the CR7 pack
/// is 6.5 MB and even the shop's preview sheet is 73 KB, so both came back as "answer too big" and
/// the app painted nothing. A stylesheet now has its own, larger cap below.
const MAX: usize = 64 * 1024;
/// The longest stylesheet worth reading: the app's own theme ceiling (features.rs) is 10 MB, so a
/// pack that can be applied at all fits here.
pub const CSS_MAX: usize = 12 * 1024 * 1024;

/// (3.3.83) The machine's own id. Windows keeps MachineGuid in the registry for the life of the
/// install, so the value survives restarts, updates and a reinstall - which is what makes one
/// subscription one device. It is hashed here: the service never holds the raw id.
fn machine_guid() -> String {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        if let Ok(out) = std::process::Command::new("reg")
            .args(["query", r"HKLM\SOFTWARE\Microsoft\Cryptography", "/v", "MachineGuid"])
            .creation_flags(0x0800_0000) // CREATE_NO_WINDOW: no console window flashes up
            .output()
        {
            let text = String::from_utf8_lossy(&out.stdout);
            if let Some(line) = text.lines().find(|l| l.contains("MachineGuid")) {
                if let Some(v) = line.split_whitespace().last() {
                    let v = v.trim();
                    if v.len() >= 8 {
                        return v.to_string();
                    }
                }
            }
        }
    }
    // a machine without that key: the name and the user are still this machine tomorrow
    format!(
        "{}-{}-finish-island",
        std::env::var("COMPUTERNAME").unwrap_or_default(),
        std::env::var("USERNAME").unwrap_or_default()
    )
}

/// The id sent to the service with every call, computed once per run.
pub fn device_id() -> String {
    use std::sync::OnceLock;
    static ID: OnceLock<String> = OnceLock::new();
    ID.get_or_init(|| {
        let mut h = Sha256::new();
        h.update(b"finish-island-device-v1|");
        h.update(machine_guid().as_bytes());
        format!("{:x}", h.finalize())
    })
    .clone()
}

/// (3.3.84) The computer's own name, cleaned to letters, digits, dot, dash and underscore so a
/// header can never be broken by it. None when Windows has no name to give.
pub fn device_name() -> Option<String> {
    let raw = std::env::var("COMPUTERNAME")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| std::env::var("HOSTNAME").ok())?;
    let clean: String = raw
        .trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        .take(40)
        .collect();
    if clean.is_empty() { None } else { Some(clean) }
}

/// Every host worth trying, the user's own override first when there is one.
fn hosts(override_base: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let o = override_base.trim().trim_end_matches('/');
    if o.starts_with("https://") && !o.contains(' ') && o.len() < 120 {
        out.push(o.to_string());
    }
    for h in std::iter::once(&BASE).chain(SPARE.iter()) {
        let h = h.trim_end_matches('/').to_string();
        if !out.contains(&h) {
            out.push(h);
        }
    }
    out
}

/// One request against one host, with a second try on a network failure (a cold DNS lookup on a
/// bad line often fails once and then works).
fn one(base: &str, path: &str, headers: &str, payload: Option<&[u8]>, method: &str) -> Result<nova_core::http::Response, String> {
    one_with(base, path, headers, payload, method, [8000, 15000])
}

fn one_with(base: &str, path: &str, headers: &str, payload: Option<&[u8]>, method: &str, timeouts: [i32; 2]) -> Result<nova_core::http::Response, String> {
    let url = format!("{base}{path}");
    let mut last = String::from("fetch failed");
    for timeout in timeouts {
        match nova_core::http::request(method, &url, headers, payload, timeout) {
            Ok(r) => return Ok(r),
            Err(e) => last = e,
        }
    }
    Err(last)
}

pub fn call(path: &str, body: Option<Value>, token: &str) -> Value {
    call_via("", path, body, token)
}

/// (3.3.90) A theme stylesheet, fetched whole. Same hosts, same device headers and the same session
/// cookie as every other call, but with a stylesheet's cap and a longer timeout, because a pack
/// carries its artwork inside the css (the CR7 one is 6.5 MB).
pub fn css_via(override_base: &str, path: &str, token: &str) -> Value {
    if !path.starts_with("/api/theme-css") || path.len() > 120 || path.contains("://") {
        return json!({ "status": 0, "error": "bad path" });
    }
    let mut headers = String::from("content-type: application/json\r\n");
    headers.push_str(&format!("x-device: {}\r\n", device_id()));
    if let Some(n) = device_name() {
        headers.push_str(&format!("x-device-name: {n}\r\n"));
    }
    if !token.is_empty() && token.len() <= 200 && token.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        headers.push_str(&format!("cookie: sid={token}\r\n"));
    }
    let mut tried: Vec<Value> = Vec::new();
    for base in hosts(override_base) {
        let host = base.trim_start_matches("https://").to_string();
        match one_with(&base, path, &headers, None, "GET", [20000, 45000]) {
            Ok(r) => {
                if !r.content_type.starts_with("text/css") {
                    // a refusal is JSON: hand it back the way the page already understands
                    let parsed = serde_json::from_slice::<Value>(&r.body).unwrap_or(Value::Null);
                    return json!({ "status": r.status, "body": parsed, "host": host });
                }
                if r.body.len() > CSS_MAX {
                    return json!({ "status": r.status, "error": "answer too big", "host": host });
                }
                return json!({ "status": r.status, "css": r.text(), "host": host });
            }
            Err(e) => tried.push(json!({ "host": host, "error": e })),
        }
    }
    let detail = tried.iter().map(|t| format!("{}: {}", t["host"].as_str().unwrap_or("?"), t["error"].as_str().unwrap_or("?"))).collect::<Vec<_>>().join(" · ");
    json!({ "status": 0, "error": "unreachable", "detail": detail, "tried": tried })
}

/// The same call, with the user's own base address first when the setting holds one.
pub fn call_via(override_base: &str, path: &str, body: Option<Value>, token: &str) -> Value {
    if !path.starts_with("/api/") || path.len() > 120 || path.contains("://") {
        return json!({ "status": 0, "error": "bad path" });
    }
    let mut headers = String::from("content-type: application/json\r\n");
    // (3.3.83) which machine is asking: the service binds a subscription to the first one
    headers.push_str(&format!("x-device: {}\r\n", device_id()));
    // (3.3.84) and its name, so the owner can tell one PC from another in the panel. Never shown
    // in the app itself; it only travels with the call.
    if let Some(n) = device_name() {
        headers.push_str(&format!("x-device-name: {n}\r\n"));
    }
    if !token.is_empty() && token.len() <= 200 && token.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        headers.push_str(&format!("cookie: sid={token}\r\n"));
    }
    let payload = body.map(|b| b.to_string().into_bytes());
    let method = if payload.is_some() { "POST" } else { "GET" };
    let mut tried: Vec<Value> = Vec::new();
    for base in hosts(override_base) {
        let host = base.trim_start_matches("https://").to_string();
        match one(&base, path, &headers, payload.as_deref(), method) {
            Ok(r) => {
                // (3.3.90) a stylesheet is answered before the JSON cap is applied: the shop's
                // preview sheet is 73 KB, and the 64 KB cap turned it into "answer too big" - which
                // is why every premium card in the app looked the same as every other one.
                if r.content_type.starts_with("text/css") {
                    if r.body.len() > CSS_MAX {
                        return json!({ "status": r.status, "error": "answer too big", "host": host });
                    }
                    return json!({ "status": r.status, "css": r.text(), "host": host });
                }
                if r.body.len() > MAX {
                    return json!({ "status": r.status, "error": "answer too big", "host": host });
                }
                let parsed = serde_json::from_slice::<Value>(&r.body).unwrap_or(Value::Null);
                // (3.3.46) a 5xx from this host is worth trying on the next one
                if r.status >= 500 {
                    tried.push(json!({ "host": host, "error": format!("HTTP {}", r.status) }));
                    continue;
                }
                return json!({ "status": r.status, "body": parsed, "host": host });
            }
            Err(e) => tried.push(json!({ "host": host, "error": e })),
        }
    }
    // nothing answered: say which address failed and how, so the page can show it and he can read it
    let detail = tried.iter().map(|t| format!("{}: {}", t["host"].as_str().unwrap_or("?"), t["error"].as_str().unwrap_or("?"))).collect::<Vec<_>>().join(" · ");
    json!({ "status": 0, "error": "unreachable", "detail": detail, "tried": tried })
}

#[cfg(test)]
mod tests {
    use super::call;
    use serde_json::json;

    #[test]
    fn a_path_outside_the_service_is_refused() {
        assert_eq!(call("https://evil.example/api/x", None, "")["error"], json!("bad path"));
        assert_eq!(call("/etc/passwd", None, "")["error"], json!("bad path"));
    }
}
