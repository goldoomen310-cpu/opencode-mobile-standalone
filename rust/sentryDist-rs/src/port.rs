//! Rust port of `buildSentryDist` (`sentry-dist.ts`).
#![forbid(unsafe_code)]

use serde_json::Value;

fn parse_version_code(value: &Option<Value>) -> Option<f64> {
    let v = value.as_ref()?;
    if let Some(n) = crate::js::as_number(v) {
        return (n.is_finite() && n.fract() == 0.0 && n >= 0.0).then_some(n);
    }
    if let Value::String(s) = v {
        let trimmed = s.trim_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}');
        if !trimmed.is_empty() && trimmed.bytes().all(|b| b.is_ascii_digit()) {
            return trimmed.parse::<f64>().ok();
        }
    }
    None
}

/// Port of `buildSentryDist` (`sentry-dist.ts:19`).
pub fn build_sentry_dist(version: String, version_code: Option<Value>) -> Result<String, String> {
    match parse_version_code(&version_code) {
        None => Ok(version),
        Some(code) => Ok(format!("{version}.{}", crate::js::number_to_string(code))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dist_format() {
        assert_eq!(
            build_sentry_dist("0.4.24".into(), Some(serde_json::json!(151))).unwrap(),
            "0.4.24.151"
        );
        assert_eq!(build_sentry_dist("0.4.24".into(), None).unwrap(), "0.4.24");
        assert_eq!(
            build_sentry_dist("0.4.24".into(), Some(serde_json::json!(" 151 "))).unwrap(),
            "0.4.24.151"
        );
    }
}
