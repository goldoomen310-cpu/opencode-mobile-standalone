//! Rust port of the pure exports of `waitlist.ts`. The async submit/queue
//! functions (injected fetch/storage) stay in JS.
#![forbid(unsafe_code)]

use serde_json::{Map, Value};

fn prop_loose(v: &Value, name: &str) -> Value {
    match v {
        Value::Object(map) => map.get(name).cloned().unwrap_or_else(crate::js::undefined),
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

fn is_js_ws(c: char) -> bool {
    matches!(
        c,
        ' ' | '\t'
            | '\n'
            | '\x0B'
            | '\x0C'
            | '\r'
            | '\u{00A0}'
            | '\u{1680}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{FEFF}'
    ) || ('\u{2000}'..='\u{200A}').contains(&c)
        || matches!(c, '\u{202F}' | '\u{205F}' | '\u{3000}')
}

fn js_trim(s: &str) -> &str {
    s.trim_matches(is_js_ws)
}

/// `/^[^\s@]+@[^\s@]+\.[^\s@]+$/` on the already-lowercased string.
fn email_pattern_ok(s: &str) -> bool {
    let parts: Vec<&str> = s.split('@').collect();
    if parts.len() != 2 {
        return false;
    }
    let (local, domain) = (parts[0], parts[1]);
    let valid_seg = |seg: &str| !seg.is_empty() && seg.chars().all(|c| !is_js_ws(c) && c != '@');
    if !valid_seg(local) {
        return false;
    }
    // Domain: [^\s@]+\.[^\s@]+ — some dot with ≥1 valid char on both sides.
    let domain_chars: Vec<char> = domain.chars().collect();
    for i in 0..domain_chars.len() {
        if domain_chars[i] == '.'
            && i >= 1
            && i + 1 < domain_chars.len()
            && domain_chars[..i].iter().all(|&c| !is_js_ws(c) && c != '@')
            && domain_chars[i + 1..]
                .iter()
                .all(|&c| !is_js_ws(c) && c != '@')
        {
            return true;
        }
    }
    false
}

/// Port of `normalizeWaitlistEmail` (`waitlist.ts:24`).
pub fn normalize_waitlist_email(raw: String) -> Result<Value, String> {
    let lowered: String = js_trim(&raw)
        .chars()
        .flat_map(|c| c.to_lowercase())
        .collect();
    if lowered.is_empty() || lowered.encode_utf16().count() > 254 || !email_pattern_ok(&lowered) {
        return Ok(Value::Null);
    }
    Ok(Value::String(lowered))
}

/// Port of `buildWaitlistPayload` (`waitlist.ts:30`).
pub fn build_waitlist_payload(email: String) -> Result<Value, String> {
    let mut out = Map::new();
    out.insert("email".to_string(), Value::String(email));
    out.insert(
        "source".to_string(),
        Value::String("opencode-connect-waitlist".to_string()),
    );
    Ok(Value::Object(out))
}

fn encode_uri_component(s: &str) -> String {
    let mut out = String::new();
    for &b in s.as_bytes() {
        if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Port of `buildWaitlistMailtoUrl` (`waitlist.ts:47`).
pub fn build_waitlist_mailto_url(
    email: String,
    app_version: Option<String>,
) -> Result<String, String> {
    let subject = encode_uri_component("OpenCode Connect Waitlist");
    let mut lines: Vec<String> = vec!["Sign me up!".to_string()];
    if !email.is_empty() {
        lines.push(String::new());
        lines.push(format!("Email: {email}"));
    }
    if let Some(version) = app_version.filter(|v| !v.is_empty()) {
        lines.push(String::new());
        lines.push(format!("App: OpenCode Mobile v{version}"));
    }
    let body = encode_uri_component(&lines.join("\n"));
    Ok(format!(
        "mailto:support@agentlabs.cc?subject={subject}&body={body}"
    ))
}

/// Port of `isRetryableFailure` (`waitlist.ts:71`).
pub fn is_retryable_failure(outcome: Value) -> Result<bool, String> {
    let kind = prop_strict(&outcome, "kind")?;
    if kind == Value::String("network-error".to_string()) {
        return Ok(true);
    }
    let status = prop_loose(&outcome, "status");
    let n = crate::js::as_number(&status).unwrap_or(f64::NAN);
    Ok(n >= 500.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waitlist_logic() {
        assert_eq!(
            normalize_waitlist_email(" User@Example.COM ".into()).unwrap(),
            Value::String("user@example.com".into())
        );
        assert_eq!(
            normalize_waitlist_email("nope".into()).unwrap(),
            Value::Null
        );
        assert!(
            build_waitlist_mailto_url("a@b.c".into(), None)
                .unwrap()
                .starts_with("mailto:support@agentlabs.cc?")
        );
    }
}
