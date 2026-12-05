//! Rust port of `isSessionActuallyIdle` (`session-status-reconcile.ts`).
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

fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Value::String(s) => !s.is_empty(),
        _ => !crate::js::is_undefined(v),
    }
}

/// Port of `isSessionActuallyIdle` (`session-status-reconcile.ts:26`).
pub fn is_session_actually_idle(messages: Option<Vec<Value>>) -> Result<bool, String> {
    let Some(messages) = messages.filter(|m| !m.is_empty()) else {
        return Ok(false);
    };
    let last = messages
        .last()
        .cloned()
        .unwrap_or_else(crate::js::undefined);
    if prop_strict(&last, "role")? != Value::String("assistant".to_string()) {
        return Ok(false);
    }
    let time = prop_loose(&last, "time");
    let completed = prop_loose(&time, "completed");
    Ok(js_truthy(&completed) || js_truthy(&prop_loose(&last, "error")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_checks() {
        assert!(
            is_session_actually_idle(Some(vec![
                serde_json::json!({"role": "assistant", "time": {"completed": 1}})
            ]))
            .unwrap()
        );
        assert!(
            !is_session_actually_idle(Some(vec![serde_json::json!({"role": "user"})])).unwrap()
        );
        assert!(!is_session_actually_idle(None).unwrap());
    }
}
