//! Rust port of `extractPromptFromPartsValue` (`prompt-from-parts.ts`).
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

/// Port of `extractPromptFromPartsValue` (`prompt-from-parts.ts`).
pub fn extract_prompt_from_parts_value(parts: Value) -> Result<Value, String> {
    let list: Vec<Value> = if js_truthy(&parts) {
        match &parts {
            Value::Array(items) => items.clone(),
            _ => return Err("TypeError: list.filter is not a function".to_string()),
        }
    } else {
        Vec::new()
    };
    let mut texts: Vec<String> = Vec::new();
    let mut files: Vec<Value> = Vec::new();
    for p in &list {
        let ty = prop_strict(p, "type")?;
        if ty == Value::String("text".to_string()) {
            let text = prop_loose(p, "text");
            if js_truthy(&text) {
                texts.push(js_string(&text));
            }
        }
        if ty == Value::String("file".to_string()) {
            files.push(p.clone());
        }
    }
    let mut out = Map::new();
    out.insert("text".to_string(), Value::String(texts.join("\n")));
    out.insert("files".to_string(), Value::Array(files));
    Ok(Value::Object(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts() {
        let out =
            extract_prompt_from_parts_value(serde_json::json!([{"type": "text", "text": "hi"}]))
                .unwrap();
        assert_eq!(out["text"], "hi");
        assert_eq!(out["files"].as_array().unwrap().len(), 0);
    }
}
