//! Rust port of `buildUpdatedTrack` (`play-rollout.mjs`); the API/auth/main
//! body stays in JS. JS coercion and throw points reproduced over JSON values.

#![forbid(unsafe_code)]

use serde_json::{Map, Value};

fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Value::String(s) => !s.is_empty(),
        _ => !crate::js::is_undefined(v),
    }
}
fn num_marker(v: &Value) -> Option<f64> {
    let Value::Object(m) = v else { return None };
    m.get("$num")?.as_str()?.parse().ok()
}
fn elem_string(i: &Value) -> String {
    match i {
        Value::Null => String::new(),
        v if crate::js::is_undefined(v) => String::new(),
        v => js_string(v),
    }
}
fn js_string(v: &Value) -> String {
    if let Some(n) = num_marker(v) {
        return crate::js::number_to_string(n);
    }
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => crate::js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::Bool(b) => b.to_string(),
        Value::Null => "null".into(),
        Value::Array(a) => a.iter().map(elem_string).collect::<Vec<_>>().join(","),
        v if crate::js::is_undefined(v) => "undefined".into(),
        _ => "[object Object]".into(),
    }
}
fn to_number(v: &Value) -> f64 {
    if let Some(n) = num_marker(v) {
        return n;
    }
    match v {
        Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        Value::Bool(b) => f64::from(u8::from(*b)),
        Value::Null => 0.0,
        Value::Object(_) => f64::NAN,
        _ => {
            let s = js_string(v);
            let t = s.trim_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}');
            if t.is_empty() {
                0.0
            } else if let Some(hex) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
                i64::from_str_radix(hex, 16)
                    .map(|n| n as f64)
                    .unwrap_or(f64::NAN)
            } else {
                t.parse().unwrap_or(f64::NAN)
            }
        }
    }
}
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
            } else if let Some(i) = canonical_index(name) {
                text.encode_utf16()
                    .nth(i)
                    .map(|u| crate::js::utf16_string(&[u]))
                    .unwrap_or_else(crate::js::undefined)
            } else {
                crate::js::undefined()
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
fn object_keys(v: &Value) -> Vec<String> {
    match v {
        Value::Object(map) => map.keys().cloned().collect(),
        Value::Array(items) => (0..items.len()).map(|i| i.to_string()).collect(),
        Value::String(text) => (0..text.encode_utf16().count())
            .map(|i| i.to_string())
            .collect(),
        _ => Vec::new(),
    }
}
fn spread_entries(v: &Value) -> Vec<(String, Value)> {
    if crate::js::is_undefined(v) {
        return Vec::new();
    }
    object_keys(v)
        .into_iter()
        .map(|k| {
            let val = prop_loose(v, &k);
            (k, val)
        })
        .collect()
}
fn string_list(v: &Value) -> Result<Vec<String>, String> {
    if !js_truthy(v) {
        return Ok(Vec::new());
    }
    match v {
        Value::Array(items) => Ok(items.iter().map(js_string).collect()),
        _ => Err("TypeError: .map is not a function".to_string()),
    }
}
fn stringify(v: &Value) -> Option<String> {
    if let Some(n) = num_marker(v) {
        return Some(if n.is_finite() {
            crate::js::number_to_string(n)
        } else {
            "null".to_string()
        });
    }
    match v {
        Value::Null => Some("null".to_string()),
        Value::Bool(b) => Some(b.to_string()),
        Value::Number(n) => Some(crate::js::number_to_string(n.as_f64().unwrap_or(f64::NAN))),
        Value::String(s) => Some(serde_json::to_string(s).unwrap_or_default()),
        Value::Array(items) => {
            let parts: Vec<String> = items
                .iter()
                .map(|item| stringify(item).unwrap_or_else(|| "null".to_string()))
                .collect();
            Some(format!("[{}]", parts.join(",")))
        }
        value if crate::js::is_undefined(value) => None,
        Value::Object(map) => {
            let parts: Vec<String> = map
                .iter()
                .filter_map(|(k, val)| {
                    stringify(val)
                        .map(|s| format!("{}:{s}", serde_json::to_string(k).unwrap_or_default()))
                })
                .collect();
            Some(format!("{{{}}}", parts.join(",")))
        }
    }
}
fn stringify_interp(v: &Value) -> String {
    stringify(v).unwrap_or_else(|| "undefined".to_string())
}
fn valid_from(action: &str) -> Option<&'static [&'static str]> {
    match action {
        "halt" => Some(&["inProgress"]),
        "resume" => Some(&["halted"]),
        "complete" => Some(&["inProgress", "halted"]),
        _ => None,
    }
}
fn name_or_unnamed(release: &Value) -> String {
    let name = prop_loose(release, "name");
    if js_truthy(&name) {
        js_string(&name)
    } else {
        "(unnamed)".to_string()
    }
}

/// Port of `buildUpdatedTrack` (`play-rollout.mjs:110`).
pub fn build_updated_track(
    track_obj: Value,
    target_version_code: Value,
    action: Value,
) -> Result<Value, String> {
    let releases_raw = prop_strict(&track_obj, "releases")?;
    let releases: Vec<Value> = if !js_truthy(&releases_raw) {
        Vec::new()
    } else {
        match &releases_raw {
            Value::Array(items) => items.clone(),
            _ => return Err("TypeError: releases.find is not a function".to_string()),
        }
    };

    let target_text = js_string(&target_version_code);
    let mut target_idx: Option<usize> = None;
    for (i, release) in releases.iter().enumerate() {
        let codes_value = prop_strict(release, "versionCodes")?;
        let codes = string_list(&codes_value)?;
        if codes.contains(&target_text) {
            target_idx = Some(i);
            break;
        }
    }
    let Some(target_idx) = target_idx else {
        return Err(format!(
            "no release with versionCode {} on the track — aborting, no commit",
            js_string(&target_version_code)
        ));
    };

    let action_text = js_string(&action);
    let Some(valid_from) = valid_from(&action_text) else {
        return Err(
            "TypeError: Cannot read properties of undefined (reading 'includes')".to_string(),
        );
    };
    let target = &releases[target_idx];
    let target_status = prop_loose(target, "status");
    if !valid_from
        .iter()
        .any(|s| target_status == Value::String((*s).to_string()))
    {
        return Err(format!(
            "cannot {} versionCode {}: release status is \"{}\" (valid source: {}) — aborting, no commit",
            js_string(&action),
            js_string(&target_version_code),
            js_string(&target_status),
            valid_from.join(" | ")
        ));
    }

    let target_code = to_number(&target_version_code);
    if target_code.is_nan() {
        return Err(format!(
            "target versionCode {} is not numeric — aborting, no commit",
            js_string(&target_version_code)
        ));
    }

    let end_status = match action_text.as_str() {
        "halt" => "halted",
        "resume" => "inProgress",
        _ => "completed",
    };
    let mut updated_release: Map<String, Value> = spread_entries(target).into_iter().collect();
    updated_release.insert("status".to_string(), Value::String(end_status.to_string()));
    if action_text == "complete" {
        updated_release.remove("userFraction");
    }

    let mut dropped: Vec<Value> = Vec::new();
    let mut updated_releases: Vec<Value> = Vec::new();
    for (idx, release) in releases.iter().enumerate() {
        if idx == target_idx {
            updated_releases.push(Value::Object(updated_release.clone()));
            continue;
        }
        if action_text == "complete" {
            let status = prop_strict(release, "status")?;
            if status == Value::String("completed".to_string()) {
                let codes_value = prop_loose(release, "versionCodes");
                let codes = string_list(&codes_value)?;
                let max_code = if codes.is_empty() {
                    f64::NAN
                } else {
                    codes
                        .iter()
                        .map(|c| to_number(&Value::String(c.clone())))
                        .reduce(|acc, x| {
                            if acc.is_nan() || x.is_nan() {
                                f64::NAN
                            } else {
                                acc.max(x)
                            }
                        })
                        .unwrap_or(f64::NAN)
                };
                if max_code.is_nan() {
                    return Err(format!(
                        "cannot complete versionCode {}: completed release \"{}\" versionCodes={} has no numeric versionCode — aborting, no commit",
                        js_string(&target_version_code),
                        name_or_unnamed(release),
                        stringify_interp(&codes_value)
                    ));
                }
                if max_code >= target_code {
                    return Err(format!(
                        "cannot complete versionCode {}: track already holds completed release \"{}\" with versionCode(s) {} (>= target) — a newer version was published over the staged one; aborting, no commit",
                        js_string(&target_version_code),
                        name_or_unnamed(release),
                        codes.join(", ")
                    ));
                }
                dropped.push(release.clone());
                continue;
            }
        }
        updated_releases.push(release.clone());
    }

    let mut updated_track: Map<String, Value> = spread_entries(&track_obj).into_iter().collect();
    updated_track.insert("releases".to_string(), Value::Array(updated_releases));
    let mut result = Map::new();
    result.insert("updatedTrack".to_string(), Value::Object(updated_track));
    result.insert("dropped".to_string(), Value::Array(dropped));
    Ok(Value::Object(result))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn halt_keeps_fraction_and_complete_drops_older() {
        let track = json!({"releases": [{"versionCodes": ["251"], "status": "inProgress", "userFraction": 0.2}]});
        let out = build_updated_track(track, json!("251"), json!("halt")).unwrap();
        assert_eq!(
            out["updatedTrack"]["releases"][0]["status"],
            json!("halted")
        );
        assert_eq!(
            out["updatedTrack"]["releases"][0]["userFraction"],
            json!(0.2)
        );
    }
}
