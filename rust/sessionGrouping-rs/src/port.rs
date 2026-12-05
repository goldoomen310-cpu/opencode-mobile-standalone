//! Rust port of `groupByDirectory` (`session-grouping.ts`).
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

/// JS `Map` key equality (SameValueZero) for bridge values.
fn key_eq(a: &Value, b: &Value) -> bool {
    match (crate::js::as_number(a), crate::js::as_number(b)) {
        (Some(x), Some(y)) => x == y || (x.is_nan() && y.is_nan()),
        (Some(_), None) | (None, Some(_)) => false,
        (None, None) => match (a, b) {
            (Value::Null, Value::Null) => true,
            (Value::Bool(x), Value::Bool(y)) => x == y,
            (Value::String(x), Value::String(y)) => x == y,
            _ => crate::js::is_undefined(a) && crate::js::is_undefined(b),
        },
    }
}

/// Port of `groupByDirectory` (`session-grouping.ts:15`).
pub fn group_by_directory(items: Vec<Value>) -> Result<Vec<Value>, String> {
    let mut groups: Vec<(Value, Vec<Value>)> = Vec::new();
    for item in &items {
        let dir = prop_strict(item, "directory")?;
        match groups.iter_mut().find(|(k, _)| key_eq(k, &dir)) {
            Some((_, bucket)) => bucket.push(item.clone()),
            None => groups.push((dir, vec![item.clone()])),
        }
    }
    Ok(groups
        .into_iter()
        .map(|(directory, items)| {
            let mut row = Map::new();
            row.insert("directory".to_string(), directory);
            row.insert("items".to_string(), Value::Array(items));
            Value::Object(row)
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_first_seen() {
        let out = group_by_directory(vec![
            serde_json::json!({"directory": "/a", "id": 1}),
            serde_json::json!({"directory": "/a", "id": 2}),
        ])
        .unwrap();
        assert_eq!(out.len(), 1);
        assert_eq!(out[0]["items"].as_array().unwrap().len(), 2);
    }
}
