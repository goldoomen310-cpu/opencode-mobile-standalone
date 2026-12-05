//! Rust port of the `Value` cores of `session-children.ts`.
#![forbid(unsafe_code)]

use serde_json::{Map, Value};

fn canonical_index(key: &str) -> Option<usize> {
    let n: usize = key.parse().ok()?;
    (key.bytes().all(|b| b.is_ascii_digit()) && (key.len() == 1 || !key.starts_with('0')))
        .then_some(n)
}

fn prop_loose(v: &Value, name: &str) -> Value {
    match v {
        Value::Object(map) => map.get(name).cloned().unwrap_or_else(crate::js::undefined),
        Value::Array(items) => {
            if name == "length" {
                Value::Number(items.len().into())
            } else if let Some(i) = canonical_index(name).filter(|&i| i < items.len()) {
                items[i].clone()
            } else {
                crate::js::undefined()
            }
        }
        Value::String(text) => {
            if name == "length" {
                Value::Number(text.encode_utf16().count().into())
            } else {
                match canonical_index(name).and_then(|i| text.encode_utf16().nth(i)) {
                    Some(u) => crate::js::utf16_string(&[u]),
                    None => crate::js::undefined(),
                }
            }
        }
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

fn strict_eq(a: &Value, b: &Value) -> bool {
    match (crate::js::as_number(a), crate::js::as_number(b)) {
        (Some(x), Some(y)) => x == y,
        (Some(_), None) | (None, Some(_)) => false,
        (None, None) => match (a, b) {
            (Value::Null, Value::Null) => true,
            (Value::Bool(x), Value::Bool(y)) => x == y,
            (Value::String(x), Value::String(y)) => x == y,
            _ => crate::js::is_undefined(a) && crate::js::is_undefined(b),
        },
    }
}

fn to_number(v: &Value) -> f64 {
    if let Some(n) = crate::js::as_number(v) {
        return n;
    }
    match v {
        Value::Bool(b) => f64::from(u8::from(*b)),
        Value::Null => 0.0,
        Value::Array(_) => to_number(&Value::String(
            v.as_array()
                .map(|a| a.iter().map(elem_string).collect::<Vec<_>>().join(","))
                .unwrap_or_default(),
        )),
        Value::Object(_) => f64::NAN,
        _ => {
            let s = js_string(v);
            let t = s.trim_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}');
            if t.is_empty() {
                0.0
            } else if let Some(hex) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
                i64::from_str_radix(hex, 16).map_or(f64::NAN, |n| n as f64)
            } else {
                t.parse().unwrap_or(f64::NAN)
            }
        }
    }
}

fn updated_of(s: &Value) -> f64 {
    let t = prop_loose(s, "time");
    let u = prop_loose(&t, "updated");
    if u.is_null() || crate::js::is_undefined(&u) {
        0.0
    } else {
        to_number(&u)
    }
}

/// Port of `selectChildrenValue` (`session-children.ts`).
pub fn select_children_value(all: Value, parent_id: Value) -> Result<Vec<Value>, String> {
    let Value::Array(items) = &all else {
        return Ok(vec![]);
    };
    if !js_truthy(&parent_id) {
        return Ok(vec![]);
    }
    let mut out: Vec<Value> = items
        .iter()
        .filter(|s| strict_eq(&prop_loose(s, "parentID"), &parent_id))
        .cloned()
        .collect();
    crate::js::sort(&mut out, |a, b| updated_of(b) - updated_of(a));
    Ok(out)
}

/// Port of `deriveChildStatusValue` (`session-children.ts`).
pub fn derive_child_status_value(
    child: Value,
    session_status: Value,
    session_errors: Value,
) -> Result<String, String> {
    let id_raw = prop_strict(&child, "id")?;
    let key = js_string(&id_raw);
    let err = prop_strict(&session_errors, &key)?;
    if js_truthy(&err) {
        return Ok("failed".to_string());
    }
    let status_entry = prop_strict(&session_status, &key)?;
    let status = prop_loose(&status_entry, "type");
    if status == Value::String("busy".to_string()) || status == Value::String("retry".to_string()) {
        return Ok("running".to_string());
    }
    let time = prop_loose(&child, "time");
    let idle = prop_loose(&time, "idle");
    if (!idle.is_null() && !crate::js::is_undefined(&idle))
        || status == Value::String("idle".to_string())
    {
        return Ok("done".to_string());
    }
    Ok("idle".to_string())
}

/// Port of `summarizeChildrenValue` (`session-children.ts`).
pub fn summarize_children_value(
    children: Value,
    session_status: Value,
    session_errors: Value,
) -> Result<Value, String> {
    let mut summary = Map::new();
    for key in ["total", "running", "done", "failed", "idle"] {
        summary.insert(key.to_string(), Value::Number(0.into()));
    }
    summary.insert("worst".to_string(), Value::String("none".to_string()));
    let Value::Array(items) = &children else {
        return Ok(Value::Object(summary));
    };
    summary.insert("total".to_string(), Value::Number(items.len().into()));
    for child in items {
        let status = derive_child_status_value(
            child.clone(),
            session_status.clone(),
            session_errors.clone(),
        )?;
        let count = summary.get(&status).and_then(Value::as_i64).unwrap_or(0) + 1;
        summary.insert(status, Value::Number(count.into()));
    }
    let get = |k: &str| summary.get(k).and_then(Value::as_i64).unwrap_or(0);
    let worst = if get("failed") > 0 {
        "failed"
    } else if get("running") > 0 {
        "running"
    } else if get("done") > 0 && get("idle") == 0 {
        "done"
    } else if get("idle") > 0 {
        "idle"
    } else {
        "none"
    };
    summary.insert("worst".to_string(), Value::String(worst.to_string()));
    Ok(Value::Object(summary))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn child_statuses() {
        assert_eq!(
            derive_child_status_value(
                serde_json::json!({"id": "c"}),
                serde_json::json!({}),
                serde_json::json!({"c": "x"})
            )
            .unwrap(),
            "failed"
        );
        assert_eq!(
            derive_child_status_value(
                serde_json::json!({"id": "c"}),
                serde_json::json!({}),
                serde_json::json!({})
            )
            .unwrap(),
            "idle"
        );
    }
}
