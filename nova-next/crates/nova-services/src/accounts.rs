//! (3.3.26) Finish Island accounts.
//!
//! One call into the service that owns accounts and plans (a Cloudflare Worker): the page says which
//! path and body, this does the request, and the answer comes back whole - status and JSON. Nothing
//! here decides what a plan allows: the service does, on every request, so a tampered app cannot
//! grant itself anything.
use serde_json::{json, Value};

/// The service the app talks to. One host, https only.
pub const BASE: &str = "https://finish-island-accounts.finish-island.workers.dev";
/// The longest answer worth reading (the biggest is a premium theme's css).
const MAX: usize = 64 * 1024;

pub fn call(path: &str, body: Option<Value>, token: &str) -> Value {
    if !path.starts_with("/api/") || path.len() > 120 || path.contains("://") {
        return json!({ "status": 0, "error": "bad path" });
    }
    let mut headers = String::from("content-type: application/json\r\n");
    if !token.is_empty() && token.len() <= 200 && token.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        headers.push_str(&format!("cookie: sid={token}\r\n"));
    }
    let payload = body.map(|b| b.to_string().into_bytes());
    let method = if payload.is_some() { "POST" } else { "GET" };
    match nova_core::http::request(method, &format!("{BASE}{path}"), &headers, payload.as_deref(), 20000) {
        Ok(r) => {
            if r.body.len() > MAX {
                return json!({ "status": r.status, "error": "answer too big" });
            }
            let parsed = serde_json::from_slice::<Value>(&r.body).unwrap_or(Value::Null);
            if r.content_type.starts_with("text/css") {
                return json!({ "status": r.status, "css": r.text() });
            }
            json!({ "status": r.status, "body": parsed })
        }
        Err(e) => json!({ "status": 0, "error": e }),
    }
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
