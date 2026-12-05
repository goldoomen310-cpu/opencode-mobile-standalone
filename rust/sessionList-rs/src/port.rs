//! Rust port of `legacySessionQuery` (`session-list.ts`). `normalizeSessions`
//! was not bridged (sdk-typed parameter) and `loadSessionList` is async with
//! a transport callback; both stay in JS.
#![forbid(unsafe_code)]

use serde_json::Value;

fn prop_loose(v: &Value, name: &str) -> Value {
    match v {
        Value::Object(map) => map.get(name).cloned().unwrap_or_else(crate::js::undefined),
        _ => crate::js::undefined(),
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

/// `URLSearchParams` form encoding: space to `+`, unreserved kept, else %XX.
fn form_encode(s: &str) -> String {
    let mut out = String::new();
    for &b in s.as_bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'*' | b'-' | b'.' | b'_') {
            out.push(b as char);
        } else if b == b' ' {
            out.push('+');
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Port of `legacySessionQuery` (`session-list.ts:50`).
pub fn legacy_session_query(params: Option<Value>) -> Result<String, String> {
    let Some(params) = params else {
        return Ok(String::new());
    };
    let mut pairs: Vec<String> = Vec::new();
    if js_truthy(&prop_loose(&params, "roots")) {
        pairs.push(format!("{}={}", form_encode("roots"), form_encode("true")));
    }
    let limit = prop_loose(&params, "limit");
    if js_truthy(&limit) {
        pairs.push(format!(
            "{}={}",
            form_encode("limit"),
            form_encode(&js_string(&limit))
        ));
    }
    let search = prop_loose(&params, "search");
    if js_truthy(&search) {
        pairs.push(format!(
            "{}={}",
            form_encode("search"),
            form_encode(&js_string(&search))
        ));
    }
    if pairs.is_empty() {
        Ok(String::new())
    } else {
        Ok(format!("?{}", pairs.join("&")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_query() {
        assert_eq!(
            legacy_session_query(Some(serde_json::json!({"limit": 25}))).unwrap(),
            "?limit=25"
        );
        assert_eq!(legacy_session_query(None).unwrap(), "");
        assert_eq!(
            legacy_session_query(Some(serde_json::json!({"search": "a b"}))).unwrap(),
            "?search=a+b"
        );
    }
}
