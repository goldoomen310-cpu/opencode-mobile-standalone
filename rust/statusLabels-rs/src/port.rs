//! Rust port of `statusFromPart` (`status-labels.ts`).
#![forbid(unsafe_code)]

use serde_json::Value;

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

fn tool_status(tool: &str) -> Option<&'static str> {
    match tool {
        "read" => Some("Gathering context..."),
        "list" | "grep" | "glob" => Some("Searching codebase..."),
        "webfetch" => Some("Searching web..."),
        "edit" | "write" | "apply_patch" => Some("Making edits..."),
        "bash" => Some("Running command..."),
        "task" => Some("Delegating..."),
        "todowrite" | "todoread" => Some("Planning..."),
        _ => None,
    }
}

/// Port of `statusFromPart` (`status-labels.ts:22`).
pub fn status_from_part(part: Value) -> Result<String, String> {
    let ty = prop_strict(&part, "type")?;
    if ty == Value::String("reasoning".to_string()) {
        return Ok("Thinking...".to_string());
    }
    let tool = prop_loose(&part, "tool");
    if ty == Value::String("tool".to_string()) && js_truthy(&tool) {
        let key = js_string(&tool);
        if let Some(label) = tool_status(&key) {
            return Ok(label.to_string());
        }
        return Ok(format!("Running {key}..."));
    }
    if ty == Value::String("text".to_string()) {
        return Ok("Writing...".to_string());
    }
    Ok("Working...".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels() {
        assert_eq!(
            status_from_part(serde_json::json!({"type": "tool", "tool": "read"})).unwrap(),
            "Gathering context..."
        );
        assert_eq!(
            status_from_part(serde_json::json!({"type": "text"})).unwrap(),
            "Writing..."
        );
        assert_eq!(
            status_from_part(serde_json::json!({})).unwrap(),
            "Working..."
        );
    }
}
