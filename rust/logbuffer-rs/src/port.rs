//! Rust port of `formatLogLines` (`logbuffer.ts`). The ring buffer itself
//! (`log`, `getLogEntries`, `clearLog`) stays in JS; an omitted `entries`
//! therefore formats as empty here.
#![forbid(unsafe_code)]

use serde_json::Value;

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

fn elem_string(i: &Value) -> String {
    match i {
        Value::Null => String::new(),
        v if crate::js::is_undefined(v) => String::new(),
        v => js_string(v),
    }
}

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

/// Days from 1970-01-01 to `y`-`m`-`d` (only the day count is needed here).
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

/// `new Date(ts).toISOString().slice(11, 23)` — RangeError on invalid dates.
fn time_slice(ts: f64) -> Result<String, String> {
    if !ts.is_finite() || ts.abs() > 8_640_000_000_000_000.0 {
        return Err("RangeError: Invalid time value".to_string());
    }
    let ms = ts.trunc() as i64;
    let days = ms.div_euclid(86_400_000);
    let rem = ms.rem_euclid(86_400_000);
    let _ = civil_from_days(days);
    Ok(format!(
        "{:02}:{:02}:{:02}.{:03}",
        rem / 3_600_000,
        rem % 3_600_000 / 60_000,
        rem % 60_000 / 1_000,
        rem % 1_000
    ))
}

/// Port of `formatLogLines` (`logbuffer.ts:47`).
pub fn format_log_lines(entries: Option<Vec<Value>>) -> Result<String, String> {
    let list = entries.unwrap_or_default();
    let mut lines: Vec<String> = Vec::new();
    for e in &list {
        let ts = prop_strict(e, "ts")?;
        let Some(ts_n) = crate::js::as_number(&ts) else {
            return Err("TypeError: ts is not a number".to_string());
        };
        let t = time_slice(ts_n)?;
        let level = prop_strict(e, "level")?;
        let Value::String(level_text) = &level else {
            return Err("TypeError: level.toUpperCase is not a function".to_string());
        };
        let upper: String = level_text.chars().flat_map(|c| c.to_uppercase()).collect();
        let padded = if upper.encode_utf16().count() < 5 {
            format!("{}{}", upper, " ".repeat(5 - upper.encode_utf16().count()))
        } else {
            upper
        };
        let tag = js_string(&prop_loose(e, "tag"));
        let message = js_string(&prop_loose(e, "message"));
        lines.push(format!("{t} {padded} [{tag}] {message}"));
    }
    Ok(lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_lines() {
        let out = format_log_lines(Some(vec![
            serde_json::json!({"ts": 0, "level": "info", "tag": "app", "message": "hi"}),
        ]))
        .unwrap();
        assert_eq!(out, "00:00:00.000 INFO  [app] hi");
        assert_eq!(format_log_lines(None).unwrap(), "");
    }
}
