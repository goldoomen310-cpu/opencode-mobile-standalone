//! Rust port of the `Value` cores of `message-text.ts`.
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

fn marker<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(map) if map.len() == 1 => map.get(key),
        _ => None,
    }
}

/// Transform bridge markers into the plain values JS JSON.stringify sees;
/// `None` where JS yields `undefined` (skipped in objects, null in arrays).
fn jsify(v: &Value) -> Option<Value> {
    if crate::js::is_undefined(v) {
        return None;
    }
    if let Some(date) = marker(v, "$date").and_then(Value::as_str) {
        return Some(Value::String(date.to_string()));
    }
    if let Some(units) = marker(v, "$utf16").and_then(Value::as_array) {
        let units: Vec<u16> = units
            .iter()
            .filter_map(|u| u.as_u64().and_then(|n| u16::try_from(n).ok()))
            .collect();
        return Some(Value::String(String::from_utf16_lossy(&units)));
    }
    match v {
        Value::Number(n) => Some(match n.as_f64() {
            Some(x) if x.is_finite() && x.fract() == 0.0 && x.abs() < 9.0e15 => {
                Value::Number((x as i64).into())
            }
            Some(x) if x.is_finite() => {
                Value::Number(serde_json::Number::from_f64(x).unwrap_or_else(|| 0.into()))
            }
            _ => Value::Null,
        }),
        Value::Array(items) => Some(Value::Array(
            items
                .iter()
                .map(|i| jsify(i).unwrap_or(Value::Null))
                .collect(),
        )),
        Value::Object(map) => {
            let mut out = Map::new();
            for (k, val) in map {
                if let Some(converted) = jsify(val) {
                    out.insert(k.clone(), converted);
                }
            }
            Some(Value::Object(out))
        }
        other => Some(other.clone()),
    }
}

/// JS `JSON.stringify(value, null, 2)`; `None` where JS yields `undefined`.
fn stringify(v: &Value) -> Option<String> {
    jsify(v).map(|converted| serde_json::to_string_pretty(&converted).unwrap_or_default())
}

fn format_value(value: &Value) -> String {
    if let Value::String(s) = value {
        return s.clone();
    }
    // BigInt stringifies by throwing in JS, falling back to String(value).
    if let Some(b) = marker(value, "$bigint").and_then(Value::as_str) {
        return b.to_string();
    }
    stringify(value).unwrap_or_else(|| js_string(value))
}

fn label(labels: &Value, fallback: &str, name: &str) -> Result<String, String> {
    let _ = fallback;
    let v = prop_strict(labels, name)?;
    Ok(js_string(&v))
}

/// Port of `messagePartsToSelectableTextValue` (`message-text.ts`).
pub fn message_parts_to_selectable_text_value(
    parts: Value,
    labels: Option<Value>,
) -> Result<String, String> {
    let defaults = serde_json::json!({
        "thinking": "Thinking", "tool": "Tool", "input": "Input",
        "result": "Result", "error": "Error", "file": "File"
    });
    let sheet = labels.unwrap_or(defaults);
    let items: Vec<Value> = match &parts {
        Value::Array(items) => items.clone(),
        Value::String(text) => text.chars().map(|c| Value::String(c.to_string())).collect(),
        _ => return Err("TypeError: parts is not iterable".to_string()),
    };
    let mut blocks: Vec<String> = Vec::new();
    for part in &items {
        let ty = prop_strict(part, "type")?;
        if ty == Value::String("text".to_string()) {
            let text = prop_loose(part, "text");
            if js_truthy(&text) {
                blocks.push(js_string(&text));
            }
            continue;
        }
        if ty == Value::String("reasoning".to_string()) {
            let text = prop_loose(part, "text");
            if js_truthy(&text) {
                blocks.push(format!(
                    "{}:\n{}",
                    label(&sheet, "Thinking", "thinking")?,
                    js_string(&text)
                ));
            }
            continue;
        }
        if ty == Value::String("tool".to_string()) {
            let tool = prop_loose(part, "tool");
            let call_id = prop_loose(part, "callID");
            let name = if js_truthy(&tool) {
                js_string(&tool)
            } else if js_truthy(&call_id) {
                js_string(&call_id)
            } else {
                "unknown".to_string()
            };
            let mut lines = vec![format!("{}: {name}", label(&sheet, "Tool", "tool")?)];
            let state = prop_loose(part, "state");
            let input = prop_loose(&state, "input");
            if !crate::js::is_undefined(&input) {
                lines.push(format!(
                    "{}:\n{}",
                    label(&sheet, "Input", "input")?,
                    format_value(&input)
                ));
            }
            let status = prop_loose(&state, "status");
            if status == Value::String("error".to_string()) {
                let err = prop_loose(&state, "error");
                let msg = prop_loose(&err, "message");
                let shown = if js_truthy(&msg) {
                    js_string(&msg)
                } else {
                    "Tool call failed".to_string()
                };
                lines.push(format!("{}:\n{shown}", label(&sheet, "Error", "error")?));
            } else {
                let output = prop_loose(&state, "output");
                if !crate::js::is_undefined(&output) {
                    lines.push(format!(
                        "{}:\n{}",
                        label(&sheet, "Result", "result")?,
                        format_value(&output)
                    ));
                }
            }
            blocks.push(lines.join("\n"));
            continue;
        }
        if ty == Value::String("file".to_string()) {
            let filename = prop_loose(part, "filename");
            if js_truthy(&filename) {
                blocks.push(format!(
                    "{}: {}",
                    label(&sheet, "File", "file")?,
                    js_string(&filename)
                ));
            }
        }
    }
    Ok(blocks.join("\n\n"))
}

/// Port of `hasSelectableContentValue` (`message-text.ts`).
pub fn has_selectable_content_value(parts: Value) -> Result<bool, String> {
    let Value::Array(items) = &parts else {
        return Err("TypeError: parts.some is not a function".to_string());
    };
    for part in items {
        let ty = prop_strict(part, "type")?;
        let text = prop_loose(part, "text");
        if ((ty == Value::String("text".to_string())
            || ty == Value::String("reasoning".to_string()))
            && js_truthy(&text))
            || ty == Value::String("tool".to_string())
            || (ty == Value::String("file".to_string()) && js_truthy(&prop_loose(part, "filename")))
        {
            return Ok(true);
        }
    }
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selectable_text() {
        let out = message_parts_to_selectable_text_value(
            serde_json::json!([{"type": "text", "text": "hi"}]),
            None,
        )
        .unwrap();
        assert_eq!(out, "hi");
        assert!(has_selectable_content_value(serde_json::json!([{"type": "tool"}])).unwrap());
    }
}
