//! Rust port of `permissions.ts` normalizers and merge.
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

fn is_record(v: &Value) -> bool {
    // JS `typeof === "object" && not null && not array`; bridge markers
    // (`{"$undefined": true}` etc.) are objects here but not records in JS.
    match v {
        Value::Object(map) => {
            !(map.len() == 1
                && map.keys().next().is_some_and(|k| {
                    [
                        "$undefined",
                        "$utf16",
                        "$num",
                        "$bigint",
                        "$date",
                        "$bytes",
                        "$buffer",
                        "$map",
                        "$set",
                        "$object",
                    ]
                    .contains(&k.as_str())
                }))
        }
        _ => false,
    }
}

fn as_nonempty_string(v: &Value) -> Option<String> {
    match v {
        Value::String(s) if !s.is_empty() => Some(s.clone()),
        _ => None,
    }
}

fn as_string_array(v: &Value) -> Option<Vec<Value>> {
    match v {
        Value::Array(items) if items.iter().all(|i| matches!(i, Value::String(_))) => {
            Some(items.clone())
        }
        _ => None,
    }
}

fn null() -> Value {
    Value::Null
}

/// Port of `normalizePermissionEvent` (`permissions.ts:20`).
pub fn normalize_permission_event(event: Value) -> Result<Value, String> {
    let event_type = prop_strict(&event, "type")?;
    let is_v1 = event_type == Value::String("permission.asked".to_string());
    let is_v2 = event_type == Value::String("permission.v2.asked".to_string());
    if !is_v1 && !is_v2 {
        return Ok(null());
    }
    let properties = prop_loose(&event, "properties");
    if matches!(properties, Value::Null) || crate::js::is_undefined(&properties) {
        return Ok(null());
    }
    // `!properties` also covers 0/""/false; only object properties can pass below.
    let Some(id) = as_nonempty_string(&prop_loose(&properties, "id")) else {
        return Ok(null());
    };
    let Some(session_id) = as_nonempty_string(&prop_loose(&properties, "sessionID")) else {
        return Ok(null());
    };
    let metadata_raw = prop_loose(&properties, "metadata");
    let metadata = if is_record(&metadata_raw) {
        metadata_raw
    } else {
        Value::Object(Map::new())
    };

    if is_v1 {
        let Some(permission) = (match prop_loose(&properties, "permission") {
            Value::String(s) => Some(s),
            _ => None,
        }) else {
            return Ok(null());
        };
        let Some(patterns) = as_string_array(&prop_loose(&properties, "patterns")) else {
            return Ok(null());
        };
        let mut out = Map::new();
        out.insert("id".to_string(), Value::String(id));
        out.insert("sessionID".to_string(), Value::String(session_id));
        out.insert("permission".to_string(), Value::String(permission));
        out.insert("patterns".to_string(), Value::Array(patterns));
        out.insert("metadata".to_string(), metadata);
        let tool = prop_loose(&properties, "tool");
        if is_record(&tool) {
            out.insert("tool".to_string(), tool);
        }
        return Ok(Value::Object(out));
    }

    let Some(action) = (match prop_loose(&properties, "action") {
        Value::String(s) => Some(s),
        _ => None,
    }) else {
        return Ok(null());
    };
    let Some(resources) = as_string_array(&prop_loose(&properties, "resources")) else {
        return Ok(null());
    };
    let mut out = Map::new();
    out.insert("id".to_string(), Value::String(id));
    out.insert("sessionID".to_string(), Value::String(session_id));
    out.insert("permission".to_string(), Value::String(action.clone()));
    out.insert("patterns".to_string(), Value::Array(resources.clone()));
    out.insert("metadata".to_string(), metadata);
    out.insert("action".to_string(), Value::String(action));
    out.insert("resources".to_string(), Value::Array(resources));
    if let Some(save) = as_string_array(&prop_loose(&properties, "save")) {
        out.insert("save".to_string(), Value::Array(save));
    }
    let source = prop_loose(&properties, "source");
    if is_record(&source) {
        out.insert("source".to_string(), source);
    }
    Ok(Value::Object(out))
}

/// Port of `normalizePendingPermission` (`permissions.ts:56`).
pub fn normalize_pending_permission(value: Value) -> Result<Value, String> {
    if !is_record(&value) {
        return Ok(null());
    }
    let is_v2 = matches!(prop_loose(&value, "resources"), Value::Array(_))
        || matches!(prop_loose(&value, "action"), Value::String(_));
    let mut event = Map::new();
    event.insert(
        "type".to_string(),
        Value::String(
            if is_v2 {
                "permission.v2.asked"
            } else {
                "permission.asked"
            }
            .to_string(),
        ),
    );
    event.insert("properties".to_string(), value);
    normalize_permission_event(Value::Object(event))
}

fn spread_into(target: &mut Map<String, Value>, src: &Value) {
    if crate::js::is_undefined(src) {
        return;
    }
    match src {
        Value::Object(map) => {
            for (k, v) in map {
                target.insert(k.clone(), v.clone());
            }
        }
        Value::Array(items) => {
            for (i, v) in items.iter().enumerate() {
                target.insert(i.to_string(), v.clone());
            }
        }
        Value::String(text) => {
            for (i, c) in text.chars().enumerate() {
                target.insert(i.to_string(), Value::String(c.to_string()));
            }
        }
        _ => {}
    }
}

/// Port of `mergePendingPermissions` (`permissions.ts:64`).
pub fn merge_pending_permissions(
    current: Vec<Value>,
    incoming: Vec<Value>,
) -> Result<Vec<Value>, String> {
    let mut merged: Vec<(Value, Value)> = Vec::new();
    let put = |id: Value, item: Value, merged: &mut Vec<(Value, Value)>| match merged
        .iter_mut()
        .find(|(k, _)| *k == id)
    {
        Some((_, slot)) => *slot = item,
        None => merged.push((id, item)),
    };
    for item in &current {
        let id = prop_strict(item, "id")?;
        put(id, item.clone(), &mut merged);
    }
    for item in &incoming {
        let id = prop_strict(item, "id")?;
        let existing = merged
            .iter()
            .find(|(k, _)| *k == id)
            .map(|(_, v)| v.clone())
            .unwrap_or_else(crate::js::undefined);
        let mut combined = Map::new();
        spread_into(&mut combined, &existing);
        spread_into(&mut combined, item);
        put(id, Value::Object(combined), &mut merged);
    }
    Ok(merged.into_iter().map(|(_, v)| v).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_and_merges() {
        let event = serde_json::json!({"type": "permission.asked", "properties": {"id": "p1", "sessionID": "s1", "permission": "bash", "patterns": ["x"]}});
        let out = normalize_permission_event(event).unwrap();
        assert_eq!(out["id"], "p1");
        let merged = merge_pending_permissions(
            vec![serde_json::json!({"id": "a", "v": 1})],
            vec![serde_json::json!({"id": "a", "v": 2})],
        )
        .unwrap();
        assert_eq!(merged[0]["v"], 2);
    }
}
