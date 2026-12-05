//! Rust port of `isLegacyApi` (`api-detect.ts`). `detectServerApi` is async
//! with a caller-supplied probe callback and stays in JS.
#![forbid(unsafe_code)]

/// Port of `isLegacyApi` (`api-detect.ts:78`).
pub fn is_legacy_api(api: Option<String>) -> Result<bool, String> {
    Ok(api.as_deref() == Some("v1"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_check() {
        assert!(is_legacy_api(Some("v1".into())).unwrap());
        assert!(!is_legacy_api(Some("v2".into())).unwrap());
        assert!(!is_legacy_api(None).unwrap());
    }
}
