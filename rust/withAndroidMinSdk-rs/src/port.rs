//! The Rust port of `withAndroidMinSdk.js`.
//!
//! `setMinSdk` drops every existing `android.minSdkVersion` gradle property
//! and appends the pinned one (API 24), matching the JS filter + concat.

#![forbid(unsafe_code)]

use serde_json::{Map, Value};

const KEY: &str = "android.minSdkVersion";
const MIN_SDK: &str = "24";

/// Port of `setMinSdk` (`withAndroidMinSdk.js:15`).
pub fn set_min_sdk(properties: Value) -> Result<Value, String> {
    let Some(items) = properties.as_array() else {
        return Err(match &properties {
            Value::Null => {
                "TypeError: Cannot read properties of null (reading 'filter')".to_string()
            }
            value if crate::js::is_undefined(value) => {
                "TypeError: Cannot read properties of undefined (reading 'filter')".to_string()
            }
            _ => "TypeError: properties.filter is not a function".to_string(),
        });
    };

    let mut kept = Vec::with_capacity(items.len() + 1);
    for entry in items {
        if entry.is_null() {
            return Err("TypeError: Cannot read properties of null (reading 'type')".to_string());
        }
        if crate::js::is_undefined(entry) {
            return Err(
                "TypeError: Cannot read properties of undefined (reading 'type')".to_string(),
            );
        }
        let is_pin = entry.get("type").and_then(Value::as_str) == Some("property")
            && entry.get("key").and_then(Value::as_str) == Some(KEY);
        if !is_pin {
            kept.push(entry.clone());
        }
    }

    let mut pinned = Map::new();
    pinned.insert("type".to_string(), Value::String("property".to_string()));
    pinned.insert("key".to_string(), Value::String(KEY.to_string()));
    pinned.insert("value".to_string(), Value::String(MIN_SDK.to_string()));
    kept.push(Value::Object(pinned));

    Ok(Value::Array(kept))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn pins_into_empty_list() {
        assert_eq!(
            set_min_sdk(json!([])).unwrap(),
            json!([{"type": "property", "key": KEY, "value": "24"}])
        );
    }

    #[test]
    fn replaces_existing_pin() {
        let input = json!([
            {"type": "property", "key": "android.useAndroidX", "value": "true"},
            {"type": "property", "key": KEY, "value": "33"}
        ]);
        assert_eq!(
            set_min_sdk(input).unwrap(),
            json!([
                {"type": "property", "key": "android.useAndroidX", "value": "true"},
                {"type": "property", "key": KEY, "value": "24"}
            ])
        );
    }

    #[test]
    fn non_array_throws_type_error() {
        let err = set_min_sdk(Value::Null).unwrap_err();
        assert!(err.starts_with("TypeError:"), "{err}");
    }
}
