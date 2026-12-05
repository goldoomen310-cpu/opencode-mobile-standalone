//! The Rust port of `settings-merge.ts`: page-size clamp and the
//! forward-compatible stored-settings merge, with JS spread/access
//! semantics (null spreads are empty, null property reads throw).

#![forbid(unsafe_code)]

use serde_json::{Map, Value};

/// Port of `clampPageSize` (`settings-merge.ts:6`).
pub fn clamp_page_size(size: f64) -> Result<f64, String> {
    // JS Math.min/Math.max propagate NaN (unlike Rust f64::min/max).
    if size.is_nan() {
        return Ok(f64::NAN);
    }
    Ok(size.clamp(10.0, 200.0))
}

fn spread_entries(value: &Value) -> Vec<(String, Value)> {
    if crate::js::is_undefined(value) {
        return Vec::new();
    }
    match value {
        Value::Object(map) => map.iter().map(|(k, v)| (k.clone(), v.clone())).collect(),
        Value::Array(items) => items
            .iter()
            .enumerate()
            .map(|(idx, v)| (idx.to_string(), v.clone()))
            .collect(),
        Value::String(text) => text
            .encode_utf16()
            .enumerate()
            .map(|(idx, unit)| (idx.to_string(), crate::js::utf16_string(&[unit])))
            .collect(),
        _ => Vec::new(),
    }
}

fn property(value: &Value, name: &str) -> Result<Value, String> {
    match value {
        Value::Null => Err(format!(
            "TypeError: Cannot read properties of null (reading '{name}')"
        )),
        value if crate::js::is_undefined(value) => Err(format!(
            "TypeError: Cannot read properties of undefined (reading '{name}')"
        )),
        Value::Object(map) => Ok(map.get(name).cloned().unwrap_or_else(crate::js::undefined)),
        _ => Ok(crate::js::undefined()),
    }
}

/// Port of `mergeStoredSettings` (`settings-merge.ts:16`).
pub fn merge_stored_settings(defaults: Value, parsed: Value) -> Result<Value, String> {
    let mut out = Map::new();
    for (key, value) in spread_entries(&defaults) {
        out.insert(key, value);
    }
    for (key, value) in spread_entries(&parsed) {
        out.insert(key, value);
    }
    // notifications: { ...defaults.notifications, ...parsed.notifications }
    // Property reads happen even when both spreads would be empty, so a
    // null/undefined container throws here, matching the original.
    let default_notifications = property(&defaults, "notifications")?;
    let parsed_notifications = property(&parsed, "notifications")?;
    let mut merged_notifications = Map::new();
    for (key, value) in spread_entries(&default_notifications) {
        merged_notifications.insert(key, value);
    }
    for (key, value) in spread_entries(&parsed_notifications) {
        merged_notifications.insert(key, value);
    }
    out.insert(
        "notifications".to_string(),
        Value::Object(merged_notifications),
    );
    Ok(Value::Object(out))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn clamp_bounds() {
        assert_eq!(clamp_page_size(5.0).unwrap(), 10.0);
        assert_eq!(clamp_page_size(500.0).unwrap(), 200.0);
        assert_eq!(clamp_page_size(25.0).unwrap(), 25.0);
    }

    #[test]
    fn merge_prefers_stored_and_defaults_missing_fields() {
        let defaults = json!({"pageSize": 25, "notifications": {"a": true, "b": false}});
        let parsed = json!({"pageSize": 50, "notifications": {"b": true}});
        assert_eq!(
            merge_stored_settings(defaults, parsed).unwrap(),
            json!({"pageSize": 50, "notifications": {"a": true, "b": true}})
        );
    }
}
