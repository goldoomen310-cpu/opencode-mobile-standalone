//! Rust port of the pure exports of `play-version-share.mjs`:
//! `isPreApiSignupTag`, `latestDailyDate`, `addDays`, `fmtDate`,
//! `summarizeVersions`. Auth, fetch and printing stay in JS. The env-derived
//! `FIRST_API_SIGNUP_VERSION_CODE` uses its default (139) in the port.
#![forbid(unsafe_code)]

use serde_json::{Map, Value};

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

/// JS `String(value)` for bridge values.
fn js_string(v: &Value) -> String {
    if let Some(n) = crate::js::as_number(v) {
        return crate::js::number_to_string(n);
    }
    match v {
        Value::String(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        Value::Null => "null".to_string(),
        Value::Array(a) => a.iter().map(elem_string).collect::<Vec<_>>().join(","),
        v if crate::js::is_undefined(v) => "undefined".to_string(),
        _ => "[object Object]".to_string(),
    }
}

/// JS `Number(value)`.
fn to_number(v: &Value) -> f64 {
    if let Some(n) = crate::js::as_number(v) {
        return n;
    }
    match v {
        Value::Bool(b) => f64::from(u8::from(*b)),
        Value::Null => 0.0,
        Value::Object(_) => f64::NAN,
        Value::Array(a) => to_number(&Value::String(
            a.iter().map(elem_string).collect::<Vec<_>>().join(","),
        )),
        _ => {
            let s = js_string(v);
            let t = s.trim_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}');
            if t.is_empty() {
                0.0
            } else if let Some(hex) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
                i64::from_str_radix(hex, 16).map_or(f64::NAN, |n| n as f64)
            } else {
                t.parse().unwrap_or(f64::NAN)
            }
        }
    }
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

/// JS strict equality (`===`) for bridge values.
fn strict_eq(a: &Value, b: &Value) -> bool {
    match (crate::js::as_number(a), crate::js::as_number(b)) {
        (Some(x), Some(y)) => x == y,
        (Some(_), None) | (None, Some(_)) => false,
        (None, None) => match (a, b) {
            (Value::Null, Value::Null) => true,
            (Value::Bool(x), Value::Bool(y)) => x == y,
            (Value::String(x), Value::String(y)) => x == y,
            _ => crate::js::is_undefined(a) && crate::js::is_undefined(b),
        },
    }
}

/// JS `Math.max` (NaN propagates, signed zeros per spec).
fn js_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        return f64::NAN;
    }
    if a > b {
        a
    } else if b > a {
        b
    } else if a == 0.0 && a.is_sign_negative() && b.is_sign_negative() {
        -0.0
    } else {
        a.abs()
    }
}

/// Days from 1970-01-01 to `y`-`m`-`d` (Howard Hinnant's algorithm).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Inverse of `days_from_civil`.
fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// Port of `isPreApiSignupTag` (`play-version-share.mjs:105`).
pub fn is_pre_api_signup_tag(tag: Value) -> Result<Value, String> {
    let Value::String(text) = &tag else {
        return Err("TypeError: tag.replace is not a function".to_string());
    };
    let stripped = text.strip_prefix('v').unwrap_or(text);
    let part = |i: usize| -> f64 {
        match stripped.split('.').nth(i) {
            Some(s) => {
                let n = to_number(&Value::String(s.to_string()));
                if n != 0.0 && !n.is_nan() { n } else { 0.0 }
            }
            None => 0.0,
        }
    };
    let (major, minor, patch) = (part(0), part(1), part(2));
    let result = if major != 0.0 {
        major < 0.0
    } else if minor != 4.0 {
        minor < 4.0
    } else {
        patch < 8.0
    };
    Ok(Value::Bool(result))
}

/// Port of `latestDailyDate` (`play-version-share.mjs:191`).
pub fn latest_daily_date(metric_set: Value) -> Result<Value, String> {
    if metric_set.is_null() || crate::js::is_undefined(&metric_set) {
        return Err(
            "TypeError: Cannot read properties of null (reading 'freshnessInfo')".to_string(),
        );
    }
    let info = prop_loose(&metric_set, "freshnessInfo");
    let raw = if info.is_null() || crate::js::is_undefined(&info) {
        crate::js::undefined()
    } else {
        prop_loose(&info, "freshnesses")
    };
    let items: Vec<Value> = if js_truthy(&raw) {
        match &raw {
            Value::Array(items) => items.clone(),
            _ => return Err("TypeError: freshnesses.find is not a function".to_string()),
        }
    } else {
        Vec::new()
    };
    let mut daily: Option<Value> = None;
    for f in &items {
        let period = prop_strict(f, "aggregationPeriod")?;
        if strict_eq(&period, &Value::String("DAILY".to_string())) {
            daily = Some(f.clone());
            break;
        }
    }
    let Some(daily) = daily else {
        return Ok(Value::Null);
    };
    let end = prop_loose(&daily, "latestEndTime");
    if !js_truthy(&end) {
        return Ok(Value::Null);
    }
    let mut out = Map::new();
    out.insert("year".to_string(), prop_loose(&end, "year"));
    out.insert("month".to_string(), prop_loose(&end, "month"));
    out.insert("day".to_string(), prop_loose(&end, "day"));
    Ok(Value::Object(out))
}

fn nan_date() -> Value {
    let mut out = Map::new();
    for key in ["year", "month", "day"] {
        out.insert(key.to_string(), crate::js::number(f64::NAN));
    }
    Value::Object(out)
}

/// Port of `addDays` (`play-version-share.mjs:198`).
pub fn add_days(arg0: Value, delta: Value) -> Result<Value, String> {
    if arg0.is_null() || crate::js::is_undefined(&arg0) {
        return Err(
            "TypeError: Cannot destructure property 'year' of 'null' as it is null.".to_string(),
        );
    }
    let year = to_number(&prop_loose(&arg0, "year"));
    let month = to_number(&prop_loose(&arg0, "month"));
    let day = to_number(&prop_loose(&arg0, "day"));
    if ![year, month, day].iter().all(|n| n.is_finite()) {
        return Ok(nan_date());
    }
    // JS `Date.UTC` truncates its fields and maps years 0..=99 onto 1900..=1999.
    let mut y = year.trunc() as i64;
    if (0..=99).contains(&y) {
        y += 1900;
    }
    let m0 = month.trunc() as i64 - 1;
    let d0 = day.trunc() as i64;
    let total_months = y * 12 + m0;
    let (ny, nm) = (total_months.div_euclid(12), total_months.rem_euclid(12) + 1);
    let base_days = days_from_civil(ny, nm, 1) + (d0 - 1);
    let (_, _, day_of_month) = civil_from_days(base_days);
    // `setUTCDate(getUTCDate() + delta)`: with a string (or array) delta the
    // `+` concatenates first; the result is then truncated to an integer day.
    let target_day = match &delta {
        Value::String(s) => to_number(&Value::String(format!("{day_of_month}{s}"))).trunc(),
        Value::Array(a) => {
            let joined = a.iter().map(elem_string).collect::<Vec<_>>().join(",");
            to_number(&Value::String(format!("{day_of_month}{joined}"))).trunc()
        }
        _ => (day_of_month as f64 + to_number(&delta)).trunc(),
    };
    if !target_day.is_finite() || target_day.abs() > 9.0e15 {
        return Ok(nan_date());
    }
    let result_days = base_days - day_of_month + target_day as i64;
    if result_days.abs() > 100_000_000 {
        return Ok(nan_date());
    }
    let (ry, rm, rd) = civil_from_days(result_days);
    let mut out = Map::new();
    out.insert("year".to_string(), crate::js::number(ry as f64));
    out.insert("month".to_string(), crate::js::number(rm as f64));
    out.insert("day".to_string(), crate::js::number(rd as f64));
    Ok(Value::Object(out))
}

fn pad2(s: String) -> String {
    let units = s.encode_utf16().count();
    if units < 2 {
        format!("{}{}", "0".repeat(2 - units), s)
    } else {
        s
    }
}

/// Port of `fmtDate` (`play-version-share.mjs:204`).
pub fn fmt_date(d: Value) -> Result<Value, String> {
    let year = prop_strict(&d, "year")?;
    let month = prop_strict(&d, "month")?;
    let day = prop_strict(&d, "day")?;
    Ok(Value::String(format!(
        "{}-{}-{}",
        js_string(&year),
        pad2(js_string(&month)),
        pad2(js_string(&day))
    )))
}

fn version_name(code: f64) -> &'static str {
    match code {
        119.0 | 120.0 | 123.0 => "0.4.1",
        126.0 => "0.4.2",
        127.0 | 128.0 | 129.0 | 130.0 => "0.4.3",
        132.0 | 133.0 | 134.0 | 135.0 | 136.0 => "0.4.5",
        137.0 => "0.4.6",
        138.0 => "0.4.7",
        139.0 => "0.4.8",
        141.0 => "0.4.9",
        142.0 => "0.4.10",
        143.0 => "0.4.11",
        146.0 => "0.4.12",
        149.0 => "0.4.13",
        150.0 | 151.0 => "0.4.14",
        _ => "unknown",
    }
}

fn find_by_field(items: &Value, field: &str, want: &str) -> Result<Option<Value>, String> {
    if items.is_null() || crate::js::is_undefined(items) {
        return Ok(None);
    }
    match items {
        Value::Array(list) => {
            for elem in list {
                let v = prop_strict(elem, field)?;
                if strict_eq(&v, &Value::String(want.to_string())) {
                    return Ok(Some(elem.clone()));
                }
            }
            Ok(None)
        }
        _ => Err("TypeError: array.find is not a function".to_string()),
    }
}

/// Port of `summarizeVersions` (`play-version-share.mjs:214`).
pub fn summarize_versions(
    rows: Value,
    first_api_signup_version_code: Option<Value>,
) -> Result<Value, String> {
    let threshold = first_api_signup_version_code
        .filter(|v| !crate::js::is_undefined(v))
        .unwrap_or_else(|| Value::Number(139.into()));
    let items: Vec<Value> = match &rows {
        Value::Array(list) => list.clone(),
        Value::String(text) => text.chars().map(|c| Value::String(c.to_string())).collect(),
        _ => return Err("TypeError: rows is not iterable".to_string()),
    };
    let mut peak: Vec<(f64, f64)> = Vec::new();
    for row in &items {
        let dims = prop_strict(row, "dimensions")?;
        let dim = find_by_field(&dims, "dimension", "versionCode")?;
        let code_raw = match &dim {
            Some(d) => {
                let v = prop_loose(d, "stringValue");
                if v.is_null() || crate::js::is_undefined(&v) {
                    prop_loose(d, "int64Value")
                } else {
                    v
                }
            }
            None => crate::js::undefined(),
        };
        let code = to_number(&code_raw);
        let metrics = prop_loose(row, "metrics");
        let metric = find_by_field(&metrics, "metric", "distinctUsers")?;
        let users = match &metric {
            Some(m) => {
                let dec = prop_loose(m, "decimalValue");
                let val = if dec.is_null() || crate::js::is_undefined(&dec) {
                    crate::js::undefined()
                } else {
                    prop_loose(&dec, "value")
                };
                if val.is_null() || crate::js::is_undefined(&val) {
                    0.0
                } else {
                    to_number(&val)
                }
            }
            None => 0.0,
        };
        if !code.is_finite() {
            continue;
        }
        // JS Map canonicalizes a -0 key to +0.
        let code = if code == 0.0 { 0.0 } else { code };
        match peak.iter_mut().find(|(k, _)| *k == code) {
            Some((_, peak_users)) => *peak_users = js_max(*peak_users, users),
            None => peak.push((code, js_max(0.0, users))),
        }
    }
    let threshold_n = to_number(&threshold);
    crate::js::sort(&mut peak, |a, b| b.1 - a.1);
    let versions: Vec<Value> = peak
        .iter()
        .map(|(code, users)| {
            let mut v = Map::new();
            v.insert("versionCode".to_string(), crate::js::number(*code));
            v.insert(
                "version".to_string(),
                Value::String(version_name(*code).to_string()),
            );
            v.insert("users".to_string(), crate::js::number(*users));
            v.insert(
                "canSignUpInApp".to_string(),
                Value::Bool(*code >= threshold_n),
            );
            Value::Object(v)
        })
        .collect();
    let total = peak.iter().map(|(_, u)| *u).fold(0.0, |s, u| s + u);
    let stale = peak
        .iter()
        .filter(|&(code, _)| {
            code.partial_cmp(&threshold_n)
                .is_none_or(|o| o == std::cmp::Ordering::Less)
        })
        .map(|(_, u)| *u)
        .fold(0.0, |s, u| s + u);
    let mut out = Map::new();
    out.insert("versions".to_string(), Value::Array(versions));
    out.insert("totalUsers".to_string(), crate::js::number(total));
    out.insert("staleUsers".to_string(), crate::js::number(stale));
    out.insert(
        "staleShare".to_string(),
        if total > 0.0 {
            crate::js::number(stale / total)
        } else {
            Value::Number(0.into())
        },
    );
    Ok(Value::Object(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_and_dates() {
        assert_eq!(
            is_pre_api_signup_tag(serde_json::json!("v0.4.7")).unwrap(),
            serde_json::json!(true)
        );
        assert_eq!(
            is_pre_api_signup_tag(serde_json::json!("v0.4.8")).unwrap(),
            serde_json::json!(false)
        );
        assert_eq!(version_name(151.0), "0.4.14");
        assert_eq!(version_name(999.0), "unknown");
    }
}
