//! Rust port of `api-error.ts` functions. The `ApiAuthError` class itself
//! stays in JS (instanceof checks); `apiErrorFor` returns the enumerable
//! own-property shape the bridge records for those errors.
#![forbid(unsafe_code)]

use serde_json::{Map, Value};

/// Port of `isAuthStatus` (`api-error.ts:25`).
pub fn is_auth_status(status: f64) -> Result<bool, String> {
    Ok(status == 401.0 || status == 403.0)
}

/// Port of `apiErrorFor` (`api-error.ts:30`).
pub fn api_error_for(status: f64, message: String) -> Result<Value, String> {
    // The bridge records Error instances as `{"$error": message}`.
    let _ = (is_auth_status(status)?, &message);
    let mut out = Map::new();
    out.insert("$error".to_string(), Value::String(message));
    Ok(Value::Object(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auth_statuses() {
        assert!(is_auth_status(401.0).unwrap());
        assert!(!is_auth_status(500.0).unwrap());
    }
}
