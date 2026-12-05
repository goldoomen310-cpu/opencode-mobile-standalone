//! The Rust port of `applyPartDelta` (`message-merge.ts`). Other exports
//! stay in TS (the bridge cannot see through the SDK `Message` types).
//! Parameters are JSON values so JS strict-equality, property-access, and
//! string-concatenation semantics match the original exactly.

#![forbid(unsafe_code)]

use serde_json::{Map, Value};

fn js_string(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => crate::js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::Bool(b) => b.to_string(),
        Value::Null => "null".to_string(),
        Value::Array(items) => items
            .iter()
            .map(|item| {
                if item.is_null() || crate::js::is_undefined(item) {
                    String::new()
                } else {
                    js_string(item)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        value if crate::js::is_undefined(value) => "undefined".to_string(),
        _ => "[object Object]".to_string(),
    }
}

fn strict_eq(a: &Value, b: &Value) -> bool {
    if crate::js::is_undefined(a) || crate::js::is_undefined(b) {
        return crate::js::is_undefined(a) && crate::js::is_undefined(b);
    }
    match (a, b) {
        (Value::String(x), Value::String(y)) => x == y,
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::Bool(x), Value::Bool(y)) => x == y,
        (Value::Null, Value::Null) => true,
        _ => false,
    }
}

/// `part[prop]` for the findIndex predicate: throws on null/undefined.
fn prop_for_match(part: &Value, prop: &str) -> Result<Value, String> {
    match part {
        Value::Null => Err(format!(
            "TypeError: Cannot read properties of null (reading '{prop}')"
        )),
        value if crate::js::is_undefined(value) => Err(format!(
            "TypeError: Cannot read properties of undefined (reading '{prop}')"
        )),
        Value::Object(map) => Ok(map.get(prop).cloned().unwrap_or_else(crate::js::undefined)),
        _ => Ok(crate::js::undefined()),
    }
}

fn canonical_index(key: &str) -> Option<usize> {
    if key.is_empty() || !key.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if key.len() > 1 && key.starts_with('0') {
        return None;
    }
    key.parse::<usize>().ok()
}

/// `part[field]` after a match: primitives box, arrays/strings expose
/// `length` and canonical indices, everything else is undefined.
fn prop_for_current(part: &Value, key: &str) -> Value {
    match part {
        Value::Object(map) => map.get(key).cloned().unwrap_or_else(crate::js::undefined),
        Value::Array(items) => {
            if key == "length" {
                Value::Number(items.len().into())
            } else if let Some(idx) = canonical_index(key).filter(|&i| i < items.len()) {
                items[idx].clone()
            } else {
                crate::js::undefined()
            }
        }
        Value::String(text) => {
            if key == "length" {
                Value::Number(text.encode_utf16().count().into())
            } else if let Some(idx) = canonical_index(key) {
                let units: Vec<u16> = text.encode_utf16().collect();
                units
                    .get(idx)
                    .map(|unit| crate::js::utf16_string(&[*unit]))
                    .unwrap_or_else(crate::js::undefined)
            } else {
                crate::js::undefined()
            }
        }
        _ => crate::js::undefined(),
    }
}

/// JS object spread of a part value: objects clone, arrays/strings become
/// index-keyed objects, other primitives become `{}`.
fn spread_object(part: &Value) -> Map<String, Value> {
    let mut out = Map::new();
    match part {
        Value::Object(map) => return map.clone(),
        Value::Array(items) => {
            for (idx, item) in items.iter().enumerate() {
                out.insert(idx.to_string(), item.clone());
            }
        }
        Value::String(text) => {
            for (idx, unit) in text.encode_utf16().enumerate() {
                out.insert(idx.to_string(), crate::js::utf16_string(&[unit]));
            }
        }
        _ => {}
    }
    out
}

/// Port of `applyPartDelta` (`message-merge.ts:43`).
pub fn apply_part_delta(
    parts: Value,
    part_id: Value,
    field: Value,
    delta: Value,
) -> Result<Value, String> {
    let items = match &parts {
        Value::Array(items) => items.clone(),
        Value::Null => {
            return Err(
                "TypeError: Cannot read properties of null (reading 'findIndex')".to_string(),
            );
        }
        value if crate::js::is_undefined(value) => {
            return Err(
                "TypeError: Cannot read properties of undefined (reading 'findIndex')".to_string(),
            );
        }
        _ => return Err("TypeError: parts.findIndex is not a function".to_string()),
    };

    let mut index = None;
    for (i, part) in items.iter().enumerate() {
        if strict_eq(&prop_for_match(part, "id")?, &part_id) {
            index = Some(i);
            break;
        }
    }
    let Some(index) = index else {
        return Ok(Value::Array(items));
    };

    let field_key = js_string(&field);
    let current = prop_for_current(&items[index], &field_key);
    if !crate::js::is_undefined(&current) && !matches!(current, Value::String(_)) {
        return Ok(Value::Array(items));
    }
    let base = match &current {
        Value::String(text) => text.clone(),
        _ => String::new(),
    };
    let mut next = items.clone();
    let mut merged = spread_object(&items[index]);
    merged.insert(
        field_key,
        Value::String(format!("{base}{}", js_string(&delta))),
    );
    next[index] = Value::Object(merged);
    Ok(Value::Array(next))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn appends_delta_to_matching_part() {
        let parts = json!([{"id": "p1", "text": "hello"}]);
        assert_eq!(
            apply_part_delta(parts, json!("p1"), json!("text"), json!(" world")).unwrap(),
            json!([{"id": "p1", "text": "hello world"}])
        );
    }

    #[test]
    fn unknown_part_and_non_string_field_are_ignored() {
        let parts = json!([{"id": "p1", "text": 42}]);
        assert_eq!(
            apply_part_delta(parts.clone(), json!("nope"), json!("text"), json!("x")).unwrap(),
            parts
        );
        assert_eq!(
            apply_part_delta(parts.clone(), json!("p1"), json!("text"), json!("x")).unwrap(),
            parts
        );
    }
}
