//! Rust port of `headers.ts`: `toBase64Utf8`, `buildRequestHeaders`.
#![forbid(unsafe_code)]

use serde_json::{Map, Value};

/// JS `String(value)` for bridge values.
fn js_string(v: &Value) -> String {
    if let Some(n) = crate::js::as_number(v) {
        return crate::js::number_to_string(n);
    }
    match v {
        Value::String(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        Value::Null => "null".to_string(),
        Value::Array(a) => a
            .iter()
            .map(|i| match i {
                Value::Null => String::new(),
                v if crate::js::is_undefined(v) => String::new(),
                v => js_string(v),
            })
            .collect::<Vec<_>>()
            .join(","),
        v if crate::js::is_undefined(v) => "undefined".to_string(),
        _ => "[object Object]".to_string(),
    }
}

fn prop_loose(v: &Value, name: &str) -> Value {
    match v {
        Value::Object(map) => map.get(name).cloned().unwrap_or_else(crate::js::undefined),
        _ => crate::js::undefined(),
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

const BASE64: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn base64_encode(bytes: &[u8]) -> String {
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(BASE64[(n >> 18) as usize & 63] as char);
        out.push(BASE64[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 {
            BASE64[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            BASE64[n as usize & 63] as char
        } else {
            '='
        });
    }
    out
}

/// `encodeURIComponent`: percent-encode UTF-8 bytes except the unreserved set.
fn encode_uri_component(s: &str) -> String {
    let mut out = String::new();
    for &b in s.as_bytes() {
        let unreserved = b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b);
        if unreserved {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Port of `toBase64Utf8` (`headers.ts:22`).
pub fn to_base64_utf8(s: String) -> Result<String, String> {
    Ok(base64_encode(s.as_bytes()))
}

/// Port of `buildRequestHeaders` (`headers.ts:26`).
pub fn build_request_headers(config: Value) -> Result<Value, String> {
    if config.is_null() || crate::js::is_undefined(&config) {
        return Err("TypeError: Cannot read properties of null (reading 'directory')".to_string());
    }
    let mut headers = Map::new();
    for (k, v) in [
        ("Content-Type", "application/json"),
        ("Bypass-Tunnel-Reminder", "true"),
        ("ngrok-skip-browser-warning", "true"),
    ] {
        headers.insert(k.to_string(), Value::String(v.to_string()));
    }

    let directory = prop_loose(&config, "directory");
    if js_truthy(&directory) {
        let text = js_string(&directory);
        let encoded = if text.bytes().any(|b| b > 0x7F) {
            Value::String(encode_uri_component(&text))
        } else {
            directory.clone()
        };
        headers.insert("x-opencode-directory".to_string(), encoded);
    }

    let auth = prop_loose(&config, "auth");
    if js_truthy(&auth) {
        let username = prop_loose(&auth, "username");
        let password = prop_loose(&auth, "password");
        let credentials = format!("{}:{}", js_string(&username), js_string(&password));
        let token = base64_encode(credentials.as_bytes());
        headers.insert(
            "Authorization".to_string(),
            Value::String(format!("Basic {token}")),
        );
    }

    Ok(Value::Object(headers))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_and_headers() {
        assert_eq!(to_base64_utf8("user:pass".into()).unwrap(), "dXNlcjpwYXNz");
        let out =
            build_request_headers(serde_json::json!({"auth": {"username": "u", "password": "p"}}))
                .unwrap();
        assert_eq!(out["Authorization"], "Basic dTpw");
        assert_eq!(out["Content-Type"], "application/json");
    }
}
