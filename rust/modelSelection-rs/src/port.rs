//! Rust port of `model-selection.ts`: `isModelAvailable`, `chooseModelSelection`.
#![forbid(unsafe_code)]

use serde_json::Value;

fn prop_loose(v: &Value, name: &str) -> Value {
    match v {
        Value::Object(map) => map.get(name).cloned().unwrap_or_else(crate::js::undefined),
        Value::Array(items) => {
            if name == "length" {
                Value::Number(items.len().into())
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

fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Value::String(s) => !s.is_empty(),
        _ => !crate::js::is_undefined(v),
    }
}

/// JS strict equality (`===`) for bridge values.
fn strict_eq(a: &Value, b: &Value) -> bool {
    match (crate::js::as_number(a), crate::js::as_number(b)) {
        (Some(x), Some(y)) => x == y,
        (Some(_), None) | (None, Some(_)) => false,
        (None, None) => match (a, b) {
            (Value::Null, Value::Null) => true,
            (Value::Bool(x), Value::Bool(y)) => x == y,
            (Value::String(x), Value::String(y)) => x == y,
            _ => crate::js::is_undefined(a) && crate::js::is_undefined(b),
        },
    }
}

fn find_error() -> String {
    "TypeError: providers.find is not a function".to_string()
}

fn is_available(providers: &Value, selection: &Value) -> Result<bool, String> {
    if !js_truthy(selection) {
        return Ok(false);
    }
    let list = match providers {
        Value::Array(items) => items,
        _ => return Err(find_error()),
    };
    let wanted_provider = prop_loose(selection, "providerID");
    let mut provider: Option<&Value> = None;
    for p in list {
        let pid = prop_strict(p, "id")?;
        if strict_eq(&pid, &wanted_provider) {
            provider = Some(p);
            break;
        }
    }
    let Some(provider) = provider else {
        return Ok(false);
    };
    let models = prop_loose(provider, "models");
    let models = match &models {
        Value::Array(items) => items,
        _ => return Err("TypeError: provider.models.some is not a function".to_string()),
    };
    let wanted_model = prop_loose(selection, "modelID");
    for m in models {
        let mid = prop_strict(m, "id")?;
        if strict_eq(&mid, &wanted_model) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Port of `isModelAvailable` (`model-selection.ts:15`).
pub fn is_model_available(providers: Vec<Value>, selection: Option<Value>) -> Result<bool, String> {
    let selection = selection.unwrap_or_else(crate::js::undefined);
    is_available(&Value::Array(providers), &selection)
}

/// Port of `chooseModelSelection` (`model-selection.ts:37`).
pub fn choose_model_selection(params: Value) -> Result<Option<Value>, String> {
    if params.is_null() || crate::js::is_undefined(&params) {
        return Err(
            "TypeError: Cannot destructure property 'providers' of 'null' as it is null."
                .to_string(),
        );
    }
    let providers = prop_loose(&params, "providers");
    let existing = prop_loose(&params, "existing");
    if is_available(&providers, &existing)? {
        return Ok(Some(existing));
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn availability() {
        let providers = vec![serde_json::json!({"id": "a", "models": [{"id": "m1"}]})];
        assert!(
            is_model_available(
                providers.clone(),
                Some(serde_json::json!({"providerID": "a", "modelID": "m1"}))
            )
            .unwrap()
        );
        assert!(
            !is_model_available(
                providers,
                Some(serde_json::json!({"providerID": "a", "modelID": "gone"}))
            )
            .unwrap()
        );
    }
}
