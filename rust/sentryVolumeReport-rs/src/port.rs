//! Rust port of the pure exports of `sentry-volume-report.mjs`:
//! `parseRolloutHistory`, `gateRollout`, `classifyWindow`. The Sentry API
//! calls and report rendering stay in JS. The env-derived
//! `GATE_FIRST_VERSION_CODE` uses its default (150) in the port.
//!
//! Dates cross the bridge as `{"$date": "<toISOString>"}` markers, matching
//! how the binding encodes JS `Date` values.
#![forbid(unsafe_code)]

use serde_json::{Map, Value};

const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;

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

/// JS `Number(value)`; a `$date` marker converts through its ms value.
fn to_number(v: &Value) -> f64 {
    if let Some(n) = crate::js::as_number(v) {
        return n;
    }
    match v {
        Value::Bool(b) => f64::from(u8::from(*b)),
        Value::Null => 0.0,
        Value::Object(map) if date_marker(map).is_some() => date_marker_ms(map),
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

fn date_marker(map: &Map<String, Value>) -> Option<&str> {
    if map.len() == 1 {
        map.get("$date").and_then(Value::as_str)
    } else {
        None
    }
}

fn date_marker_ms(map: &Map<String, Value>) -> f64 {
    date_marker(map).map_or(f64::NAN, date_parse_iso_ms)
}

fn canonical_index(key: &str) -> Option<usize> {
    let n: usize = key.parse().ok()?;
    (key.bytes().all(|b| b.is_ascii_digit()) && (key.len() == 1 || !key.starts_with('0')))
        .then_some(n)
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
        Value::String(text) => {
            if name == "length" {
                Value::Number(text.encode_utf16().count().into())
            } else {
                match canonical_index(name).and_then(|i| text.encode_utf16().nth(i)) {
                    Some(u) => crate::js::utf16_string(&[u]),
                    None => crate::js::undefined(),
                }
            }
        }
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

fn take_digits(s: &str, min: usize, max: usize) -> Option<(&str, &str)> {
    let count = s.bytes().take_while(|b| b.is_ascii_digit()).count();
    if count < min {
        return None;
    }
    Some(s.split_at(count.min(max)))
}

/// JS `Date.parse(text)` for ISO 8601 strings; `NaN` when unparseable.
fn date_parse_iso_ms(text: &str) -> f64 {
    let s = text.trim_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}');
    if s.is_empty() {
        return f64::NAN;
    }
    let (sign, rest) = match s.strip_prefix('-') {
        Some(r) => (-1i64, r),
        None => (1i64, s.strip_prefix('+').unwrap_or(s)),
    };
    let (year_digits, rest) = match take_digits(rest, 4, usize::MAX) {
        Some(pair) => pair,
        None => {
            return match take_digits(rest, 1, usize::MAX) {
                Some((digits, "")) => {
                    let year: i64 = digits.parse().unwrap_or(0) * sign;
                    days_from_civil(year, 1, 1) as f64 * 86_400_000.0
                }
                _ => f64::NAN,
            };
        }
    };
    let year: i64 = year_digits.parse().unwrap_or(0) * sign;
    let mut rest = rest;
    let mut month: i64 = 1;
    let mut day: i64 = 1;
    if let Some(after) = rest.strip_prefix('-') {
        match take_digits(after, 2, 2) {
            Some((digits, tail)) => {
                month = digits.parse().unwrap_or(0);
                rest = tail;
                if let Some(after_day) = rest.strip_prefix('-') {
                    match take_digits(after_day, 2, 2) {
                        Some((digits, tail)) => {
                            day = digits.parse().unwrap_or(0);
                            rest = tail;
                        }
                        None => return f64::NAN,
                    }
                }
            }
            None => return f64::NAN,
        }
    }
    if !(1..=12).contains(&month) {
        return f64::NAN;
    }
    let midnight = (days_from_civil(year, month, 1) + (day - 1)) as f64 * 86_400_000.0;
    if rest.is_empty() {
        return midnight;
    }
    let time = match rest.strip_prefix(['T', 't', ' ']) {
        Some(t) => t,
        None => return f64::NAN,
    };
    let (hour_s, time) = match take_digits(time, 2, 2) {
        Some(pair) => pair,
        None => return f64::NAN,
    };
    let hour: i64 = hour_s.parse().unwrap_or(0);
    let mut time = match time.strip_prefix(':') {
        Some(t) => t,
        None => return f64::NAN,
    };
    let (min_s, tail) = match take_digits(time, 2, 2) {
        Some(pair) => pair,
        None => return f64::NAN,
    };
    let minute: i64 = min_s.parse().unwrap_or(0);
    time = tail;
    let mut second: i64 = 0;
    let mut millis: i64 = 0;
    if let Some(after) = time.strip_prefix(':') {
        match take_digits(after, 2, 2) {
            Some((digits, tail)) => {
                second = digits.parse().unwrap_or(0);
                time = tail;
            }
            None => return f64::NAN,
        }
    }
    if let Some(after) = time.strip_prefix('.') {
        match take_digits(after, 1, usize::MAX) {
            Some((digits, tail)) => {
                let mut frac = digits.to_string();
                frac.truncate(3);
                while frac.len() < 3 {
                    frac.push('0');
                }
                millis = frac.parse().unwrap_or(0);
                time = tail;
            }
            None => return f64::NAN,
        }
    }
    if hour > 24 || minute > 59 || second > 59 {
        return f64::NAN;
    }
    let mut offset_ms: i64 = 0;
    if !time.is_empty() && time != "Z" && time != "z" {
        let (osign, otail) = match time.strip_prefix('-') {
            Some(r) => (-1i64, r),
            None => (1i64, time.strip_prefix('+').unwrap_or(time)),
        };
        let (oh_s, otail) = match take_digits(otail, 2, 2) {
            Some(pair) => pair,
            None => return f64::NAN,
        };
        let oh: i64 = oh_s.parse().unwrap_or(0);
        let mut om: i64 = 0;
        let mut otail = otail;
        if let Some(after) = otail.strip_prefix(':') {
            match take_digits(after, 2, 2) {
                Some((digits, tail)) => {
                    om = digits.parse().unwrap_or(0);
                    otail = tail;
                }
                None => return f64::NAN,
            }
        } else if !otail.is_empty() {
            match take_digits(otail, 2, 2) {
                Some((digits, tail)) => {
                    om = digits.parse().unwrap_or(0);
                    otail = tail;
                }
                None => return f64::NAN,
            }
        }
        if !otail.is_empty() || oh > 23 || om > 59 {
            return f64::NAN;
        }
        offset_ms = osign * (oh * 3_600_000 + om * 60_000);
    }
    midnight + (hour * 3_600_000 + minute * 60_000 + second * 1_000 + millis - offset_ms) as f64
}

/// `Date.prototype.toISOString()` for an integral ms timestamp.
fn format_iso_ms(ms: i64) -> String {
    let days = ms.div_euclid(86_400_000);
    let rem = ms.rem_euclid(86_400_000);
    let (y, mo, d) = civil_from_days(days);
    let (h, mi, sec, millis) = (
        rem / 3_600_000,
        rem % 3_600_000 / 60_000,
        rem % 60_000 / 1_000,
        rem % 1_000,
    );
    let year = if (0..=9999).contains(&y) {
        format!("{y:04}")
    } else if y > 9999 {
        format!("+{y:06}")
    } else {
        format!("-{y:06}")
    };
    format!("{year}-{mo:02}-{d:02}T{h:02}:{mi:02}:{sec:02}.{millis:03}Z")
}

fn js_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}')
}

/// First run of ASCII digits in `s`, as JS `Number` would read it.
fn first_digit_run_number(s: &str) -> Option<f64> {
    let bytes = s.as_bytes();
    let start = bytes.iter().position(|b| b.is_ascii_digit())?;
    let end = start
        + bytes[start..]
            .iter()
            .take_while(|b| b.is_ascii_digit())
            .count();
    s[start..end].parse::<f64>().ok()
}

/// Leftmost match of `(\d{4}-\d{2}-\d{2})[ T](\d{2}:\d{2})` in `s`, as
/// (year, month, day, hour, minute) — the regex the source applies.
fn scan_rollout_date(s: &str) -> Option<(i64, i64, i64, i64, i64)> {
    let b: Vec<char> = s.chars().collect();
    let num = |from: usize, len: usize| -> Option<i64> {
        let digits: String = b.get(from..from + len)?.iter().collect();
        digits
            .bytes()
            .all(|c| c.is_ascii_digit())
            .then(|| digits.parse().ok())
            .flatten()
    };
    for i in 0..b.len() {
        let at = |idx: usize, ch: char| b.get(idx) == Some(&ch);
        if !(at(i + 4, '-') && at(i + 7, '-') && at(i + 13, ':')) {
            continue;
        }
        if !matches!(b.get(i + 10), Some(' ' | 'T')) {
            continue;
        }
        if let (Some(y), Some(mo), Some(d), Some(h), Some(mi)) = (
            num(i, 4),
            num(i + 5, 2),
            num(i + 8, 2),
            num(i + 11, 2),
            num(i + 14, 2),
        ) {
            return Some((y, mo, d, h, mi));
        }
    }
    None
}

/// Milliseconds of `new Date("YYYY-MM-DDT HH:MM:00Z")`, or `None` if invalid.
fn rollout_date_ms(y: i64, mo: i64, d: i64, h: i64, mi: i64) -> Option<i64> {
    if !(1..=12).contains(&mo) || !(1..=31).contains(&d) || mi > 59 {
        return None;
    }
    if h > 24 || (h == 24 && mi != 0) {
        return None;
    }
    let days = days_from_civil(y, mo, 1) + (d - 1);
    Some(days * 86_400_000 + h * 3_600_000 + mi * 60_000)
}

/// Port of `parseRolloutHistory` (`sentry-volume-report.mjs:83`).
pub fn parse_rollout_history(markdown: Value) -> Result<Value, String> {
    let text = js_string(&markdown);
    let mut rows: Vec<Value> = Vec::new();
    for line in text.split('\n') {
        if !js_trim(line).starts_with('|') {
            continue;
        }
        let raw_cells: Vec<&str> = line.split('|').collect();
        let cells: Vec<&str> = raw_cells
            .get(1..raw_cells.len().saturating_sub(1))
            .unwrap_or(&[])
            .iter()
            .map(|c| js_trim(c))
            .collect();
        if cells.len() < 4 {
            continue;
        }
        let version = cells[0];
        let mut version_chars = version.chars();
        let is_version = version_chars.next() == Some('v')
            && version_chars.next().is_some_and(|c| c.is_ascii_digit());
        if !is_version {
            continue;
        }
        let code_text: String = cells[2].chars().filter(|&c| c != '*').collect();
        let Some(version_code) = first_digit_run_number(&code_text) else {
            continue;
        };
        let Some((y, mo, d, h, mi)) = scan_rollout_date(cells[3]) else {
            continue;
        };
        let Some(ms) = rollout_date_ms(y, mo, d, h, mi) else {
            continue;
        };
        let mut row = Map::new();
        row.insert("version".to_string(), Value::String(version.to_string()));
        row.insert("versionCode".to_string(), crate::js::number(version_code));
        row.insert(
            "at".to_string(),
            serde_json::json!({"$date": format_iso_ms(ms)}),
        );
        rows.push(Value::Object(row));
    }
    Ok(Value::Array(rows))
}

/// JS `>=` for bridge values.
fn js_gte(a: &Value, b: &Value) -> bool {
    if let (Value::String(x), Value::String(y)) = (a, b) {
        return x.as_str() >= y.as_str();
    }
    to_number(a) >= to_number(b)
}

fn array_items(v: &Value) -> Result<Vec<Value>, String> {
    match v {
        Value::Array(items) => Ok(items.clone()),
        Value::Null => {
            Err("TypeError: Cannot read properties of null (reading 'filter')".to_string())
        }
        value if crate::js::is_undefined(value) => {
            Err("TypeError: Cannot read properties of undefined (reading 'filter')".to_string())
        }
        _ => Err("TypeError: rows.filter is not a function".to_string()),
    }
}

/// Port of `gateRollout` (`sentry-volume-report.mjs:106`).
pub fn gate_rollout(rows: Value, first_gated_version_code: Option<Value>) -> Result<Value, String> {
    let threshold = first_gated_version_code
        .filter(|v| !crate::js::is_undefined(v))
        .unwrap_or_else(|| Value::Number(150.into()));
    let items = array_items(&rows)?;
    let mut gated: Vec<Value> = Vec::new();
    for row in &items {
        let code = prop_strict(row, "versionCode")?;
        if js_gte(&code, &threshold) {
            gated.push(row.clone());
        }
    }
    crate::js::sort(&mut gated, |a, b| {
        to_number(&prop_loose(a, "at")) - to_number(&prop_loose(b, "at"))
    });
    Ok(gated.into_iter().next().unwrap_or(Value::Null))
}

/// `value.getTime()` where `value` must be a `$date` marker.
fn get_time_ms(v: &Value) -> Result<f64, String> {
    match v {
        Value::Object(map) => match date_marker(map) {
            Some(_) => Ok(date_marker_ms(map)),
            None => Err("TypeError: v.getTime is not a function".to_string()),
        },
        _ => Err("TypeError: v.getTime is not a function".to_string()),
    }
}

fn window_time(win: &Value, name: &str) -> Result<f64, String> {
    let raw = prop_strict(win, name)?;
    get_time_ms(&raw)
}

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

fn js_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        return f64::NAN;
    }
    if a < b {
        a
    } else if b < a {
        b
    } else if a == 0.0 && (a.is_sign_negative() || b.is_sign_negative()) {
        -0.0
    } else {
        a
    }
}

fn classify_result(phase: &str, fraction: Value, post_hours: Value) -> Value {
    let mut out = Map::new();
    out.insert("phase".to_string(), Value::String(phase.to_string()));
    out.insert("gatedFraction".to_string(), fraction);
    out.insert("postHours".to_string(), post_hours);
    Value::Object(out)
}

/// Port of `classifyWindow` (`sentry-volume-report.mjs:118`).
pub fn classify_window(win: Value, rollout_at: Value) -> Result<Value, String> {
    if !js_truthy(&rollout_at) {
        return Ok(classify_result("unknown", Value::Null, Value::Null));
    }
    let start = window_time(&win, "start")?;
    let end = window_time(&win, "end")?;
    let t = get_time_ms(&rollout_at)?;
    let post_ms = js_max(0.0, js_min(end, MAX_SAFE_INTEGER) - js_max(start, t));
    let gated_fraction = post_ms / (end - start);
    let post_hours = post_ms / 3_600_000.0;
    if end <= t {
        return Ok(classify_result(
            "pre",
            Value::Number(0.into()),
            Value::Number(0.into()),
        ));
    }
    if start >= t {
        return Ok(classify_result(
            "post",
            Value::Number(1.into()),
            crate::js::number(post_hours),
        ));
    }
    Ok(classify_result(
        "mixed",
        crate::js::number(gated_fraction),
        crate::js::number(post_hours),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rollout_table_and_window() {
        assert_eq!(
            rollout_date_ms(2026, 2, 30, 10, 0),
            rollout_date_ms(2026, 3, 2, 10, 0)
        );
        assert_eq!(format_iso_ms(1_786_717_320_000), "2026-08-14T14:22:00.000Z");
        assert_eq!(js_max(-0.0, 0.0), 0.0);
        assert!(js_max(-0.0, 0.0).is_sign_positive());
    }
}
