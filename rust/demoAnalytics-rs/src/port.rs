//! Rust port of `demo-analytics.ts` prop builders.
#![forbid(unsafe_code)]

use serde_json::{Map, Value};

/// Port of `demoStepAdvancedProps` (`demo-analytics.ts:19`).
pub fn demo_step_advanced_props(reply: String) -> Result<Value, String> {
    let mut out = Map::new();
    out.insert("step_index".to_string(), Value::Number(1.into()));
    out.insert(
        "step_name".to_string(),
        Value::String("permission_replied".to_string()),
    );
    out.insert("reply".to_string(), Value::String(reply));
    Ok(Value::Object(out))
}

/// Port of `demoCompletedOutcome` (`demo-analytics.ts:29`).
pub fn demo_completed_outcome(reply: String) -> Result<String, String> {
    Ok(if reply == "reject" {
        "denied"
    } else {
        "completed"
    }
    .to_string())
}

/// Port of `demoExitedToConnectProps` (`demo-analytics.ts:36`).
pub fn demo_exited_to_connect_props(reached_completion: bool) -> Result<Value, String> {
    let mut out = Map::new();
    out.insert(
        "reached_completion".to_string(),
        Value::Bool(reached_completion),
    );
    Ok(Value::Object(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_props() {
        assert_eq!(demo_completed_outcome("reject".into()).unwrap(), "denied");
        assert_eq!(demo_completed_outcome("once".into()).unwrap(), "completed");
        assert_eq!(
            demo_step_advanced_props("once".into()).unwrap()["step_index"],
            1
        );
    }
}
