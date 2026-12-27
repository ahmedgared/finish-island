//! HTTP through Windows' own WinHTTP (nothing bundled). A timeout per request, TLS 1.2+, the
//! system's own proxy settings, redirects followed. Blocking: call it from a worker thread.
use windows::{
    core::{HSTRING, PCWSTR},
    Win32::Networking::WinHttp::*,
};

pub struct Response {
    pub status: u16,
    pub body: Vec<u8>,
    pub content_type: String,
    /// the server's Content-Length for this answer, 0 when it did not say. The updater compares it
    /// with what actually arrived, so a transfer that stopped early is named as that.
    pub content_length: usize,
}

impl Response {
    pub fn ok(&self) -> bool {
        (200..300).contains(&self.status)
    }
    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }
}

/// (3.3.47) What a WinHTTP failure actually was, in words and in the raw code, so a screenshot of
/// the app names the cause instead of "network unavailable".
fn win_err(e: &windows::core::Error) -> String {
    let code = e.code().0 as u32;
    let low = code & 0xffff;
    let tag = match low {
        12007 => "name not resolved (DNS)",
        12006 => "proxy needs a sign-in",
        12029 | 12030 => "cannot connect",
        12002 => "timeout",
        12019 => "server closed the connection",
        12175 | 12157 => "TLS handshake failed",
        12005 => "address not valid",
        12037 => "certificate is out of date",
        _ => "",
    };
    if tag.is_empty() {
        format!("winhttp {code:#x}")
    } else {
        format!("{tag}, winhttp {code:#x}")
    }
}

struct Handle(*mut core::ffi::c_void);
impl Drop for Handle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                let _ = WinHttpCloseHandle(self.0);
            }
        }
    }
}

/// GET (or POST with `body`) `url`; `headers` as "Name: value\r\n" lines. Err("timeout") on a timeout.
pub fn request(method: &str, url: &str, headers: &str, body: Option<&[u8]>, timeout_ms: i32) -> Result<Response, String> {
    request_progress(method, url, headers, body, timeout_ms, &mut |_, _| true)
}

/// request() reporting progress: `on_data(received, content_length or 0)`; return false to stop
/// (the request then fails with "too big").
pub fn request_progress(method: &str, url: &str, headers: &str, body: Option<&[u8]>, timeout_ms: i32, on_data: &mut dyn FnMut(usize, usize) -> bool) -> Result<Response, String> {
    let wurl: Vec<u16> = url.encode_utf16().chain([0]).collect();
    let mut host = vec![0u16; 256];
    let mut path = vec![0u16; 4096];
    let mut parts = URL_COMPONENTS {
        dwStructSize: std::mem::size_of::<URL_COMPONENTS>() as u32,
        lpszHostName: windows::core::PWSTR(host.as_mut_ptr()),
        dwHostNameLength: host.len() as u32,
        lpszUrlPath: windows::core::PWSTR(path.as_mut_ptr()),
        dwUrlPathLength: path.len() as u32,
        ..Default::default()
    };
    let mut extra = vec![0u16; 4096];
    parts.lpszExtraInfo = windows::core::PWSTR(extra.as_mut_ptr());
    parts.dwExtraInfoLength = extra.len() as u32;
    unsafe {
        WinHttpCrackUrl(&wurl[..wurl.len() - 1], 0, &mut parts).map_err(|_| "bad URL".to_string())?;
        let secure = parts.nScheme == WINHTTP_INTERNET_SCHEME_HTTPS;
        let host_s = String::from_utf16_lossy(&host[..parts.dwHostNameLength as usize]);
        let target = format!("{}{}", String::from_utf16_lossy(&path[..parts.dwUrlPathLength as usize]), String::from_utf16_lossy(&extra[..parts.dwExtraInfoLength as usize]));
        // (3.3.47) the browser's proxy is the user's proxy: ask Windows for the same configuration
        // (automatic, then PAC/WPAD) before falling back to WinHTTP's own static settings and then to
        // a direct connection. Before this the app used only WinHTTP's static proxy, which ignores a
        // system proxy or a VPN in TUN mode - a browser reached the service while the app did not.
        let mut session = Handle(std::ptr::null_mut());
        for kind in [WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_ACCESS_TYPE_DEFAULT_PROXY, WINHTTP_ACCESS_TYPE_NO_PROXY] {
            session = Handle(WinHttpOpen(&HSTRING::from("Nova Island"), kind, PCWSTR::null(), PCWSTR::null(), 0));
            if !session.0.is_null() {
                break;
            }
        }
        if session.0.is_null() {
            return Err("network unavailable (winhttp open failed)".into());
        }
        // (3.3.25) TLS 1.2 (and 1.3 where Windows has it) asked for explicitly: an older Windows,
        // or one whose TLS defaults were hardened down, otherwise negotiates nothing github.com
        // will accept, and the request fails as if the network were down.
        let mut protos: u32 = WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_2 | WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_3;
        if WinHttpSetOption(Some(session.0 as *const _), WINHTTP_OPTION_SECURE_PROTOCOLS, Some(&protos.to_ne_bytes())).is_err() {
            protos = WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_2;
            let _ = WinHttpSetOption(Some(session.0 as *const _), WINHTTP_OPTION_SECURE_PROTOCOLS, Some(&protos.to_ne_bytes()));
        }
        let _ = WinHttpSetTimeouts(session.0, timeout_ms, timeout_ms, timeout_ms, timeout_ms);
        let conn = Handle(WinHttpConnect(session.0, &HSTRING::from(host_s.clone()), parts.nPort, 0));
        if conn.0.is_null() {
            let code = windows::Win32::Foundation::GetLastError().0;
            return Err(format!("cannot connect to {host_s} (winhttp {code:#x})"));
        }
        let req = Handle(WinHttpOpenRequest(conn.0, &HSTRING::from(method), &HSTRING::from(target), PCWSTR::null(), PCWSTR::null(), std::ptr::null(), if secure { WINHTTP_FLAG_SECURE } else { WINHTTP_OPEN_REQUEST_FLAGS(0) }));
        if req.0.is_null() {
            return Err("fetch failed".into());
        }
        // (3.3.25) a redirect is asked for, not assumed: github.com answers a release download with
        // two 302s, so a build where they are not followed sees only the 302 and no file.
        let policy: u32 = WINHTTP_OPTION_REDIRECT_POLICY_ALWAYS;
        let _ = WinHttpSetOption(Some(req.0 as *const _), WINHTTP_OPTION_REDIRECT_POLICY, Some(&policy.to_ne_bytes()));
        let h: Vec<u16> = headers.encode_utf16().collect();
        let sent = WinHttpSendRequest(req.0, if h.is_empty() { None } else { Some(&h) }, body.map(|b| b.as_ptr() as *const _), body.map_or(0, |b| b.len() as u32), body.map_or(0, |b| b.len() as u32), 0);
        let timeout = |e: windows::core::Error| if e.code().0 as u32 & 0xffff == ERROR_WINHTTP_TIMEOUT { format!("timeout after {}ms", timeout_ms) } else { win_err(&e) };
        sent.map_err(timeout)?;
        WinHttpReceiveResponse(req.0, std::ptr::null_mut()).map_err(timeout)?;
        let mut status = 0u32;
        let mut size = 4u32;
        WinHttpQueryHeaders(req.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, PCWSTR::null(), Some(&mut status as *mut u32 as *mut _), &mut size, std::ptr::null_mut()).map_err(|_| "fetch failed".to_string())?;
        let mut ct = [0u16; 256];
        let mut ct_size = (ct.len() * 2) as u32;
        let content_type = if WinHttpQueryHeaders(req.0, WINHTTP_QUERY_CONTENT_TYPE, PCWSTR::null(), Some(ct.as_mut_ptr() as *mut _), &mut ct_size, std::ptr::null_mut()).is_ok() {
            String::from_utf16_lossy(&ct[..ct_size as usize / 2])
        } else {
            String::new()
        };
        let mut len = 0u32;
        let mut len_size = 4u32;
        let total = if WinHttpQueryHeaders(req.0, WINHTTP_QUERY_CONTENT_LENGTH | WINHTTP_QUERY_FLAG_NUMBER, PCWSTR::null(), Some(&mut len as *mut u32 as *mut _), &mut len_size, std::ptr::null_mut()).is_ok() { len as usize } else { 0 };
        let mut body = Vec::new();
        loop {
            let mut avail = 0u32;
            WinHttpQueryDataAvailable(req.0, &mut avail).map_err(timeout)?;
            if avail == 0 {
                break;
            }
            let start = body.len();
            body.resize(start + avail as usize, 0);
            let mut read = 0u32;
            WinHttpReadData(req.0, body[start..].as_mut_ptr() as *mut _, avail, &mut read).map_err(timeout)?;
            body.truncate(start + read as usize);
            if read == 0 {
                break;
            }
            if !on_data(body.len(), total) {
                return Err("too big".into());
            }
        }
        Ok(Response { status: status as u16, body, content_type, content_length: total })
    }
}

/// (3.6.9) The address a URL really ends at, after its redirects, read from the request before any
/// body is fetched. A live radio stream never ends, so this stops at the headers: it is how the app
/// learns that a station's https address is answered by a plain-http edge host, which the page is
/// not allowed to load. None when the URL could not be reached at all.
pub fn final_url(url: &str, timeout_ms: i32) -> Option<String> {
    let wurl: Vec<u16> = url.encode_utf16().chain([0]).collect();
    let mut host = vec![0u16; 256];
    let mut path = vec![0u16; 4096];
    let mut parts = URL_COMPONENTS {
        dwStructSize: std::mem::size_of::<URL_COMPONENTS>() as u32,
        lpszHostName: windows::core::PWSTR(host.as_mut_ptr()),
        dwHostNameLength: host.len() as u32,
        lpszUrlPath: windows::core::PWSTR(path.as_mut_ptr()),
        dwUrlPathLength: path.len() as u32,
        ..Default::default()
    };
    let mut extra = vec![0u16; 4096];
    parts.lpszExtraInfo = windows::core::PWSTR(extra.as_mut_ptr());
    parts.dwExtraInfoLength = extra.len() as u32;
    unsafe {
        WinHttpCrackUrl(&wurl[..wurl.len() - 1], 0, &mut parts).ok()?;
        let secure = parts.nScheme == WINHTTP_INTERNET_SCHEME_HTTPS;
        let host_s = String::from_utf16_lossy(&host[..parts.dwHostNameLength as usize]);
        let target = format!("{}{}", String::from_utf16_lossy(&path[..parts.dwUrlPathLength as usize]), String::from_utf16_lossy(&extra[..parts.dwExtraInfoLength as usize]));
        let mut session = Handle(std::ptr::null_mut());
        for kind in [WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_ACCESS_TYPE_DEFAULT_PROXY, WINHTTP_ACCESS_TYPE_NO_PROXY] {
            session = Handle(WinHttpOpen(&HSTRING::from("Nova Island"), kind, PCWSTR::null(), PCWSTR::null(), 0));
            if !session.0.is_null() {
                break;
            }
        }
        if session.0.is_null() {
            return None;
        }
        let mut protos: u32 = WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_2 | WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_3;
        if WinHttpSetOption(Some(session.0 as *const _), WINHTTP_OPTION_SECURE_PROTOCOLS, Some(&protos.to_ne_bytes())).is_err() {
            protos = WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_2;
            let _ = WinHttpSetOption(Some(session.0 as *const _), WINHTTP_OPTION_SECURE_PROTOCOLS, Some(&protos.to_ne_bytes()));
        }
        let _ = WinHttpSetTimeouts(session.0, timeout_ms, timeout_ms, timeout_ms, timeout_ms);
        let conn = Handle(WinHttpConnect(session.0, &HSTRING::from(host_s), parts.nPort, 0));
        if conn.0.is_null() {
            return None;
        }
        let req = Handle(WinHttpOpenRequest(conn.0, &HSTRING::from("GET"), &HSTRING::from(target), PCWSTR::null(), PCWSTR::null(), std::ptr::null(), if secure { WINHTTP_FLAG_SECURE } else { WINHTTP_OPEN_REQUEST_FLAGS(0) }));
        if req.0.is_null() {
            return None;
        }
        let policy: u32 = WINHTTP_OPTION_REDIRECT_POLICY_ALWAYS;
        let _ = WinHttpSetOption(Some(req.0 as *const _), WINHTTP_OPTION_REDIRECT_POLICY, Some(&policy.to_ne_bytes()));
        // a stream player's own user agent, so a station answers with audio and not with a page
        let h: Vec<u16> = "User-Agent: Nova Island\r\nIcy-MetaData: 0\r\n".encode_utf16().collect();
        if WinHttpSendRequest(req.0, Some(&h), None, 0, 0, 0).is_err() {
            return None;
        }
        if WinHttpReceiveResponse(req.0, std::ptr::null_mut()).is_err() {
            return None;
        }
        // the URL this request ended at, after every redirect it was given
        let mut buf = vec![0u16; 8192];
        let mut size = (buf.len() * 2) as u32;
        if WinHttpQueryOption(req.0, WINHTTP_OPTION_URL, Some(buf.as_mut_ptr() as *mut _), &mut size).is_err() {
            return None;
        }
        let n = (size as usize / 2).saturating_sub(1).min(buf.len());
        let out = String::from_utf16_lossy(&buf[..n]).trim().to_string();
        if out.is_empty() {
            None
        } else {
            Some(out)
        }
    }
}

/// (3.6.11) One GET with redirects NOT followed: the status it answered with and its `Location`,
/// if it sent one. The address is read from the answer itself instead of from the request handle,
/// so a redirect is seen the same way on every Windows build. Only the headers are read: a live
/// station never stops sending.
fn peek(url: &str, timeout_ms: i32) -> Option<(u16, Option<String>)> {
    let wurl: Vec<u16> = url.encode_utf16().chain([0]).collect();
    let mut host = vec![0u16; 256];
    let mut path = vec![0u16; 4096];
    let mut parts = URL_COMPONENTS {
        dwStructSize: std::mem::size_of::<URL_COMPONENTS>() as u32,
        lpszHostName: windows::core::PWSTR(host.as_mut_ptr()),
        dwHostNameLength: host.len() as u32,
        lpszUrlPath: windows::core::PWSTR(path.as_mut_ptr()),
        dwUrlPathLength: path.len() as u32,
        ..Default::default()
    };
    let mut extra = vec![0u16; 4096];
    parts.lpszExtraInfo = windows::core::PWSTR(extra.as_mut_ptr());
    parts.dwExtraInfoLength = extra.len() as u32;
    unsafe {
        WinHttpCrackUrl(&wurl[..wurl.len() - 1], 0, &mut parts).ok()?;
        let secure = parts.nScheme == WINHTTP_INTERNET_SCHEME_HTTPS;
        let host_s = String::from_utf16_lossy(&host[..parts.dwHostNameLength as usize]);
        let target = format!("{}{}", String::from_utf16_lossy(&path[..parts.dwUrlPathLength as usize]), String::from_utf16_lossy(&extra[..parts.dwExtraInfoLength as usize]));
        let mut session = Handle(std::ptr::null_mut());
        for kind in [WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_ACCESS_TYPE_DEFAULT_PROXY, WINHTTP_ACCESS_TYPE_NO_PROXY] {
            session = Handle(WinHttpOpen(&HSTRING::from("Nova Island"), kind, PCWSTR::null(), PCWSTR::null(), 0));
            if !session.0.is_null() {
                break;
            }
        }
        if session.0.is_null() {
            return None;
        }
        let mut protos: u32 = WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_2 | WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_3;
        if WinHttpSetOption(Some(session.0 as *const _), WINHTTP_OPTION_SECURE_PROTOCOLS, Some(&protos.to_ne_bytes())).is_err() {
            protos = WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_2;
            let _ = WinHttpSetOption(Some(session.0 as *const _), WINHTTP_OPTION_SECURE_PROTOCOLS, Some(&protos.to_ne_bytes()));
        }
        let _ = WinHttpSetTimeouts(session.0, timeout_ms, timeout_ms, timeout_ms, timeout_ms);
        let conn = Handle(WinHttpConnect(session.0, &HSTRING::from(host_s), parts.nPort, 0));
        if conn.0.is_null() {
            return None;
        }
        let req = Handle(WinHttpOpenRequest(conn.0, &HSTRING::from("GET"), &HSTRING::from(target), PCWSTR::null(), PCWSTR::null(), std::ptr::null(), if secure { WINHTTP_FLAG_SECURE } else { WINHTTP_OPEN_REQUEST_FLAGS(0) }));
        if req.0.is_null() {
            return None;
        }
        let policy: u32 = WINHTTP_OPTION_REDIRECT_POLICY_NEVER;
        let _ = WinHttpSetOption(Some(req.0 as *const _), WINHTTP_OPTION_REDIRECT_POLICY, Some(&policy.to_ne_bytes()));
        let h: Vec<u16> = "User-Agent: Nova Island\r\nIcy-MetaData: 0\r\n".encode_utf16().collect();
        if WinHttpSendRequest(req.0, Some(&h), None, 0, 0, 0).is_err() {
            return None;
        }
        if WinHttpReceiveResponse(req.0, std::ptr::null_mut()).is_err() {
            return None;
        }
        let mut status = 0u32;
        let mut size = 4u32;
        if WinHttpQueryHeaders(req.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, PCWSTR::null(), Some(&mut status as *mut u32 as *mut _), &mut size, std::ptr::null_mut()).is_err() {
            return None;
        }
        let mut buf = vec![0u16; 4096];
        let mut len = (buf.len() * 2) as u32;
        let location = if WinHttpQueryHeaders(req.0, WINHTTP_QUERY_LOCATION, PCWSTR::null(), Some(buf.as_mut_ptr() as *mut _), &mut len, std::ptr::null_mut()).is_ok() {
            let n = (len as usize / 2).saturating_sub(1).min(buf.len());
            let s = String::from_utf16_lossy(&buf[..n]).trim().to_string();
            (!s.is_empty()).then_some(s)
        } else {
            None
        };
        Some((status as u16, location))
    }
}

/// "https://a/b" + "/c" -> "https://a/c"; "//h/c" keeps the scheme; an absolute address is its own.
fn join_url(base: &str, loc: &str) -> String {
    if loc.starts_with("http://") || loc.starts_with("https://") {
        return loc.to_string();
    }
    let (scheme, rest) = base.split_once("://").unwrap_or(("https", base));
    if let Some(r) = loc.strip_prefix("//") {
        return format!("{scheme}://{r}");
    }
    let host = rest.split('/').next().unwrap_or("");
    if loc.starts_with('/') {
        return format!("{scheme}://{host}{loc}");
    }
    let dir = rest.rsplit_once('/').map_or("", |(d, _)| d);
    format!("{scheme}://{dir}/{loc}")
}

/// (3.6.11) The address `url` ends at, hop by hop, each step read from that answer's own `Location`
/// header. A live station redirects from its https name to a plain-http edge host and never ends,
/// so only headers are read and the walk stops after six hops. None when the first address could
/// not be reached at all.
pub fn redirect_to(url: &str, timeout_ms: i32) -> Option<String> {
    let mut at = url.trim().to_string();
    for _ in 0..6 {
        let (status, location) = peek(&at, timeout_ms)?;
        if !(300..400).contains(&status) {
            return Some(at);
        }
        let Some(loc) = location else { return Some(at) };
        at = join_url(&at, &loc);
    }
    Some(at)
}

pub fn get(url: &str, timeout_ms: i32) -> Result<Response, String> {
    request("GET", url, "", None, timeout_ms)
}

/// getJson() in system.js: JSON from a URL, or an error for a non-OK answer or a page that isn't JSON.
pub fn get_json(url: &str, timeout_ms: i32) -> Result<serde_json::Value, String> {
    let r = get(url, timeout_ms)?;
    if !r.ok() {
        return Err(format!("HTTP {}", r.status));
    }
    serde_json::from_slice(&r.body).map_err(|_| "not JSON".to_string())
}

/// encodeURIComponent
pub fn encode_component(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// (3.6.17) One GET whose body is handed over chunk by chunk as it arrives, for a live radio
/// stream that never ends: `on_headers(status, content_type)` once, then `on_chunk(bytes)` until
/// the stream stops or a callback returns false (the listener went away). Redirects are followed,
/// including https answered by a plain-http edge, because this side of the app may load either.
/// Returns the bytes delivered. Blocking: call it from a worker thread.
pub fn stream(
    url: &str,
    on_headers: &mut dyn FnMut(u16, &str) -> bool,
    on_chunk: &mut dyn FnMut(&[u8]) -> bool,
) -> Result<u64, String> {
    let wurl: Vec<u16> = url.encode_utf16().chain([0]).collect();
    let mut host = vec![0u16; 256];
    let mut path = vec![0u16; 4096];
    let mut parts = URL_COMPONENTS {
        dwStructSize: std::mem::size_of::<URL_COMPONENTS>() as u32,
        lpszHostName: windows::core::PWSTR(host.as_mut_ptr()),
        dwHostNameLength: host.len() as u32,
        lpszUrlPath: windows::core::PWSTR(path.as_mut_ptr()),
        dwUrlPathLength: path.len() as u32,
        ..Default::default()
    };
    let mut extra = vec![0u16; 4096];
    parts.lpszExtraInfo = windows::core::PWSTR(extra.as_mut_ptr());
    parts.dwExtraInfoLength = extra.len() as u32;
    unsafe {
        WinHttpCrackUrl(&wurl[..wurl.len() - 1], 0, &mut parts).map_err(|_| "bad URL".to_string())?;
        let secure = parts.nScheme == WINHTTP_INTERNET_SCHEME_HTTPS;
        let host_s = String::from_utf16_lossy(&host[..parts.dwHostNameLength as usize]);
        let target = format!("{}{}", String::from_utf16_lossy(&path[..parts.dwUrlPathLength as usize]), String::from_utf16_lossy(&extra[..parts.dwExtraInfoLength as usize]));
        let mut session = Handle(std::ptr::null_mut());
        for kind in [WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_ACCESS_TYPE_DEFAULT_PROXY, WINHTTP_ACCESS_TYPE_NO_PROXY] {
            session = Handle(WinHttpOpen(&HSTRING::from("Nova Island"), kind, PCWSTR::null(), PCWSTR::null(), 0));
            if !session.0.is_null() {
                break;
            }
        }
        if session.0.is_null() {
            return Err("network unavailable (winhttp open failed)".into());
        }
        let mut protos: u32 = WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_2 | WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_3;
        if WinHttpSetOption(Some(session.0 as *const _), WINHTTP_OPTION_SECURE_PROTOCOLS, Some(&protos.to_ne_bytes())).is_err() {
            protos = WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_2;
            let _ = WinHttpSetOption(Some(session.0 as *const _), WINHTTP_OPTION_SECURE_PROTOCOLS, Some(&protos.to_ne_bytes()));
        }
        // resolve/connect/send get 10s each; a live stream may go quiet, so a read never times out
        let _ = WinHttpSetTimeouts(session.0, 10000, 10000, 10000, -1);
        let conn = Handle(WinHttpConnect(session.0, &HSTRING::from(host_s.clone()), parts.nPort, 0));
        if conn.0.is_null() {
            let code = windows::Win32::Foundation::GetLastError().0;
            return Err(format!("cannot connect to {host_s} (winhttp {code:#x})"));
        }
        let req = Handle(WinHttpOpenRequest(conn.0, &HSTRING::from("GET"), &HSTRING::from(target), PCWSTR::null(), PCWSTR::null(), std::ptr::null(), if secure { WINHTTP_FLAG_SECURE } else { WINHTTP_OPEN_REQUEST_FLAGS(0) }));
        if req.0.is_null() {
            return Err("fetch failed".into());
        }
        let policy: u32 = WINHTTP_OPTION_REDIRECT_POLICY_ALWAYS;
        let _ = WinHttpSetOption(Some(req.0 as *const _), WINHTTP_OPTION_REDIRECT_POLICY, Some(&policy.to_ne_bytes()));
        let h: Vec<u16> = "User-Agent: Nova Island\r\nIcy-MetaData: 0\r\n".encode_utf16().collect();
        WinHttpSendRequest(req.0, Some(&h), None, 0, 0, 0).map_err(|e| win_err(&e))?;
        WinHttpReceiveResponse(req.0, std::ptr::null_mut()).map_err(|e| win_err(&e))?;
        let mut status = 0u32;
        let mut size = 4u32;
        WinHttpQueryHeaders(req.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, PCWSTR::null(), Some(&mut status as *mut u32 as *mut _), &mut size, std::ptr::null_mut()).map_err(|_| "fetch failed".to_string())?;
        let mut ct = [0u16; 256];
        let mut ct_size = (ct.len() * 2) as u32;
        let content_type = if WinHttpQueryHeaders(req.0, WINHTTP_QUERY_CONTENT_TYPE, PCWSTR::null(), Some(ct.as_mut_ptr() as *mut _), &mut ct_size, std::ptr::null_mut()).is_ok() {
            String::from_utf16_lossy(&ct[..ct_size as usize / 2])
        } else {
            String::new()
        };
        if !on_headers(status as u16, &content_type) {
            return Ok(0);
        }
        let mut sent = 0u64;
        let mut buf = vec![0u8; 32768];
        loop {
            let mut avail = 0u32;
            WinHttpQueryDataAvailable(req.0, &mut avail).map_err(|e| win_err(&e))?;
            if avail == 0 {
                break;
            }
            let want = (avail as usize).min(buf.len()) as u32;
            let mut read = 0u32;
            WinHttpReadData(req.0, buf.as_mut_ptr() as *mut _, want, &mut read).map_err(|e| win_err(&e))?;
            if read == 0 {
                break;
            }
            sent += read as u64;
            if !on_chunk(&buf[..read as usize]) {
                break;
            }
        }
        Ok(sent)
    }
}
