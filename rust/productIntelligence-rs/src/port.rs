//! Rust port of `product-intelligence.mjs` pure function; the async GitHub/Sentry
//! collectors and the report renderer stay in JS.
//!
//! `Date.parse` is ported for the ISO 8601 forms the GitHub API returns
//! (date-only, date-time with `Z` or numeric offset, fractional seconds).
//! A zone-less date-time is read as UTC here; JS reads it as local time.
#![forbid(unsafe_code)]

use serde_json::{Map, Value};

const WEEK_MS: f64 = 604_800_000.0;
const SELF_WORKFLOW_PATH: &str = ".github/workflows/product-intelligence.yml";
const SELF_WORKFLOW_NAME: &str = "Daily Product Intelligence";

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

/// JS `String(value)` for the JSON-shaped values that cross the bridge.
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

/// JS `Number(value)` for the values that can arrive as `now`.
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

fn canonical_index(key: &str) -> Option<usize> {
    let n: usize = key.parse().ok()?;
    (key.bytes().all(|b| b.is_ascii_digit()) && (key.len() == 1 || !key.starts_with('0')))
        .then_some(n)
}

/// Property read that never throws: missing or inapplicable yields `undefined`.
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

fn take_digits(s: &str, min: usize, max: usize) -> Option<(&str, &str)> {
    let count = s.bytes().take_while(|b| b.is_ascii_digit()).count();
    if count < min {
        return None;
    }
    let n = count.min(max);
    Some(s.split_at(n))
}

/// JS `Date.parse(text)` for ISO 8601 strings; `NaN` when unparseable.
fn date_parse_ms(text: &str) -> f64 {
    let s = text.trim_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}');
    if s.is_empty() {
        return f64::NAN;
    }
    // Optional signed extended year, then 4+ digit year.
    let (sign, rest) = match s.strip_prefix('-') {
        Some(r) => (-1i64, r),
        None => (1i64, s.strip_prefix('+').unwrap_or(s)),
    };
    let (year_digits, rest) = match take_digits(rest, 4, usize::MAX) {
        Some(pair) => pair,
        None => {
            // A bare run of digits is read by JS as a year.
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
    if !time.is_empty() {
        if time == "Z" || time == "z" {
            // UTC designator: no shift.
        } else {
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
    }
    midnight + (hour * 3_600_000 + minute * 60_000 + second * 1_000 + millis - offset_ms) as f64
}

/// `Date.parse(value.created_at ?? "")` of one run, or an error when the run
/// itself is null/undefined (JS property read throws there).
fn created_at_ms(run: &Value) -> Result<f64, String> {
    if run.is_null() {
        return Err("TypeError: Cannot read properties of null (reading 'created_at')".to_string());
    }
    if crate::js::is_undefined(run) {
        return Err(
            "TypeError: Cannot read properties of undefined (reading 'created_at')".to_string(),
        );
    }
    let raw = prop_loose(run, "created_at");
    let text = if raw.is_null() || crate::js::is_undefined(&raw) {
        String::new()
    } else {
        js_string(&raw)
    };
    Ok(date_parse_ms(&text))
}

fn or_empty_string(v: &Value) -> String {
    if v.is_null() || crate::js::is_undefined(v) {
        String::new()
    } else {
        js_string(v)
    }
}

/// Port of `workflowFailures` (`product-intelligence.mjs:18`).
pub fn workflow_failures(runs: Value, now: Value, branch: Value) -> Result<Value, String> {
    let since = to_number(&now) - WEEK_MS;
    let run_items = match &runs {
        Value::Array(items) => items.clone(),
        Value::Null => {
            return Err("TypeError: Cannot read properties of null (reading 'filter')".to_string());
        }
        v if crate::js::is_undefined(v) => {
            return Err(
                "TypeError: Cannot read properties of undefined (reading 'filter')".to_string(),
            );
        }
        _ => return Err("TypeError: runs.filter is not a function".to_string()),
    };
    // `recent(runs, "created_at", since)`, then the conclusion/branch/self filter.
    let mut recent_runs: Vec<Value> = Vec::new();
    for run in &run_items {
        if created_at_ms(run)? >= since {
            let path = or_empty_string(&prop_loose(run, "path"));
            let path_head = path.split('@').next().unwrap_or_default();
            let name = or_empty_string(&prop_loose(run, "name"));
            let selected =
                !js_truthy(&branch) || strict_eq(&prop_loose(run, "head_branch"), &branch);
            if js_truthy(&prop_loose(run, "conclusion"))
                && selected
                && path_head != SELF_WORKFLOW_PATH
                && name != SELF_WORKFLOW_NAME
            {
                recent_runs.push(run.clone());
            }
        }
    }
    // Group by workflow_id, falling back to path, then name.
    let mut groups: Vec<(String, Vec<Value>)> = Vec::new();
    for run in &recent_runs {
        let key = ["workflow_id", "path", "name"]
            .iter()
            .filter_map(|field| {
                let v = prop_loose(run, field);
                (!v.is_null() && !crate::js::is_undefined(&v)).then(|| js_string(&v))
            })
            .next()
            .unwrap_or_else(|| "unknown".to_string());
        match groups.iter_mut().find(|(k, _)| *k == key) {
            Some((_, values)) => values.push(run.clone()),
            None => groups.push((key, vec![run.clone()])),
        }
    }
    let mut failed_runs_7d: i64 = 0;
    let mut active_failure_streaks: i64 = 0;
    for (_, values) in &mut groups {
        crate::js::sort(values, |left, right| {
            let parse = |run: &Value| created_at_ms(run).unwrap_or(f64::NAN);
            parse(right) - parse(left)
        });
        failed_runs_7d += values
            .iter()
            .filter(|run| {
                strict_eq(
                    &prop_loose(run, "conclusion"),
                    &Value::String("failure".to_string()),
                )
            })
            .count() as i64;
        let streak_end = values
            .iter()
            .position(|run| {
                !strict_eq(
                    &prop_loose(run, "conclusion"),
                    &Value::String("failure".to_string()),
                )
            })
            .unwrap_or(values.len());
        if streak_end >= 2 {
            active_failure_streaks += 1;
        }
    }
    let mut out = Map::new();
    out.insert(
        "failedRuns7d".to_string(),
        Value::Number(failed_runs_7d.into()),
    );
    out.insert(
        "activeFailureStreaks".to_string(),
        Value::Number(active_failure_streaks.into()),
    );
    Ok(Value::Object(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn date_parse_iso() {
        assert_eq!(date_parse_ms("2026-07-22T12:00:00Z"), 1_784_721_600_000.0);
        assert_eq!(date_parse_ms("2026-07-22"), 1_784_678_400_000.0);
        assert!(date_parse_ms("garbage").is_nan());
    }
}
