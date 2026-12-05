//! Rust port of `normalizeRoots` (`file-roots.ts`).
#![forbid(unsafe_code)]

use serde_json::{Map, Value};

fn prop_loose(v: &Value, name: &str) -> Value {
    match v {
        Value::Object(map) => map.get(name).cloned().unwrap_or_else(crate::js::undefined),
        _ => crate::js::undefined(),
    }
}

/// JS truthiness of `label.trim()` — non-empty after JS-whitespace trim.
fn label_usable(label: &Value) -> bool {
    match label {
        Value::String(s) => !s
            .trim_matches(|c: char| c.is_whitespace() || c == '\u{00A0}' || c == '\u{FEFF}')
            .is_empty(),
        _ => false,
    }
}

/// Port of `normalizeRoots` (`file-roots.ts:28`).
pub fn normalize_roots(raw: Value) -> Result<Vec<Value>, String> {
    let Value::Array(items) = &raw else {
        return Ok(vec![]);
    };
    let mut seen: Vec<String> = Vec::new();
    let mut roots: Vec<Value> = Vec::new();
    for item in items {
        // `isPlausibleRoot`: object with a non-empty string `path`.
        if !matches!(item, Value::Object(_)) {
            continue;
        }
        let path = prop_loose(item, "path");
        let Value::String(path_text) = &path else {
            continue;
        };
        if path_text.is_empty() {
            continue;
        }
        if seen.contains(path_text) {
            continue;
        }
        seen.push(path_text.clone());
        let label_raw = prop_loose(item, "label");
        let label = if label_usable(&label_raw) {
            label_raw
        } else {
            path.clone()
        };
        let mut row = Map::new();
        row.insert("path".to_string(), path);
        row.insert("label".to_string(), label);
        roots.push(Value::Object(row));
    }
    Ok(roots)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_roots() {
        let out =
            normalize_roots(serde_json::json!([{"path": "/a"}, {"path": "/a", "label": "B"}]))
                .unwrap();
        assert_eq!(out, vec![serde_json::json!({"path": "/a", "label": "/a"})]);
        assert!(normalize_roots(Value::Null).unwrap().is_empty());
    }
}
