//! (3.3.26) Finish Island accounts.
//!
//! One call into the service that owns accounts and plans (a Cloudflare Worker): the page says which
//! path and body, this does the request, and the answer comes back whole - status and JSON. Nothing
//! here decides what a plan allows: the service does, on every request, so a tampered app cannot
//! grant itself anything.
use serde_json::{json, Value};

/// The service the app talks to. The first host is the one the service was deployed on; the rest are
/// tried in order when it cannot be reached, because a single host is a single point of failure on
/// networks that block or poison a name (some Egyptian ISPs do this to *.workers.dev).
pub const BASE: &str = "https://finish-island-accounts.finish-island.workers.dev";
/// (3.3.46) spare hosts, tried after BASE. Filled when a second address exists for the same service.
pub const SPARE: &[&str] = &[];
/// The longest answer worth reading (the biggest is a premium theme's css).
const MAX: usize = 64 * 1024;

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
    let url = format!("{base}{path}");
    let mut last = String::from("fetch failed");
    for timeout in [8000, 15000] {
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

/// The same call, with the user's own base address first when the setting holds one.
pub fn call_via(override_base: &str, path: &str, body: Option<Value>, token: &str) -> Value {
    if !path.starts_with("/api/") || path.len() > 120 || path.contains("://") {
        return json!({ "status": 0, "error": "bad path" });
    }
    let mut headers = String::from("content-type: application/json\r\n");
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
                if r.body.len() > MAX {
                    return json!({ "status": r.status, "error": "answer too big", "host": host });
                }
                let parsed = serde_json::from_slice::<Value>(&r.body).unwrap_or(Value::Null);
                if r.content_type.starts_with("text/css") {
                    return json!({ "status": r.status, "css": r.text(), "host": host });
                }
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
