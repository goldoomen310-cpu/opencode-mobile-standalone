//! The Rust port of `scrub.ts`, regex for regex against the JS originals.
//! JS `\d`/`\b` are ASCII-only, hence `(?-u:...)` for the IPv4 pattern;
//! JS `\s` also covers U+FEFF, hence the explicit class in URL patterns.

#![forbid(unsafe_code)]

use std::sync::OnceLock;

use regex::Regex;
use serde_json::{Map, Value};

fn auth_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"//[^@/]+@").expect("auth regex")) // INFALLIBLE: literal pattern, verified by tests
}
fn query_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)([?&](?:token|access_token|api_key|key|password|pwd|auth)=)[^&#]*")
            .expect("query regex") // INFALLIBLE: literal pattern, verified by tests
    })
}
fn url_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"https?://[^\s\u{FEFF}]+").expect("url regex")) // INFALLIBLE: literal pattern, verified by tests
}
fn redact_url_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?i)https?://[^\s\u{FEFF})\]}"']+"#).expect("redact url regex")) // INFALLIBLE: literal pattern, verified by tests
}
fn ipv4_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?-u:\b(?:\d{1,3}\.){3}\d{1,3}\b)").expect("ipv4 regex")) // INFALLIBLE: literal pattern, verified by tests
}

/// Port of `scrubUrl` (`scrub.ts:6`).
pub fn scrub_url(url: String) -> Result<String, String> {
    let with_auth_sealed = auth_re().replace_all(&url, "//<redacted>@");
    Ok(query_re()
        .replace_all(&with_auth_sealed, "${1}<redacted>")
        .into_owned())
}

/// Port of `scrubString` (`scrub.ts:12`).
pub fn scrub_string(s: String) -> Result<String, String> {
    Ok(url_re()
        .replace_all(&s, |caps: &regex::Captures<'_>| {
            scrub_url(caps[0].to_string()).unwrap_or_default()
        })
        .into_owned())
}

/// Port of `redactHostAndUrls` (`scrub.ts:22`).
pub fn redact_host_and_urls(
    text: String,
    hosts: Option<Vec<Option<String>>>,
) -> Result<String, String> {
    let mut out = redact_url_re()
        .replace_all(&text, "<redacted-url>")
        .into_owned();
    for host in hosts.unwrap_or_default().iter().flatten() {
        if !host.is_empty() {
            out = out
                .split(host.as_str())
                .collect::<Vec<_>>()
                .join("<redacted-host>");
        }
    }
    Ok(ipv4_re().replace_all(&out, "<redacted-ip>").into_owned())
}

fn object_entries(value: &Value) -> Result<Vec<(String, Value)>, String> {
    match value {
        Value::Null => Err("TypeError: Cannot convert undefined or null to object".to_string()),
        value if crate::js::is_undefined(value) => {
            Err("TypeError: Cannot convert undefined or null to object".to_string())
        }
        Value::Object(map) => Ok(map.iter().map(|(k, v)| (k.clone(), v.clone())).collect()),
        Value::Array(items) => Ok(items
            .iter()
            .enumerate()
            .map(|(idx, v)| (idx.to_string(), v.clone()))
            .collect()),
        Value::String(text) => Ok(text
            .encode_utf16()
            .enumerate()
            .map(|(idx, unit)| (idx.to_string(), crate::js::utf16_string(&[unit])))
            .collect()),
        _ => Ok(Vec::new()),
    }
}

/// Port of `scrubObject` (`scrub.ts:31`).
pub fn scrub_object(obj: Value) -> Result<Value, String> {
    let mut out = Map::new();
    for (key, value) in object_entries(&obj)? {
        let scrubbed = if let Some(text) = value.as_str() {
            Value::String(scrub_string(text.to_string())?)
        } else if value.is_object() {
            scrub_object(value)?
        } else {
            value
        };
        out.insert(key, scrubbed);
    }
    Ok(Value::Object(out))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn scrub_url_redacts_auth_and_query() {
        assert_eq!(
            scrub_url("https://user:pass@host/p?token=abc&x=1".to_string()).unwrap(),
            "https://<redacted>@host/p?token=<redacted>&x=1"
        );
    }

    #[test]
    fn redact_hosts_and_ips() {
        assert_eq!(
            redact_host_and_urls(
                "GET http://h/x from 10.0.0.1".to_string(),
                Some(vec![Some("h".to_string())])
            )
            .unwrap(),
            "GET <redacted-url> from <redacted-ip>"
        );
        let obj = json!({"a": "https://u:p@h/x?token=t", "d": ["https://h/?pwd=p"]});
        assert_eq!(
            scrub_object(obj).unwrap()["a"],
            json!("https://<redacted>@h/x?token=<redacted>")
        );
    }
}
