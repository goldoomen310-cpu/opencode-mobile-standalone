//! Rust port of `release-uptake.mjs` pure functions; `projectShare` and the
//! API/main body stay in JS. Env-derived `GATE_FIRST_VERSION` uses its
//! default ("0.4.14") in the port.
#![forbid(unsafe_code)]
use serde_json::{Map, Value};
const GATE_FIRST_VERSION: &str = "0.4.14";
fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Value::String(s) => !s.is_empty(),
        _ => !crate::js::is_undefined(v),
    }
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
        v if crate::js::as_number(v).is_some() => {
            crate::js::number_to_string(crate::js::as_number(v).unwrap_or(f64::NAN))
        }
        Value::String(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        Value::Null => "null".into(),
        Value::Array(a) => a.iter().map(elem_string).collect::<Vec<_>>().join(","),
        v if crate::js::is_undefined(v) => "undefined".into(),
        _ => "[object Object]".into(),
    }
}
fn to_number(v: &Value) -> f64 {
    if let Some(n) = crate::js::as_number(v) {
        return n;
    }
    match v {
        Value::Bool(b) => f64::from(u8::from(*b)),
        Value::Null => 0.0,
        Value::Object(_) => f64::NAN,
        _ => {
            let s = js_string(v);
            let t = s.trim_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}');
            if t.is_empty() {
                0.0
            } else if let Some(hex) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
                i64::from_str_radix(hex, 16)
                    .map(|n| n as f64)
                    .unwrap_or(f64::NAN)
            } else {
                t.parse().unwrap_or(f64::NAN)
            }
        }
    }
}
fn canonical_index(key: &str) -> Option<usize> {
    let n: usize = key.parse().ok()?;
    (key.bytes().all(|b| b.is_ascii_digit()) && (key.len() == 1 || !key.starts_with('0')))
        .then_some(n)
}
fn index_or_len_string(s: &str, name: &str) -> Value {
    if name == "length" {
        return Value::Number(s.encode_utf16().count().into());
    }
    match canonical_index(name).and_then(|i| s.encode_utf16().nth(i)) {
        Some(u) => crate::js::utf16_string(&[u]),
        None => crate::js::undefined(),
    }
}
fn prop_loose(v: &Value, name: &str) -> Value {
    match v {
        Value::Object(map) => map.get(name).cloned().unwrap_or_else(crate::js::undefined),
        Value::Array(items) => {
            if name == "length" {
                Value::Number(items.len().into())
            } else if let Some(i) = canonical_index(name).filter(|&i| i < items.len()) {
                items[i].clone()
            } else {
                crate::js::undefined()
            }
        }
        Value::String(text) => index_or_len_string(text, name),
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
fn get_opt(v: &Value, name: &str) -> Value {
    if v.is_null() || crate::js::is_undefined(v) {
        crate::js::undefined()
    } else {
        prop_loose(v, name)
    }
}
fn nn(v: Value) -> Value {
    match v {
        Value::Null => Value::Null,
        ref x if crate::js::is_undefined(x) => Value::Null,
        x => x,
    }
}
fn parse_int10(s: &str) -> f64 {
    let t = s.trim_start_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}');
    let (sign, digits) = match t.strip_prefix('-') {
        Some(rest) => (-1.0, rest),
        None => (1.0, t.strip_prefix('+').unwrap_or(t)),
    };
    let mut value = 0f64;
    let mut any = false;
    for c in digits.chars() {
        match c.to_digit(10) {
            Some(d) => {
                value = value * 10.0 + d as f64;
                any = true;
            }
            None => break,
        }
    }
    if !any {
        return f64::NAN;
    }
    let signed = sign * value;
    if signed == 0.0 { 0.0 } else { signed }
}
fn gate_version_value(param: &Value) -> Value {
    if crate::js::is_undefined(param) {
        Value::String(GATE_FIRST_VERSION.to_string())
    } else {
        param.clone()
    }
}
/// Port of `versionOf` (`release-uptake.mjs:63`).
pub fn version_of(release: Value) -> Result<Value, String> {
    let Value::String(text) = &release else {
        return Ok(Value::Null);
    };
    if text.is_empty() {
        return Ok(Value::Null);
    }
    let tail = match text.rfind('@') {
        Some(at) => &text[at + 1..],
        None => text.as_str(),
    };
    if tail.as_bytes().first().is_some_and(|b| b.is_ascii_digit()) {
        Ok(Value::String(tail.to_string()))
    } else {
        Ok(Value::Null)
    }
}
/// Port of `compareVersions` (`release-uptake.mjs:75`).
pub fn compare_versions(a: Value, b: Value) -> Result<Value, String> {
    let parts = |v: &Value| -> Vec<f64> {
        js_string(v)
            .split('.')
            .map(|n| {
                let x = parse_int10(n);
                if x.is_nan() || x == 0.0 { 0.0 } else { x }
            })
            .collect()
    };
    let pa = parts(&a);
    let pb = parts(&b);
    for i in 0..pa.len().max(pb.len()) {
        let d = pa.get(i).copied().unwrap_or(0.0) - pb.get(i).copied().unwrap_or(0.0);
        if d != 0.0 {
            return Ok(Value::Number(if d < 0.0 { (-1).into() } else { 1.into() }));
        }
    }
    Ok(Value::Number(0.into()))
}
fn release_of(g: &Value) -> Value {
    nn(get_opt(&get_opt(g, "by"), "release"))
}
fn group_numbers(g: &Value) -> (f64, f64) {
    let totals = get_opt(g, "totals");
    let conv = |name: &str| {
        let v = get_opt(&totals, name);
        if v.is_null() || crate::js::is_undefined(&v) {
            0.0
        } else {
            to_number(&v)
        }
    };
    (conv("count_unique(user)"), conv("sum(session)"))
}
/// Port of `gatedShareFromSessions` (`release-uptake.mjs:96`).
pub fn gated_share_from_sessions(
    sessions_json: Value,
    gate_version: Value,
) -> Result<Value, String> {
    let gate = gate_version_value(&gate_version);
    let groups_raw = nn(get_opt(&sessions_json, "groups"));
    let groups: Vec<Value> = match &groups_raw {
        Value::Array(items) => items.clone(),
        Value::Null => Vec::new(),
        Value::String(text) => text.chars().map(|c| Value::String(c.to_string())).collect(),
        _ => return Err("TypeError: groups is not iterable".to_string()),
    };
    let mut rows: Vec<Map<String, Value>> = Vec::new();
    for g in &groups {
        let release = release_of(g);
        let (users, sessions) = group_numbers(g);
        let version = version_of(release.clone())?;
        let gated = !version.is_null()
            && to_number(&compare_versions(version.clone(), gate.clone())?) >= 0.0;
        let mut row = Map::new();
        row.insert("release".to_string(), release);
        row.insert("version".to_string(), version);
        row.insert("users".to_string(), crate::js::number(users));
        row.insert("sessions".to_string(), crate::js::number(sessions));
        row.insert("gated".to_string(), Value::Bool(gated));
        rows.push(row);
    }
    let sum = |pred: &dyn Fn(&Map<String, Value>) -> bool, field: &str| -> f64 {
        rows.iter()
            .filter(|r| pred(r))
            .map(|r| to_number(r.get(field).unwrap_or(&Value::Null)))
            .fold(0.0, |s, n| s + n)
    };
    let total_users = sum(&|_| true, "users");
    let total_sessions = sum(&|_| true, "sessions");
    let gated_users = sum(&|r| r.get("gated") == Some(&Value::Bool(true)), "users");
    let gated_sessions = sum(&|r| r.get("gated") == Some(&Value::Bool(true)), "sessions");
    let unknown_users = sum(&|r| r.get("version").is_some_and(|v| v.is_null()), "users");
    rows.sort_by(|a, b| {
        let d1 = to_number(b.get("users").unwrap_or(&Value::Null))
            - to_number(a.get("users").unwrap_or(&Value::Null));
        let d = if d1 != 0.0 && !d1.is_nan() {
            d1
        } else {
            to_number(b.get("sessions").unwrap_or(&Value::Null))
                - to_number(a.get("sessions").unwrap_or(&Value::Null))
        };
        if d.is_nan() {
            std::cmp::Ordering::Equal
        } else if d < 0.0 {
            std::cmp::Ordering::Less
        } else if d > 0.0 {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    });
    let mut out = Map::new();
    out.insert(
        "rows".to_string(),
        Value::Array(rows.into_iter().map(Value::Object).collect()),
    );
    out.insert("gateVersion".to_string(), gate);
    out.insert("users".to_string(), serde_json::json!({"gated": crate::js::number(gated_users), "total": crate::js::number(total_users)}));
    out.insert("sessions".to_string(), serde_json::json!({"gated": crate::js::number(gated_sessions), "total": crate::js::number(total_sessions)}));
    out.insert("unknownUsers".to_string(), crate::js::number(unknown_users));
    out.insert(
        "share".to_string(),
        if total_users > 0.0 {
            crate::js::number(gated_users / total_users)
        } else {
            Value::Null
        },
    );
    out.insert(
        "shareBySession".to_string(),
        if total_sessions > 0.0 {
            crate::js::number(gated_sessions / total_sessions)
        } else {
            Value::Null
        },
    );
    Ok(Value::Object(out))
}
/// Port of `staleLeader` (`release-uptake.mjs:138`).
pub fn stale_leader(summary: Value) -> Result<Value, String> {
    let rows_raw = prop_strict(&summary, "rows")?;
    let rows: Vec<Value> = match &rows_raw {
        Value::Array(items) => items.clone(),
        _ => return Err("TypeError: summary.rows.filter is not a function".to_string()),
    };
    let mut ungated: Vec<Value> = Vec::new();
    for r in &rows {
        let gated = prop_strict(r, "gated")?;
        if js_truthy(&gated) {
            continue;
        }
        if to_number(&prop_strict(r, "users")?) > 0.0 {
            ungated.push(r.clone());
        }
    }
    if ungated.is_empty() {
        return Ok(Value::Null);
    }
    let users_obj = prop_strict(&summary, "users")?;
    let total = prop_strict(&users_obj, "total")?;
    if !js_truthy(&total) {
        return Ok(Value::Null);
    }
    let top = &ungated[0];
    let version_raw = prop_loose(top, "version");
    let version = if version_raw.is_null() || crate::js::is_undefined(&version_raw) {
        Value::String("unknown".to_string())
    } else {
        version_raw
    };
    let top_users = prop_loose(top, "users");
    let mut out = Map::new();
    out.insert("version".to_string(), version);
    out.insert("users".to_string(), top_users.clone());
    out.insert(
        "share".to_string(),
        crate::js::number(to_number(&top_users) / to_number(&total)),
    );
    Ok(Value::Object(out))
}
/// Port of `dailySeries` (`release-uptake.mjs:188`).
pub fn daily_series(sessions_json: Value, gate_version: Value) -> Result<Value, String> {
    let gate = gate_version_value(&gate_version);
    let intervals_raw = nn(get_opt(&sessions_json, "intervals"));
    let intervals: Vec<Value> = match &intervals_raw {
        Value::Array(items) => items.clone(),
        Value::Null => Vec::new(),
        _ => return Err("TypeError: intervals.map is not a function".to_string()),
    };
    if intervals.is_empty() {
        return Ok(Value::Array(vec![]));
    }
    let groups_raw = nn(get_opt(&sessions_json, "groups"));
    let groups: Vec<Value> = match &groups_raw {
        Value::Array(items) => items.clone(),
        Value::Null => Vec::new(),
        Value::String(text) => text.chars().map(|c| Value::String(c.to_string())).collect(),
        _ => return Err("TypeError: groups is not iterable".to_string()),
    };
    let mut out = Vec::new();
    for (i, iso) in intervals.iter().enumerate() {
        let mut gated = 0f64;
        let mut total = 0f64;
        for g in &groups {
            let release = release_of(g);
            let version = version_of(release)?;
            let series_val = get_opt(g, "series");
            let by_series = get_opt(&series_val, "count_unique(user)");
            let elem = prop_loose(&by_series, &i.to_string());
            let n = if elem.is_null() || crate::js::is_undefined(&elem) {
                0.0
            } else {
                to_number(&elem)
            };
            total += n;
            if !version.is_null() && to_number(&compare_versions(version, gate.clone())?) >= 0.0 {
                gated += n;
            }
        }
        let date = match iso {
            Value::String(s) => {
                crate::js::utf16_string(&s.encode_utf16().take(10).collect::<Vec<_>>())
                    .as_str()
                    .unwrap_or_default()
                    .to_string()
            }
            Value::Null => {
                return Err(
                    "TypeError: Cannot read properties of null (reading 'slice')".to_string(),
                );
            }
            value if crate::js::is_undefined(value) => {
                return Err(
                    "TypeError: Cannot read properties of undefined (reading 'slice')".to_string(),
                );
            }
            _ => return Err("TypeError: iso.slice is not a function".to_string()),
        };
        let mut row = Map::new();
        row.insert("date".to_string(), Value::String(date));
        row.insert("gated".to_string(), crate::js::number(gated));
        row.insert("total".to_string(), crate::js::number(total));
        row.insert(
            "share".to_string(),
            if total > 0.0 {
                crate::js::number(gated / total)
            } else {
                Value::Null
            },
        );
        out.push(Value::Object(row));
    }
    Ok(Value::Array(out))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn version_compare_and_share() {
        assert_eq!(
            version_of(json!("opencode-mobile@0.4.14")).unwrap(),
            json!("0.4.14")
        );
        assert_eq!(
            compare_versions(json!("0.4.9"), json!("0.4.10")).unwrap(),
            json!(-1)
        );
    }
}
