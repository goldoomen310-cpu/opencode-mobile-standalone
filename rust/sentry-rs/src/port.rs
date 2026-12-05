//! Rust port of `scrubEventValue` (`sentry.ts`): URL/message redaction core.
//! SDK init/capture and the noise-gate singleton stay in JS.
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

/// `/https?:\/\/[^\s)\]}"']+/gi` → `<redacted-url>`.
fn redact_string(value: &str) -> String {
    let lower = value.to_lowercase();
    let mut out = String::new();
    let mut i = 0;
    let chars: Vec<char> = value.chars().collect();
    let lower_chars: Vec<char> = lower.chars().collect();
    while i < chars.len() {
        let rest: String = lower_chars[i..].iter().collect();
        let scheme_len = if rest.starts_with("https://") {
            Some(8)
        } else if rest.starts_with("http://") {
            Some(7)
        } else {
            None
        };
        if let Some(slen) = scheme_len {
            let start = i + slen;
            let mut j = start;
            while j < chars.len()
                && !is_js_ws(chars[j])
                && !matches!(chars[j], ')' | ']' | '}' | '"' | '\'')
            {
                j += 1;
            }
            if j > start {
                out.push_str("<redacted-url>");
                i = j;
                continue;
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn sensitive_key(key: &str) -> bool {
    let lower = key.to_lowercase();
    lower.ends_with("id")
        || matches!(
            lower.as_str(),
            "url"
                | "host"
                | "hostname"
                | "port"
                | "address"
                | "server"
                | "serverurl"
                | "target"
                | "endpoint"
                | "authorization"
                | "auth"
                | "token"
                | "password"
                | "secret"
                | "apikey"
                | "username"
                | "cookie"
        )
}

fn redact_object(value: &Value) -> Value {
    let mut out = Map::new();
    let entries: Vec<(String, Value)> = match value {
        Value::Object(map) => map.iter().map(|(k, v)| (k.clone(), v.clone())).collect(),
        Value::Array(items) => items
            .iter()
            .enumerate()
            .map(|(i, v)| (i.to_string(), v.clone()))
            .collect(),
        _ => Vec::new(),
    };
    for (key, item) in entries {
        if sensitive_key(&key) {
            out.insert(key, Value::String("<redacted>".to_string()));
        } else if let Value::String(s) = &item {
            out.insert(key, Value::String(redact_string(s)));
        } else if let Value::Array(items) = &item {
            let mapped = items
                .iter()
                .map(|entry| match entry {
                    Value::String(s) => Value::String(redact_string(s)),
                    Value::Object(_) | Value::Array(_) => redact_object(entry),
                    other => other.clone(),
                })
                .collect();
            out.insert(key, Value::Array(mapped));
        } else if matches!(item, Value::Object(_)) {
            out.insert(key, redact_object(&item));
        } else {
            out.insert(key, item);
        }
    }
    Value::Object(out)
}

fn set_field(obj: &mut Value, name: &str, value: Value) {
    if let Value::Object(map) = obj {
        map.insert(name.to_string(), value);
    }
}

/// Port of `scrubEventValue` (`sentry.ts`).
pub fn scrub_event_value(mut event: &mut Value) -> Result<Value, String> {
    // request.url
    let request = prop_loose(event, "request");
    if js_truthy(&prop_loose(&request, "url"))
        && let Value::Object(map) = &mut event
    {
        if let Some(Value::Object(req)) = map.get_mut("request") {
            req.insert(
                "url".to_string(),
                Value::String("<redacted-url>".to_string()),
            );
        } else if let Value::Object(req_map) = &request {
            let mut req = req_map.clone();
            req.insert(
                "url".to_string(),
                Value::String("<redacted-url>".to_string()),
            );
            map.insert("request".to_string(), Value::Object(req));
        }
    }
    // message
    let message = prop_loose(event, "message");
    if js_truthy(&message) {
        let Value::String(text) = &message else {
            return Err("TypeError: value.replace is not a function".to_string());
        };
        set_field(event, "message", Value::String(redact_string(text)));
    }
    // exception values
    let exception = prop_loose(event, "exception");
    let values = prop_loose(&exception, "values");
    if js_truthy(&values) {
        let items: Vec<Value> = match &values {
            Value::Array(items) => items.clone(),
            Value::String(text) => text.chars().map(|c| Value::String(c.to_string())).collect(),
            _ => return Err("TypeError: values is not iterable".to_string()),
        };
        let mut new_values: Vec<Value> = Vec::new();
        for ex in &items {
            let mut ex = ex.clone();
            let value = prop_strict(&ex, "value")?;
            if js_truthy(&value) {
                let Value::String(text) = &value else {
                    return Err("TypeError: value.replace is not a function".to_string());
                };
                set_field(&mut ex, "value", Value::String(redact_string(text)));
            }
            new_values.push(ex);
        }
        if let Value::Object(map) = &mut event
            && let Some(Value::Object(exc)) = map.get_mut("exception")
        {
            exc.insert("values".to_string(), Value::Array(new_values));
        }
    }
    // breadcrumbs
    let breadcrumbs = prop_loose(event, "breadcrumbs");
    if js_truthy(&breadcrumbs) {
        let Value::Array(items) = &breadcrumbs else {
            return Err("TypeError: event.breadcrumbs.filter is not a function".to_string());
        };
        let mut kept: Vec<Value> = Vec::new();
        for crumb in items {
            let category = prop_strict(crumb, "category")?;
            if category == Value::String("console".to_string()) {
                continue;
            }
            let mut crumb = crumb.clone();
            let msg = prop_loose(&crumb, "message");
            if let Value::String(text) = &msg {
                set_field(&mut crumb, "message", Value::String(redact_string(text)));
            }
            let data = prop_loose(&crumb, "data");
            if js_truthy(&data) && matches!(data, Value::Object(_) | Value::Array(_)) {
                set_field(&mut crumb, "data", redact_object(&data));
            }
            kept.push(crumb);
        }
        set_field(event, "breadcrumbs", Value::Array(kept));
    }
    Ok(event.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scrubs_urls() {
        let mut ev = serde_json::json!({"message": "see https://a.b/c end"});
        let out = scrub_event_value(&mut ev).unwrap();
        assert_eq!(out["message"], "see <redacted-url> end");
        assert_eq!(ev["message"], "see <redacted-url> end");
        let mut empty = serde_json::json!({});
        assert_eq!(
            scrub_event_value(&mut empty).unwrap(),
            serde_json::json!({})
        );
    }
}
