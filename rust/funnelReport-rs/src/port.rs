//! Rust port of the pure exports of `funnel-report.mjs`: `eventUsers` and
//! `pct`. The PostHog fetch and report printing stay in JS.
#![forbid(unsafe_code)]

use serde_json::{Map, Value};

fn elem_string(i: &Value) -> String {
    match i {
        Value::Null => String::new(),
        v if crate::js::is_undefined(v) => String::new(),
        v => js_string(v),
    }
}

fn bigint_marker(v: &Value) -> Option<&str> {
    match v {
        Value::Object(map) if map.len() == 1 => map.get("$bigint").and_then(Value::as_str),
        _ => None,
    }
}

/// JS `String(value)` for bridge values.
fn js_string(v: &Value) -> String {
    if let Some(n) = crate::js::as_number(v) {
        return crate::js::number_to_string(n);
    }
    if let Some(b) = bigint_marker(v) {
        return b.to_string();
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
    if let Some(b) = bigint_marker(v) {
        return b.parse().unwrap_or(f64::NAN);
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

/// JS `Number.prototype.toFixed(1)`: exact decimal rounding of the binary
/// value, halves away from zero (larger digit), `String(x)` above 1e21.
fn js_to_fixed_1(x: f64) -> String {
    if x.is_nan() {
        return "NaN".to_string();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Infinity" } else { "-Infinity" }.to_string();
    }
    if x.abs() >= 1e21 {
        return crate::js::number_to_string(x);
    }
    let sign = if x < 0.0 { "-" } else { "" };
    let bits = x.abs().to_bits();
    let raw_exp = ((bits >> 52) & 0x7FF) as i32;
    let frac = bits & ((1u64 << 52) - 1);
    let (mantissa, exp): (u128, i32) = if raw_exp == 0 {
        (frac as u128, -1074)
    } else {
        (((frac | (1u64 << 52)) as u128), raw_exp - 1075)
    };
    let scaled = mantissa * 10;
    let n: u128 = if exp >= 0 {
        scaled << exp as u32
    } else {
        let shift = (-exp) as u32;
        if shift > 127 {
            0
        } else {
            let divisor: u128 = 1 << shift;
            let q = scaled / divisor;
            let r = scaled % divisor;
            if r * 2 >= divisor { q + 1 } else { q }
        }
    };
    format!("{sign}{}.{}", n / 10, n % 10)
}

/// Canonical array-index key (`"0"`..`"4294967294"`, no leading zeros).
fn array_index(key: &str) -> Option<u32> {
    if key.is_empty() || !key.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if key.len() > 1 && key.starts_with('0') {
        return None;
    }
    let n: u32 = key.parse().ok()?;
    (n < u32::MAX).then_some(n)
}

/// Port of `eventUsers` (`funnel-report.mjs:48`).
pub fn event_users(rows: Value) -> Result<Value, String> {
    let items: Vec<Value> = match &rows {
        Value::Array(list) => list.clone(),
        Value::String(text) => text.chars().map(|c| Value::String(c.to_string())).collect(),
        _ => return Err("TypeError: rows is not iterable".to_string()),
    };
    let mut entries: Vec<(String, f64)> = Vec::new();
    for item in &items {
        // `const [event, , users] = row`
        let (event, users) = match item {
            Value::Array(list) => (
                list.first().cloned().unwrap_or_else(crate::js::undefined),
                list.get(2).cloned().unwrap_or_else(crate::js::undefined),
            ),
            Value::String(text) => {
                let mut chars = text.chars();
                let event = chars
                    .next()
                    .map_or_else(crate::js::undefined, |c| Value::String(c.to_string()));
                let users = chars
                    .nth(1)
                    .map_or_else(crate::js::undefined, |c| Value::String(c.to_string()));
                (event, users)
            }
            _ => return Err("TypeError: row is not iterable".to_string()),
        };
        let key = js_string(&event);
        let value = to_number(&users);
        match entries.iter_mut().find(|(k, _)| *k == key) {
            Some((_, v)) => *v = value,
            None => entries.push((key, value)),
        }
    }
    // JS object key order: array-index keys ascending first, then insertion order.
    let mut indexed: Vec<(u32, usize)> = entries
        .iter()
        .enumerate()
        .filter_map(|(i, (k, _))| array_index(k).map(|n| (n, i)))
        .collect();
    indexed.sort();
    let mut out = Map::new();
    for &(_, i) in &indexed {
        let (k, v) = &entries[i];
        out.insert(k.clone(), crate::js::number(*v));
    }
    for (k, v) in &entries {
        if array_index(k).is_none() {
            out.insert(k.clone(), crate::js::number(*v));
        }
    }
    Ok(Value::Object(out))
}

/// Whether a `$bigint` decimal string denotes a value `> 0`.
fn bigint_positive(s: &str) -> bool {
    let t = s.trim();
    !t.starts_with('-') && t.bytes().any(|b| (b'1'..=b'9').contains(&b))
}

/// Port of `pct` (`funnel-report.mjs:53`).
pub fn pct(n: Value, d: Value) -> Result<Value, String> {
    // A BigInt operand throws when mixed with Number arithmetic, but the
    // `d > 0` comparison itself works across the two types.
    if let Some(bd) = bigint_marker(&d) {
        if bigint_positive(bd) {
            return Err(
                "TypeError: Cannot mix BigInt and other types, use explicit conversions"
                    .to_string(),
            );
        }
        return Ok(Value::String("—".to_string()));
    }
    let divisor = to_number(&d);
    if divisor > 0.0 {
        if bigint_marker(&n).is_some() {
            return Err(
                "TypeError: Cannot mix BigInt and other types, use explicit conversions"
                    .to_string(),
            );
        }
        let value = (100.0 * to_number(&n)) / divisor;
        Ok(Value::String(format!("{}%", js_to_fixed_1(value))))
    } else {
        Ok(Value::String("—".to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_one_ties_up() {
        assert_eq!(js_to_fixed_1(6.25), "6.3");
        assert_eq!(js_to_fixed_1(2.25), "2.3");
        assert_eq!(js_to_fixed_1(0.15), "0.1");
        assert_eq!(js_to_fixed_1(-0.0), "0.0");
    }
}
