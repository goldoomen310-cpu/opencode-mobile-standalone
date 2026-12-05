//! Rust port of `buildAuth` (`auth.ts`).
#![forbid(unsafe_code)]

use serde_json::{Map, Value};

fn js_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}')
}

/// Port of `buildAuth` (`auth.ts:16`).
pub fn build_auth(
    username: Option<String>,
    password: Option<String>,
) -> Result<Option<Value>, String> {
    let Some(password) = password.filter(|p| !p.is_empty()) else {
        return Ok(None);
    };
    let username = username
        .map(|u| js_trim(&u).to_string())
        .filter(|u| !u.is_empty())
        .unwrap_or_else(|| "opencode".to_string());
    let mut out = Map::new();
    out.insert("username".to_string(), Value::String(username));
    out.insert("password".to_string(), Value::String(password));
    Ok(Some(Value::Object(out)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_username() {
        assert_eq!(
            build_auth(None, Some("pw".into())).unwrap().unwrap()["username"],
            "opencode"
        );
        assert_eq!(
            build_auth(Some(" bob ".into()), Some("pw".into()))
                .unwrap()
                .unwrap()["username"],
            "bob"
        );
        assert!(
            build_auth(Some("u".into()), Some(String::new()))
                .unwrap()
                .is_none()
        );
    }
}
