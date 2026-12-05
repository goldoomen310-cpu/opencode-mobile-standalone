//! The Rust port of `locale-resolve.ts`.
//!
//! Language-subtag matching over a lowercased tag, and preference
//! resolution where anything but the exact string `"system"` is returned
//! verbatim. Parameters are accepted as JSON values (not Rust strings) so
//! non-string inputs fail with the same TypeErrors the JS throws at the
//! `.toLowerCase()` / iteration sites, instead of wire-conversion errors.

#![forbid(unsafe_code)]

use serde_json::Value;

const FALLBACK_LOCALE: &str = "en";

fn match_tag(tag: &Value) -> Result<Option<String>, String> {
    let Some(text) = tag.as_str() else {
        return Err(match tag {
            Value::Null => {
                "TypeError: Cannot read properties of null (reading 'toLowerCase')".to_string()
            }
            value if crate::js::is_undefined(value) => {
                "TypeError: Cannot read properties of undefined (reading 'toLowerCase')".to_string()
            }
            _ => "TypeError: tag.toLowerCase is not a function".to_string(),
        });
    };
    let lower = text.to_lowercase();
    let matched = if lower.starts_with("zh") {
        Some("zh-Hans")
    } else if lower.starts_with("en") {
        Some("en")
    } else if lower.starts_with("ru") {
        Some("ru")
    } else if lower.starts_with("ja") {
        Some("ja")
    } else {
        None
    };
    Ok(matched.map(str::to_string))
}

/// Port of `matchSupportedLocale` (`locale-resolve.ts:20`).
pub fn match_supported_locale(tag: Value) -> Result<Value, String> {
    Ok(match match_tag(&tag)? {
        Some(locale) => Value::String(locale),
        None => Value::Null,
    })
}

/// Port of `resolveLocale` (`locale-resolve.ts:38`).
pub fn resolve_locale(preference: Value, device_tags: Value) -> Result<Value, String> {
    if preference != Value::String("system".to_string()) {
        return Ok(preference);
    }
    // JS `for...of` over the tag list: arrays iterate elements, strings
    // iterate code points, everything else is not iterable.
    let tags: Vec<Value> = match &device_tags {
        Value::Array(items) => items.clone(),
        Value::String(text) => text.chars().map(|c| Value::String(c.to_string())).collect(),
        _ => return Err("TypeError: deviceTags is not iterable".to_string()),
    };
    for tag in &tags {
        if let Some(matched) = match_tag(tag)? {
            return Ok(Value::String(matched));
        }
    }
    Ok(Value::String(FALLBACK_LOCALE.to_string()))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn matches_by_language_subtag() {
        assert_eq!(
            match_supported_locale(json!("zh-Hans-CN")).unwrap(),
            json!("zh-Hans")
        );
        assert_eq!(match_supported_locale(json!("EN-GB")).unwrap(), json!("en"));
        assert_eq!(match_supported_locale(json!("fr-FR")).unwrap(), Value::Null);
    }

    #[test]
    fn explicit_preference_wins() {
        assert_eq!(
            resolve_locale(json!("en"), json!(["zh-Hans-CN"])).unwrap(),
            json!("en")
        );
    }

    #[test]
    fn system_walks_device_tags_then_falls_back() {
        assert_eq!(
            resolve_locale(json!("system"), json!(["fr-FR", "ja-JP"])).unwrap(),
            json!("ja")
        );
        assert_eq!(
            resolve_locale(json!("system"), json!([])).unwrap(),
            json!("en")
        );
    }

    #[test]
    fn non_string_tag_throws_type_error() {
        let err = match_supported_locale(json!(42)).unwrap_err();
        assert!(err.starts_with("TypeError:"), "{err}");
    }
}
