//! Rust port of `diagnostics-classify.ts`: `parseUrl`, `classify`.
#![forbid(unsafe_code)]

use serde_json::{Map, Value};

fn prop_loose(v: &Value, name: &str) -> Value {
    match v {
        Value::Object(map) => map.get(name).cloned().unwrap_or_else(crate::js::undefined),
        Value::String(s) if name == "length" => Value::Number(s.encode_utf16().count().into()),
        _ => crate::js::undefined(),
    }
}

fn prop_strict(v: &Value, name: &str) -> Result<Value, String> {
    match v {
        Value::Null => Err("TypeError: Cannot read properties of null".to_string()),
        value if crate::js::is_undefined(value) => {
            Err("TypeError: Cannot read properties of undefined".to_string())
        }
        _ => Ok(prop_loose(v, name)),
    }
}

fn elem_string(i: &Value) -> String {
    match i {
        Value::Null => String::new(),
        v if crate::js::is_undefined(v) => String::new(),
        v => js_string(v),
    }
}

fn js_string(v: &Value) -> String {
    if let Some(n) = crate::js::as_number(v) {
        return crate::js::number_to_string(n);
    }
    match v {
        Value::String(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        Value::Null => "null".to_string(),
        Value::Array(a) => a.iter().map(elem_string).collect::<Vec<_>>().join(","),
        v if crate::js::is_undefined(v) => "undefined".to_string(),
        _ => "[object Object]".to_string(),
    }
}

fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Value::String(s) => !s.is_empty(),
        _ => !crate::js::is_undefined(v),
    }
}

fn js_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}')
}

fn is_ipv4(host: &str) -> bool {
    let parts: Vec<&str> = host.split('.').collect();
    parts.len() == 4
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.len() <= 3 && p.bytes().all(|b| b.is_ascii_digit()))
}

/// Port of `parseUrl` (`diagnostics-classify.ts:36`).
pub fn parse_url(url: String) -> Result<Value, String> {
    let invalid = || {
        let mut out = Map::new();
        out.insert("valid".to_string(), Value::Bool(false));
        out.insert("isHostname".to_string(), Value::Bool(false));
        Value::Object(out)
    };
    let trimmed = js_trim(&url);
    let (scheme, rest) = if trimmed.len() >= 8 && trimmed[..8].eq_ignore_ascii_case("https://") {
        ("https", &trimmed[8..])
    } else if trimmed.len() >= 7 && trimmed[..7].eq_ignore_ascii_case("http://") {
        ("http", &trimmed[7..])
    } else {
        return Ok(invalid());
    };
    let host_end = rest.find(['/', ':', '?', '#']).unwrap_or(rest.len());
    let host = &rest[..host_end];
    if host.is_empty() {
        return Ok(invalid());
    }
    let default_port = if scheme == "https" { "443" } else { "80" };
    let port = if rest[host_end..].starts_with(':') {
        let digits: String = rest[host_end + 1..]
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect();
        if digits.is_empty() {
            default_port.to_string()
        } else {
            digits
        }
    } else {
        default_port.to_string()
    };
    let mut out = Map::new();
    out.insert("valid".to_string(), Value::Bool(true));
    out.insert("scheme".to_string(), Value::String(scheme.to_string()));
    out.insert("host".to_string(), Value::String(host.to_string()));
    out.insert("port".to_string(), Value::String(port));
    out.insert("isHostname".to_string(), Value::Bool(!is_ipv4(host)));
    Ok(Value::Object(out))
}

fn result(classification: &str, summary: String) -> Value {
    let mut out = Map::new();
    out.insert(
        "classification".to_string(),
        Value::String(classification.to_string()),
    );
    out.insert("summary".to_string(), Value::String(summary));
    Value::Object(out)
}

fn nullish_string(v: &Value) -> String {
    if v.is_null() || crate::js::is_undefined(v) {
        String::new()
    } else {
        js_string(v)
    }
}

/// Port of `classify` (`diagnostics-classify.ts:46`).
pub fn classify(
    parsed: Value,
    health: Value,
    internet: Value,
    root: Value,
) -> Result<Value, String> {
    if !js_truthy(&prop_strict(&parsed, "valid")?) {
        return Ok(result(
            "malformed-url",
            "The server URL could not be parsed. Check for typos or extra characters.".to_string(),
        ));
    }
    if js_truthy(&prop_strict(&health, "ok")?) {
        return Ok(result(
            "ok",
            "Health endpoint responded — connection actually works now.".to_string(),
        ));
    }
    let status = prop_loose(&health, "status");
    if crate::js::as_number(&status).is_some_and(|n| n == 401.0 || n == 403.0) {
        return Ok(result(
            "auth-failed",
            format!(
                "The server rejected your credentials (HTTP {}). Check the password, and the username if you set OPENCODE_SERVER_USERNAME on the server (it defaults to \"opencode\"). The server itself is running and reachable.",
                js_string(&status)
            ),
        ));
    }
    let txt = format!(
        "{} {}",
        nullish_string(&prop_loose(&health, "error")),
        nullish_string(&prop_loose(&health, "errorCause"))
    )
    .to_lowercase();
    let is_tls = ["ssl", "tls", "certificate", "trust", "handshake"]
        .iter()
        .any(|n| txt.contains(n));
    let is_timeout = txt.contains("timeout") || txt.contains("timed out");
    if is_tls {
        return Ok(result(
            "tls-error",
            "TLS/certificate problem. Try http:// instead of https://, or fix the server certificate.".to_string(),
        ));
    }
    if js_truthy(&prop_strict(&root, "ok")?) {
        let shown = if status.is_null() || crate::js::is_undefined(&status) {
            "error".to_string()
        } else {
            js_string(&status)
        };
        return Ok(result(
            "health-failed",
            format!(
                "Server is reachable but /global/health failed (HTTP {shown}). Likely a wrong path or an old server version."
            ),
        ));
    }
    if !js_truthy(&prop_strict(&internet, "ok")?) {
        return Ok(result(
            "no-internet",
            "The device has no working internet/network at all (public check also failed). Check Wi-Fi/data and Tailscale (VPN) status.".to_string(),
        ));
    }
    if is_timeout {
        return Ok(result(
            "timeout",
            "Connection to the server timed out (dropped, not refused). Likely a firewall, wrong port, or Tailscale ACL blocking the device.".to_string(),
        ));
    }
    let host = prop_loose(&parsed, "host");
    let port = prop_loose(&parsed, "port");
    let is_hostname = js_truthy(&prop_loose(&parsed, "isHostname"));
    Ok(result(
        "server-unreachable",
        format!(
            "Internet works, but the server at {}:{} is unreachable. {}Confirm the opencode server is running, the device is on the same tailnet, and the port is correct.",
            js_string(&host),
            js_string(&port),
            if is_hostname {
                "Hostname may not resolve from this device (MagicDNS off?). Try the raw Tailscale IP. "
            } else {
                ""
            }
        ),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_classifies() {
        let out = parse_url("https://example.com:8443/x".into()).unwrap();
        assert_eq!(out["port"], "8443");
        assert_eq!(out["isHostname"], true);
        assert_eq!(
            parse_url("http://1.2.3.4".into()).unwrap()["isHostname"],
            false
        );
    }
}
