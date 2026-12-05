//! Rust port of `classifyConnectionError` (`analytics-classify.ts`).
#![forbid(unsafe_code)]

/// Port of `classifyConnectionError` (`analytics-classify.ts:20`).
pub fn classify_connection_error(message: Option<String>) -> Result<String, String> {
    let lowered: String = message
        .unwrap_or_default()
        .chars()
        .flat_map(|c| c.to_lowercase())
        .collect();
    let has = |needle: &str| lowered.contains(needle);
    let result = if has("401") || has("unauthoriz") {
        "unauthorized"
    } else if has("ssl") || has("tls") || has("certificate") || has("handshake") {
        "tls-error"
    } else if has("timeout") || has("timed out") {
        "timeout"
    } else if has("network request failed")
        || has("unreachable")
        || has("econnrefused")
        || has("fetch failed")
    {
        "server-unreachable"
    } else if has("malformed") || has("invalid url") {
        "malformed-url"
    } else {
        "unknown"
    };
    Ok(result.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buckets() {
        assert_eq!(
            classify_connection_error(Some("HTTP 401".into())).unwrap(),
            "unauthorized"
        );
        assert_eq!(classify_connection_error(None).unwrap(), "unknown");
        assert_eq!(
            classify_connection_error(Some("SSL failure".into())).unwrap(),
            "tls-error"
        );
    }
}
