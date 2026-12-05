//! Rust port of the pure exports of `update-check-policy.ts`.
//! `resolveUpdate` (async storage/fetch deps) stays in JS.
#![forbid(unsafe_code)]

use serde_json::Value;

const CHECK_INTERVAL_MS: f64 = 86_400_000.0;

fn js_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}')
}

fn parse_version_str(raw: &str) -> Option<Vec<f64>> {
    let trimmed = js_trim(raw);
    let stripped = match trimmed.strip_prefix(['v', 'V']) {
        Some(rest) => rest,
        None => trimmed,
    };
    let core = stripped.split(['-', '+']).next().unwrap_or("");
    if core.is_empty()
        || !core
            .split('.')
            .all(|seg| !seg.is_empty() && seg.bytes().all(|b| b.is_ascii_digit()))
    {
        return None;
    }
    let parts: Vec<f64> = core
        .split('.')
        .map(|seg| seg.parse::<f64>().unwrap_or(f64::NAN))
        .collect();
    if parts.iter().any(|n| !n.is_finite()) {
        return None;
    }
    Some(parts)
}

fn parse_version_value(v: &Value) -> Option<Vec<f64>> {
    match v {
        Value::String(s) => parse_version_str(s),
        _ => None,
    }
}

fn compare_parts(pa: &[f64], pb: &[f64]) -> f64 {
    for i in 0..pa.len().max(pb.len()) {
        let da = pa.get(i).copied().unwrap_or(0.0);
        let db = pb.get(i).copied().unwrap_or(0.0);
        if da != db {
            return if da < db { -1.0 } else { 1.0 };
        }
    }
    0.0
}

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

fn to_number(v: &Value) -> f64 {
    crate::js::as_number(v).unwrap_or(f64::NAN)
}

/// Port of `parseVersion` (`update-check-policy.ts:71`).
pub fn parse_version(raw: Option<String>) -> Result<Value, String> {
    let Some(raw) = raw else {
        return Ok(Value::Null);
    };
    match parse_version_str(&raw) {
        None => Ok(Value::Null),
        Some(parts) => Ok(Value::Array(
            parts.iter().map(|n| crate::js::number(*n)).collect(),
        )),
    }
}

/// Port of `compareVersions` (`update-check-policy.ts:89`).
pub fn compare_versions(a: String, b: String) -> Result<f64, String> {
    let (Some(pa), Some(pb)) = (parse_version_str(&a), parse_version_str(&b)) else {
        return Ok(0.0);
    };
    Ok(compare_parts(&pa, &pb))
}

fn is_newer_values(latest: &Value, current: &Value) -> bool {
    let (Some(pl), Some(pc)) = (parse_version_value(latest), parse_version_value(current)) else {
        return false;
    };
    compare_parts(&pl, &pc) > 0.0
}

/// Port of `isNewer` (`update-check-policy.ts:103`).
pub fn is_newer(latest: Option<String>, current: Option<String>) -> Result<bool, String> {
    let lv = latest.map_or_else(crate::js::undefined, Value::String);
    let cv = current.map_or_else(crate::js::undefined, Value::String);
    Ok(is_newer_values(&lv, &cv))
}

/// Port of `shouldCheck` (`update-check-policy.ts:109`).
pub fn should_check(input: Value) -> Result<bool, String> {
    let interval_raw = prop_loose(&input, "intervalMs");
    let interval = if interval_raw.is_null() || crate::js::is_undefined(&interval_raw) {
        CHECK_INTERVAL_MS
    } else {
        to_number(&interval_raw)
    };
    let _ = prop_strict(&input, "lastCheckedAt")?;
    let last_raw = prop_loose(&input, "lastCheckedAt");
    let last = match crate::js::as_number(&last_raw) {
        Some(n) if n.is_finite() => n,
        _ => return Ok(true),
    };
    let now_raw = prop_loose(&input, "now");
    let now = crate::js::as_number(&now_raw).unwrap_or(f64::NAN);
    if last > now {
        return Ok(true);
    }
    Ok(now - last >= interval)
}

/// Port of `routeUpdateUrl` (`update-check-policy.ts:149`).
pub fn route_update_url(
    installer_package_name: Option<String>,
    github_url: String,
) -> Result<Value, String> {
    match installer_package_name.as_deref() {
        Some("com.android.vending") => Ok(Value::String(
            "https://play.google.com/store/apps/details?id=cc.agentlabs.opencode".to_string(),
        )),
        Some("org.fdroid.fdroid") | Some("org.fdroid.basic") => Ok(Value::Null),
        _ => Ok(Value::String(github_url)),
    }
}

/// Port of `shouldPrompt` (`update-check-policy.ts:246`).
pub fn should_prompt(input: Value) -> Result<bool, String> {
    let latest = prop_strict(&input, "latestVersion")?;
    let current = prop_loose(&input, "currentVersion");
    if !is_newer_values(&latest, &current) {
        return Ok(false);
    }
    let dismissed = prop_loose(&input, "dismissedVersion");
    let truthy = match &dismissed {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Value::String(s) => !s.is_empty(),
        v => !crate::js::is_undefined(v),
    };
    if !truthy {
        return Ok(true);
    }
    let (Some(pl), Some(pd)) = (
        parse_version_value(&latest),
        parse_version_value(&dismissed),
    ) else {
        return Ok(false);
    };
    Ok(compare_parts(&pl, &pd) > 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions() {
        assert_eq!(
            compare_versions("0.4.9".into(), "0.4.10".into()).unwrap(),
            -1.0
        );
        assert!(is_newer(Some("0.4.15".into()), Some("0.4.14".into())).unwrap());
        assert!(!is_newer(None, Some("0.4.14".into())).unwrap());
        assert_eq!(
            route_update_url(
                Some("org.fdroid.fdroid".into()),
                "https://example.com".into()
            )
            .unwrap(),
            Value::Null
        );
    }
}
