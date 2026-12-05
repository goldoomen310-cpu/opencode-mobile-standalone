//! Rust port of `sanitizeBody` (`notify-format.ts`). Returns a `Value` so a
//! 200-unit slice that cuts a surrogate pair crosses as `$utf16`, as `js.rs`
//! prescribes for substring results.
#![forbid(unsafe_code)]

use serde_json::Value;

const MAX_NOTIF_BODY: usize = 200;

/// Port of `sanitizeBody` (`notify-format.ts:12`).
pub fn sanitize_body(s: Option<String>, fallback: String) -> Result<Value, String> {
    let units: Vec<u16> = match &s {
        Some(text) if !text.is_empty() => {
            let replaced: String = text
                .chars()
                .map(|c| {
                    if ('\u{0}'..='\u{1F}').contains(&c) || c == '\u{7F}' {
                        ' '
                    } else {
                        c
                    }
                })
                .collect();
            let trimmed = replaced.trim_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}');
            trimmed.encode_utf16().take(MAX_NOTIF_BODY).collect()
        }
        _ => Vec::new(),
    };
    if units.is_empty() {
        return Ok(Value::String(fallback));
    }
    match String::from_utf16(&units) {
        Ok(text) => Ok(Value::String(text)),
        Err(_) => Ok(crate::js::utf16_string(&units)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes() {
        assert_eq!(
            sanitize_body(Some("  hi\u{1} ".into()), "fb".into()).unwrap(),
            Value::String("hi".into())
        );
        assert_eq!(
            sanitize_body(None, "fb".into()).unwrap(),
            Value::String("fb".into())
        );
    }
}
