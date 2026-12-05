//! Rust port of the pure exports of `sentry-noise.ts`: `eventText`,
//! `isFatalEvent`, `isTransportNoise`, `isAlwaysSend`, `fingerprint`,
//! `normalizeDsn`. The stateful `NoiseGate` class stays in JS.
#![forbid(unsafe_code)]

use serde_json::Value;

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

fn values_of(event: &Value) -> Result<Vec<Value>, String> {
    let exception = prop_strict(event, "exception")?;
    let raw = if exception.is_null() || crate::js::is_undefined(&exception) {
        crate::js::undefined()
    } else {
        prop_loose(&exception, "values")
    };
    if raw.is_null() || crate::js::is_undefined(&raw) {
        return Ok(vec![]);
    }
    match &raw {
        Value::Array(items) => Ok(items.clone()),
        Value::String(text) => Ok(text.chars().map(|c| Value::String(c.to_string())).collect()),
        _ => Err("TypeError: values is not iterable".to_string()),
    }
}

/// Port of `eventText` (`sentry-noise.ts:112`).
pub fn event_text(event: Value) -> Result<String, String> {
    let mut parts: Vec<String> = Vec::new();
    for ex in &values_of(&event)? {
        let ty = prop_strict(ex, "type")?;
        let prefix = if js_truthy(&ty) && ty != Value::String("Error".to_string()) {
            format!("{}: ", js_string(&ty))
        } else {
            String::new()
        };
        let value = prop_loose(ex, "value");
        if js_truthy(&value) || js_truthy(&ty) {
            let body = if value.is_null() || crate::js::is_undefined(&value) {
                String::new()
            } else {
                js_string(&value)
            };
            parts.push(js_trim(&format!("{prefix}{body}")).to_string());
        }
    }
    if parts.is_empty() {
        let message = prop_loose(&event, "message");
        if js_truthy(&message) {
            parts.push(js_string(&message));
        }
    }
    Ok(js_trim(&parts.join(" | ")).to_string())
}

/// Port of `isFatalEvent` (`sentry-noise.ts:125`).
pub fn is_fatal_event(event: Value) -> Result<bool, String> {
    if prop_strict(&event, "level")? == Value::String("fatal".to_string()) {
        return Ok(true);
    }
    for ex in &values_of(&event)? {
        let mechanism = prop_strict(ex, "mechanism")?;
        if prop_loose(&mechanism, "handled") == Value::Bool(false) {
            return Ok(true);
        }
    }
    Ok(false)
}

fn word_boundary_token(text: &str, token: &str) -> bool {
    let chars: Vec<char> = text.chars().collect();
    let tok: Vec<char> = token.chars().collect();
    let is_word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    if tok.is_empty() || chars.len() < tok.len() {
        return false;
    }
    for start in 0..=chars.len() - tok.len() {
        if chars[start..start + tok.len()] != tok[..] {
            continue;
        }
        let before_ok = start == 0 || !is_word(chars[start - 1]);
        let after_ok = start + tok.len() == chars.len() || !is_word(chars[start + tok.len()]);
        if before_ok && after_ok {
            return true;
        }
    }
    false
}

fn connect_noise(lower: &str) -> bool {
    matches!(
        lower,
        "connect timeout"
            | "connect server-unreachable"
            | "connect no-internet"
            | "connect malformed-url"
            | "connect auth-failed"
    )
}

/// Port of `isTransportNoise` (`sentry-noise.ts:130`).
pub fn is_transport_noise(text: String) -> Result<bool, String> {
    if text.is_empty() {
        return Ok(false);
    }
    let lower = text.to_lowercase();
    if connect_noise(&lower)
        || lower.contains("network request failed")
        || lower.contains("request timed out after")
        || [
            "ECONNREFUSED",
            "ECONNRESET",
            "ENOTFOUND",
            "ETIMEDOUT",
            "EHOSTUNREACH",
            "ENETUNREACH",
        ]
        .iter()
        .any(|t| word_boundary_token(&text, t))
        || lower.contains("aborted due to timeout")
    {
        return Ok(true);
    }
    Ok(false)
}

/// Port of `isAlwaysSend` (`sentry-noise.ts:135`).
pub fn is_always_send(text: String) -> Result<bool, String> {
    if text.is_empty() {
        return Ok(false);
    }
    let lower = text.to_lowercase();
    Ok(lower.contains("outofmemoryerror")
        || word_boundary_token(&text, "ANR")
        || lower.contains("application not responding")
        || text.contains("IllegalStateException")
        || text.contains("NullPointerException")
        || ["SIGSEGV", "SIGABRT", "SIGBUS", "EXC_BAD_ACCESS"]
            .iter()
            .any(|t| text.contains(t))
        || lower.contains("native crash"))
}

fn remove_ci(chars: &mut Vec<char>, needle: &[char]) {
    if needle.is_empty() {
        return;
    }
    let mut i = 0;
    while i + needle.len() <= chars.len() {
        let seg: String = chars[i..i + needle.len()]
            .iter()
            .collect::<String>()
            .to_lowercase();
        let want: String = needle.iter().collect::<String>().to_lowercase();
        if seg == want {
            chars.drain(i..i + needle.len());
        } else {
            i += 1;
        }
    }
}

fn remove_urls(chars: &mut Vec<char>) {
    let mut i = 0;
    while i < chars.len() {
        let rest: String = chars[i..].iter().collect();
        let lower = rest.to_lowercase();
        let scheme_len = if lower.starts_with("https://") {
            Some(8)
        } else if lower.starts_with("http://") {
            Some(7)
        } else {
            None
        };
        if let Some(slen) = scheme_len {
            let after = i + slen;
            if after < chars.len() && !is_js_ws(chars[after]) {
                let mut j = after;
                while j < chars.len() && !is_js_ws(chars[j]) {
                    j += 1;
                }
                chars.drain(i..j);
                continue;
            }
        }
        i += 1;
    }
}

fn is_hex(c: char) -> bool {
    c.is_ascii_hexdigit()
}

fn remove_uuids(chars: &mut Vec<char>) {
    let is_word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let mut i = 0;
    while i < chars.len() {
        let boundary_before = i == 0 || !is_word(chars[i - 1]);
        let mut matched: Option<usize> = None;
        if boundary_before {
            let groups = [8usize, 4, 4, 4, 12];
            let mut pos = i;
            let mut ok = true;
            for (gi, &glen) in groups.iter().enumerate() {
                if gi > 0 {
                    if chars.get(pos) == Some(&'-') {
                        pos += 1;
                    } else {
                        ok = false;
                        break;
                    }
                }
                if pos + glen > chars.len() || !(0..glen).all(|k| is_hex(chars[pos + k])) {
                    ok = false;
                    break;
                }
                pos += glen;
            }
            if ok && (pos == chars.len() || !is_word(chars[pos])) {
                matched = Some(pos);
            }
        }
        match matched {
            Some(end) => {
                chars.drain(i..end);
            }
            None => i += 1,
        }
    }
}

fn remove_hex_tokens(chars: &mut Vec<char>) {
    let is_word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let mut out: Vec<char> = Vec::with_capacity(chars.len());
    let mut i = 0;
    while i < chars.len() {
        if is_word(chars[i]) {
            let mut j = i;
            while j < chars.len() && is_word(chars[j]) {
                j += 1;
            }
            let run = &chars[i..j];
            let all_hex = run.iter().all(|&c| is_hex(c));
            if !(all_hex && run.len() >= 12) {
                out.extend_from_slice(run);
            }
            i = j;
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    *chars = out;
}

fn remove_paths(chars: &mut Vec<char>) {
    let mut out: Vec<char> = Vec::with_capacity(chars.len());
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '/' {
            i += 1;
            while i < chars.len() && !is_js_ws(chars[i]) && chars[i] != '"' && chars[i] != '\'' {
                i += 1;
            }
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    *chars = out;
}

fn collapse_digits_ws(chars: &[char]) -> Vec<char> {
    let mut stage: Vec<char> = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_ascii_digit() {
            stage.push('#');
            while i < chars.len() && chars[i].is_ascii_digit() {
                i += 1;
            }
        } else {
            stage.push(chars[i]);
            i += 1;
        }
    }
    let mut out: Vec<char> = Vec::new();
    let mut i = 0;
    while i < stage.len() {
        if is_js_ws(stage[i]) {
            out.push(' ');
            while i < stage.len() && is_js_ws(stage[i]) {
                i += 1;
            }
        } else {
            out.push(stage[i]);
            i += 1;
        }
    }
    out
}

/// Port of `fingerprint` (`sentry-noise.ts:146`).
pub fn fingerprint(text: String) -> Result<Value, String> {
    let first_line = text.split('\n').next().unwrap_or("");
    let mut s_chars: Vec<char> = js_trim(first_line).chars().collect();
    // API Error: <3-digit status> shortcut.
    {
        let lower: String = s_chars.iter().collect::<String>().to_lowercase();
        let mut from = 0;
        while let Some(rel) = lower[from..].find("api error:") {
            let mut j = from + rel + "api error:".len();
            while j < s_chars.len() && is_js_ws(s_chars[j]) {
                j += 1;
            }
            let digit_start = j;
            while j < s_chars.len() && s_chars[j].is_ascii_digit() {
                j += 1;
            }
            let run = j - digit_start;
            let boundary =
                j >= s_chars.len() || !(s_chars[j].is_ascii_alphanumeric() || s_chars[j] == '_');
            if run == 3 && boundary {
                let digits: String = s_chars[digit_start..j].iter().collect();
                return Ok(Value::String(format!("api error: {digits}")));
            }
            from = from + rel + 1;
        }
    }
    let url_redacted: Vec<char> = "<redacted-url>".chars().collect();
    let redacted: Vec<char> = "<redacted>".chars().collect();
    // Step 1 removes both spellings left-to-right; loop until neither remains.
    remove_ci(&mut s_chars, &url_redacted);
    remove_ci(&mut s_chars, &redacted);
    remove_urls(&mut s_chars);
    remove_uuids(&mut s_chars);
    remove_hex_tokens(&mut s_chars);
    remove_paths(&mut s_chars);
    let collapsed = collapse_digits_ws(&s_chars);
    let as_string: String = collapsed.iter().collect();
    let lowered: String = js_trim(&as_string)
        .chars()
        .flat_map(|c| c.to_lowercase())
        .collect();
    let units: Vec<u16> = lowered.encode_utf16().take(100).collect();
    match String::from_utf16(&units) {
        Ok(text) => Ok(Value::String(text)),
        Err(_) => Ok(crate::js::utf16_string(&units)),
    }
}

/// Port of `normalizeDsn` (`sentry-noise.ts:259`).
pub fn normalize_dsn(dsn: Value) -> Result<Value, String> {
    if !js_truthy(&dsn) {
        return Ok(dsn);
    }
    let Value::String(text) = &dsn else {
        return Err("TypeError: dsn.replace is not a function".to_string());
    };
    let bytes = text.as_bytes();
    let Some(sep) = text.find("://") else {
        return Ok(Value::String(text.clone()));
    };
    let scheme = &text[..sep];
    if scheme.is_empty()
        || !scheme
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        return Ok(Value::String(text.clone()));
    }
    let rest = &text[sep + 3..];
    let Some(at) = rest.find('@') else {
        return Ok(Value::String(text.clone()));
    };
    let key = &rest[..at];
    if key.is_empty() || key.contains('/') {
        return Ok(Value::String(text.clone()));
    }
    let _ = bytes;
    Ok(Value::String(format!(
        "{scheme}://{}@{}",
        key.replace('-', ""),
        &rest[at + 1..]
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_checks() {
        assert!(is_transport_noise("connect timeout".into()).unwrap());
        assert!(is_always_send("java.lang.OutOfMemoryError".into()).unwrap());
        assert_eq!(
            fingerprint("API Error: 401 - token abc".into()).unwrap(),
            Value::String("api error: 401".into())
        );
    }
}
