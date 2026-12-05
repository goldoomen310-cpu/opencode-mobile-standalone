//! The Rust port of `verify-release-bundle.mjs` (pure checkers; `main`
//! stays in JS). Buffer arguments arrive as `{"$buffer":[bytes]}` marker
//! objects; latin1/utf8 decoding mirrors `Buffer.toString`.

#![forbid(unsafe_code)]

use serde_json::Value;

const GATE_MARKERS: [&str; 6] = [
    "transport-noise",
    "new-fingerprint-cap",
    "hourly-cap",
    "always-send",
    "connect (?:timeout",
    "noise.dropped_since_last",
];

fn is_js_space(c: char) -> bool {
    matches!(
        c,
        ' ' | '\t' | '\n' | '\u{000B}' | '\u{000C}' | '\r' | '\u{00A0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200A}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202F}'
                | '\u{205F}'
                | '\u{3000}'
                | '\u{FEFF}'
    )
}
fn js_trim(s: &str) -> &str {
    s.trim_matches(is_js_space)
}
fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Value::String(s) => !s.is_empty(),
        _ => !crate::js::is_undefined(v),
    }
}
fn js_string(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => crate::js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::Bool(b) => b.to_string(),
        Value::Null => "null".to_string(),
        Value::Array(items) => items
            .iter()
            .map(|item| {
                if item.is_null() || crate::js::is_undefined(item) {
                    String::new()
                } else {
                    js_string(item)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        value if crate::js::is_undefined(value) => "undefined".to_string(),
        _ => "[object Object]".to_string(),
    }
}
fn buffer_bytes(v: &Value) -> Option<Vec<u8>> {
    let Value::Object(map) = v else { return None };
    if map.len() != 1 {
        return None;
    }
    let Value::Array(items) = map.get("$buffer")? else {
        return None;
    };
    let mut bytes = Vec::with_capacity(items.len());
    for item in items {
        bytes.push(u8::try_from(item.as_u64()?).ok()?);
    }
    Some(bytes)
}
fn latin1_text(v: &Value) -> String {
    match buffer_bytes(v) {
        Some(bytes) => bytes.iter().map(|b| *b as char).collect(),
        None => js_string(v),
    }
}
fn utf8_text(v: &Value) -> String {
    match buffer_bytes(v) {
        Some(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        None => js_string(v),
    }
}
fn problems_value(values: Vec<String>) -> Value {
    Value::Array(values.into_iter().map(Value::String).collect())
}

fn dsn_project_ids(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    while let Some(rel) = text[pos..].find("https://") {
        let start = pos + rel;
        let after = start + "https://".len();
        let rest = &text[after..];
        let hex_run = rest
            .bytes()
            .take_while(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
            .count();
        let mut matched: Option<(usize, String)> = None;
        if hex_run >= 16 {
            for len in (16..=64.min(hex_run)).rev() {
                if rest.as_bytes().get(len) == Some(&b'@') {
                    let host_start = after + len + 1;
                    if let Some((end, id)) = match_dsn_host(text, host_start) {
                        matched = Some((end, id));
                    }
                    break;
                }
            }
        }
        match matched {
            Some((end, id)) => {
                out.push(id);
                pos = end;
            }
            None => pos = start + 1,
        }
    }
    out
}

fn match_dsn_host(text: &str, host_start: usize) -> Option<(usize, String)> {
    let mut search = host_start;
    while let Some(rel) = text[search..].find("ingest") {
        let ingest_at = search + rel;
        let prefix_ok = text[host_start..ingest_at]
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.' || c == '-');
        if prefix_ok {
            let tail_at = ingest_at + "ingest".len();
            let tail_run = text[tail_at..]
                .chars()
                .take_while(|&c| {
                    c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.' || c == '-'
                })
                .map(char::len_utf8)
                .sum::<usize>();
            let slash_at = tail_at + tail_run;
            if text[slash_at..].starts_with('/') {
                let digits_at = slash_at + 1;
                let digits: String = text[digits_at..]
                    .chars()
                    .take_while(|c| c.is_ascii_digit())
                    .collect();
                if !digits.is_empty() {
                    return Some((digits_at + digits.len(), digits));
                }
            }
        }
        search = ingest_at + 1;
    }
    None
}

fn parse_uuid_at(text: &str, start: usize) -> Option<String> {
    let groups = [8usize, 4, 4, 4, 12];
    let mut pos = start;
    let mut out = String::new();
    for (gi, group_len) in groups.iter().enumerate() {
        if gi > 0 {
            if !text[pos..].starts_with('-') {
                return None;
            }
            pos += 1;
            out.push('-');
        }
        let segment = &text[pos..];
        let hex: String = segment.chars().take(*group_len).collect();
        if hex.chars().count() != *group_len || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        out.push_str(&hex.to_ascii_lowercase());
        pos += group_len;
    }
    Some(out)
}

fn find_uuid_after(text: &str, marker: &str) -> Option<String> {
    let mut search = 0usize;
    while let Some(rel) = text[search..].find(marker) {
        let at = search + rel + marker.len();
        if let Some(uuid) = parse_uuid_at(text, at) {
            return Some(uuid);
        }
        search = at;
    }
    None
}

/// Port of `checkBundle` (`verify-release-bundle.mjs:57`).
pub fn check_bundle(bundle: Value, opts: Option<Value>) -> Result<Value, String> {
    let text = latin1_text(&bundle);
    let mut problems = Vec::new();
    let missing: Vec<&str> = GATE_MARKERS
        .iter()
        .copied()
        .filter(|m| !text.contains(m))
        .collect();
    if !missing.is_empty() {
        problems.push(format!(
            "noise gate missing from bundle — absent markers: {}",
            missing.join(", ")
        ));
    }
    let project_ids = dsn_project_ids(&text);
    if project_ids.is_empty() {
        problems.push(
            "no Sentry DSN baked into the bundle — telemetry would be a silent no-op".to_string(),
        );
    } else {
        let expected = match &opts {
            None => crate::js::undefined(),
            Some(Value::Null) => {
                return Err(
                    "TypeError: Cannot read properties of null (reading 'expectedProjectId')"
                        .to_string(),
                );
            }
            Some(Value::Object(map)) => map
                .get("expectedProjectId")
                .cloned()
                .unwrap_or_else(crate::js::undefined),
            Some(_) => crate::js::undefined(),
        };
        if js_truthy(&expected) && !project_ids.contains(&js_string(&expected)) {
            problems.push(format!(
                "bundled DSN points at project {}, expected {}",
                project_ids.join("/"),
                js_string(&expected)
            ));
        }
    }
    Ok(problems_value(problems))
}

/// Port of `bundleDebugId` (`verify-release-bundle.mjs:89`).
pub fn bundle_debug_id(bundle: Value) -> Result<Value, String> {
    let text = latin1_text(&bundle);
    Ok(find_uuid_after(&text, "sentry-dbid-").map_or(Value::Null, Value::String))
}

fn uuid_after_json_key(text: &str, key: &str) -> Option<String> {
    let mut search = 0usize;
    while let Some(rel) = text[search..].find(key) {
        let mut pos = search + rel + key.len();
        let skip_ws = |text: &str, mut p: usize| {
            while let Some(c) = text[p..].chars().next() {
                if is_js_space(c) {
                    p += c.len_utf8();
                } else {
                    break;
                }
            }
            p
        };
        pos = skip_ws(text, pos);
        if text[pos..].starts_with(':') {
            pos = skip_ws(text, pos + 1);
            if text[pos..].starts_with('"')
                && let Some(uuid) = parse_uuid_at(text, pos + 1)
                && text[pos + 1 + uuid.len()..].starts_with('"')
            {
                return Some(uuid);
            }
        }
        search = pos.max(search + 1);
    }
    None
}

/// Port of `sourceMapDebugId` (`verify-release-bundle.mjs:98`).
pub fn source_map_debug_id(source_map: Value) -> Result<Value, String> {
    let text = utf8_text(&source_map);
    let found = uuid_after_json_key(&text, "\"debugId\"")
        .or_else(|| uuid_after_json_key(&text, "\"debug_id\""))
        .or_else(|| find_uuid_after(&text, "sentry-dbid-"))
        .or_else(|| find_uuid_after(&text, "//# debugId="));
    Ok(found.map_or(Value::Null, Value::String))
}

/// Port of `checkDebugId` (`verify-release-bundle.mjs:117`).
pub fn check_debug_id(bundle: Value, source_map: Value) -> Result<Value, String> {
    let from_bundle = bundle_debug_id(bundle)?;
    let from_map = source_map_debug_id(source_map)?;
    let mut problems = Vec::new();
    if from_bundle.is_null() {
        problems.push("no sentry-dbid-<uuid> marker in the shipped bundle — no Debug ID to symbolicate against".to_string());
    }
    if from_map.is_null() {
        problems.push("no Debug ID found in the release source map".to_string());
    }
    if !from_bundle.is_null() && !from_map.is_null() && from_bundle != from_map {
        problems.push(format!(
            "Debug ID mismatch — bundle {}, source map {}",
            js_string(&from_bundle),
            js_string(&from_map)
        ));
    }
    Ok(problems_value(problems))
}

/// Port of `dsnProjectId` (`verify-release-bundle.mjs:134`).
pub fn dsn_project_id(dsn: Value) -> Result<Value, String> {
    if !js_truthy(&dsn) {
        return Ok(Value::Null);
    }
    let text = js_trim(&js_string(&dsn)).to_string();
    // /\/(\d+)\/?$/
    let core = text.strip_suffix('/').unwrap_or(&text);
    let found = (|| {
        let slash = core.rfind('/')?;
        let digits = &core[slash + 1..];
        if !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()) {
            // Ensure the optional trailing slash case matched: original
            // text is core or core + "/".
            Some(digits.to_string())
        } else {
            None
        }
    })();
    Ok(found.map_or(Value::Null, Value::String))
}

fn strict_eq(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::String(x), Value::String(y)) => x == y,
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::Bool(x), Value::Bool(y)) => x == y,
        (Value::Null, Value::Null) => true,
        _ => false,
    }
}

/// Port of `checkAppConfig` (`verify-release-bundle.mjs:140`).
pub fn check_app_config(config_json: Value, expected_version: Value) -> Result<Value, String> {
    if !js_truthy(&expected_version) {
        return Ok(Value::Array(vec![]));
    }
    let parsed: Value = match serde_json::from_str(&js_string(&config_json)) {
        Ok(parsed) => parsed,
        Err(_) => {
            return Ok(problems_value(vec![
                "base/assets/app.config is not valid JSON".to_string(),
            ]));
        }
    };
    let version = match &parsed {
        Value::Object(map) => map
            .get("version")
            .cloned()
            .unwrap_or_else(crate::js::undefined),
        _ => crate::js::undefined(),
    };
    Ok(if strict_eq(&version, &expected_version) {
        problems_value(vec![])
    } else {
        problems_value(vec![format!(
            "bundle app.config version {}, expected {}",
            js_string(&version),
            js_string(&expected_version)
        )])
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn bundle_gate_and_dsn() {
        let bundle = "transport-noise new-fingerprint-cap hourly-cap always-send connect (?:timeout noise.dropped_since_last https://abcdef0123456789@o.ingest.sentry.io/456";
        assert_eq!(check_bundle(json!(bundle), None).unwrap(), json!([]));
        assert_eq!(
            dsn_project_id(json!("https://key@host/123/")).unwrap(),
            json!("123")
        );
    }

    #[test]
    fn debug_id_match() {
        let bundle = "sentry-dbid-123E4567-E89B-12D3-A456-426614174000";
        let map = "{\"debug_id\":\"123e4567-e89b-12d3-a456-426614174000\"}";
        assert_eq!(
            check_debug_id(json!(bundle), json!(map)).unwrap(),
            json!([])
        );
        assert_eq!(
            check_app_config(json!("{\"version\":\"1\"}"), json!("1")).unwrap(),
            json!([])
        );
    }
}
