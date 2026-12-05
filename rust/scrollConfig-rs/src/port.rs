//! Rust port of `wideTextSelection` (`scroll-config.ts`).
#![forbid(unsafe_code)]

use serde_json::{Map, Value};

/// Port of `wideTextSelection` (`scroll-config.ts:32`).
pub fn wide_text_selection(platform: String) -> Result<Value, String> {
    let mut out = Map::new();
    out.insert("selectable".to_string(), Value::Bool(platform == "ios"));
    Ok(Value::Object(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ios_only_selectable() {
        assert_eq!(
            wide_text_selection("ios".into()).unwrap()["selectable"],
            true
        );
        assert_eq!(
            wide_text_selection("android".into()).unwrap()["selectable"],
            false
        );
    }
}
