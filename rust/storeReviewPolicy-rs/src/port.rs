//! Rust port of `store-review-policy.ts`; JS `>=` coercion, default only for `undefined`.
#![forbid(unsafe_code)]
use serde_json::Value;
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
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => crate::js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::Bool(b) => b.to_string(),
        Value::Null => "null".into(),
        Value::Array(a) => a.iter().map(elem_string).collect::<Vec<_>>().join(","),
        v if crate::js::is_undefined(v) => "undefined".into(),
        v if num_marker(v).is_some() => {
            crate::js::number_to_string(num_marker(v).unwrap_or(f64::NAN))
        }
        _ => "[object Object]".into(),
    }
}
fn to_number(v: &Value) -> f64 {
    match v {
        v if num_marker(v).is_some() => num_marker(v).unwrap_or(f64::NAN),
        Value::Null => 0.0,
        Value::Object(_) => f64::NAN,
        _ => {
            let s = js_string(v);
            let t = s.trim_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}');
            if t.is_empty() {
                0.0
            } else {
                t.parse().unwrap_or(f64::NAN)
            }
        }
    }
}
/// Port of `shouldRequestReview` (`store-review-policy.ts:16`).
pub fn should_request_review(success_count: Value, threshold: Value) -> Result<bool, String> {
    let limit = if crate::js::is_undefined(&threshold) {
        3.0
    } else {
        to_number(&threshold)
    };
    Ok(to_number(&success_count) >= limit)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn threshold_logic() {
        assert!(should_request_review(serde_json::json!(3), crate::js::undefined()).unwrap());
    }
}
