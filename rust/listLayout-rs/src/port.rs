//! Rust port of `list-layout.ts` metric helpers. `buildMessageRows` was not
//! bridged (callback + Map cache identity semantics) and stays in JS.
#![forbid(unsafe_code)]

use serde_json::{Map, Value};

const HEIGHT_EPSILON_PX: f64 = 1.5;
const FALLBACK_MESSAGE_HEIGHT_PX: f64 = 120.0;

fn prop_loose(v: &Value, name: &str) -> Value {
    match v {
        Value::Object(map) => map.get(name).cloned().unwrap_or_else(crate::js::undefined),
        Value::Array(items) => {
            if name == "length" {
                Value::Number(items.len().into())
            } else {
                crate::js::undefined()
            }
        }
        Value::String(s) if name == "length" => Value::Number(s.encode_utf16().count().into()),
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
    if let Some(n) = crate::js::as_number(v) {
        return n;
    }
    match v {
        Value::Bool(b) => f64::from(u8::from(*b)),
        Value::Null => 0.0,
        Value::String(s) => {
            let t = s.trim_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}');
            if t.is_empty() {
                0.0
            } else if let Some(hex) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
                i64::from_str_radix(hex, 16).map_or(f64::NAN, |n| n as f64)
            } else {
                t.parse().unwrap_or(f64::NAN)
            }
        }
        Value::Array(a) => {
            let joined = a
                .iter()
                .map(|i| match i {
                    Value::Null => String::new(),
                    v if crate::js::is_undefined(v) => String::new(),
                    v => crate::js::number_to_string(crate::js::as_number(v).unwrap_or(f64::NAN)),
                })
                .collect::<Vec<_>>()
                .join(",");
            to_number(&Value::String(joined))
        }
        _ => f64::NAN,
    }
}

/// JS `+` for the number/string values the layout table accumulates.
fn js_add(a: &Value, b: &Value) -> Value {
    if matches!(a, Value::String(_)) || matches!(b, Value::String(_)) {
        let sa = match a {
            Value::String(s) => s.clone(),
            v => crate::js::number_to_string(to_number(v)),
        };
        let sb = match b {
            Value::String(s) => s.clone(),
            v => crate::js::number_to_string(to_number(v)),
        };
        return Value::String(format!("{sa}{sb}"));
    }
    crate::js::number(to_number(a) + to_number(b))
}

/// `$map` marker pairs of a JS Map argument, if that is what crossed.
fn map_pairs(v: &Value) -> Option<&Vec<Value>> {
    match v {
        Value::Object(map) if map.len() == 1 => match map.get("$map") {
            Some(Value::Array(pairs)) => Some(pairs),
            _ => None,
        },
        _ => None,
    }
}

fn map_get<'a>(map: &'a Value, key: &str) -> Option<&'a Value> {
    let pairs = map_pairs(map)?;
    pairs.iter().find_map(|pair| match pair {
        Value::Array(entries)
            if entries.len() >= 2 && entries[0] == Value::String(key.to_string()) =>
        {
            Some(&entries[1])
        }
        _ => None,
    })
}

/// Port of `recordMeasuredHeight` (`list-layout.ts:96`).
pub fn record_measured_height(
    cache: &mut Value,
    id: String,
    height: f64,
    epsilon: Option<f64>,
) -> Result<bool, String> {
    if !height.is_finite() || height <= 0.0 {
        return Ok(false);
    }
    let quantized = crate::js::math_round(height);
    if quantized <= 0.0 {
        return Ok(false);
    }
    let epsilon = epsilon.unwrap_or(HEIGHT_EPSILON_PX);
    // `cache.get` on a non-Map throws in JS.
    if map_pairs(cache).is_none() {
        return Err("TypeError: cache.get is not a function".to_string());
    }
    if let Some(prev) = map_get(cache, &id)
        && (to_number(prev) - quantized).abs() <= epsilon
    {
        return Ok(false);
    }
    let pairs = match cache {
        Value::Object(map) => match map.get_mut("$map") {
            Some(Value::Array(pairs)) => pairs,
            _ => return Err("TypeError: cache.get is not a function".to_string()),
        },
        _ => return Err("TypeError: cache.get is not a function".to_string()),
    };
    match pairs.iter_mut().find(|pair| {
        matches!(pair, Value::Array(entries) if entries.len() >= 2 && entries[0] == Value::String(id.clone()))
    }) {
        Some(Value::Array(entries)) => {
            entries[1] = crate::js::number(quantized);
        }
        _ => pairs.push(Value::Array(vec![
            Value::String(id),
            crate::js::number(quantized),
        ])),
    }
    Ok(true)
}

/// Port of `buildLayoutTable` (`list-layout.ts:135`).
pub fn build_layout_table(
    ids: Vec<String>,
    heights: Value,
    leading_offset: f64,
    fallback_estimate: Option<f64>,
) -> Result<Value, String> {
    let estimate = fallback_estimate.unwrap_or(FALLBACK_MESSAGE_HEIGHT_PX);
    if map_pairs(&heights).is_none() {
        return Err("TypeError: heights.get is not a function".to_string());
    }
    let mut lengths: Vec<Value> = Vec::new();
    let mut offsets: Vec<Value> = Vec::new();
    let mut offset =
        Value::Number(serde_json::Number::from_f64(leading_offset).unwrap_or_else(|| 0.into()));
    if !leading_offset.is_finite() {
        offset = crate::js::number(leading_offset);
    }
    for id in &ids {
        let cached = map_get(&heights, id);
        let length = match cached {
            Some(v) if !crate::js::is_undefined(v) && to_number(v) > 0.0 => v.clone(),
            _ => crate::js::number(estimate),
        };
        lengths.push(length.clone());
        offsets.push(offset.clone());
        offset = js_add(&offset, &length);
    }
    let total = to_number(&offset) - leading_offset;
    let mut out = Map::new();
    out.insert("lengths".to_string(), Value::Array(lengths));
    out.insert("offsets".to_string(), Value::Array(offsets));
    out.insert("estimate".to_string(), crate::js::number(estimate));
    out.insert("totalLength".to_string(), crate::js::number(total));
    Ok(Value::Object(out))
}

fn table_parts(table: &Value) -> Result<(Vec<Value>, Vec<Value>, Value), String> {
    let lengths = prop_strict(table, "lengths")?;
    let offsets = prop_strict(table, "offsets")?;
    let estimate = prop_loose(table, "estimate");
    let as_items = |v: &Value| -> Vec<Value> {
        match v {
            Value::Array(items) => items.clone(),
            _ => Vec::new(),
        }
    };
    Ok((as_items(&lengths), as_items(&offsets), estimate))
}

fn at(items: &[Value], index: f64) -> Value {
    if index.fract() == 0.0 && index >= 0.0 && (index as usize) < items.len() {
        items[index as usize].clone()
    } else {
        crate::js::undefined()
    }
}

/// Port of `layoutForIndex` (`list-layout.ts:156`).
pub fn layout_for_index(table: Value, index: f64) -> Result<Value, String> {
    let lengths_raw = prop_strict(&table, "lengths")?;
    let count = match &lengths_raw {
        Value::Array(items) => items.len() as f64,
        Value::String(s) => s.encode_utf16().count() as f64,
        _ => f64::NAN,
    };
    let estimate = prop_loose(&table, "estimate");
    let mut out = Map::new();
    if count == 0.0 || index < 0.0 {
        out.insert("length".to_string(), estimate);
        out.insert("offset".to_string(), Value::Number(0.into()));
        out.insert("index".to_string(), crate::js::number(index));
        return Ok(Value::Object(out));
    }
    let (lengths, offsets, _) = table_parts(&table)?;
    if index >= count {
        let extra = index - count + 1.0;
        let last = (count - 1.0) as usize;
        let base = to_number(&offsets[last]) + to_number(&lengths[last]);
        let offset = base + (extra - 1.0) * to_number(&estimate);
        out.insert("length".to_string(), estimate);
        out.insert("offset".to_string(), crate::js::number(offset));
        out.insert("index".to_string(), crate::js::number(index));
        return Ok(Value::Object(out));
    }
    out.insert("length".to_string(), at(&lengths, index));
    out.insert("offset".to_string(), at(&offsets, index));
    out.insert("index".to_string(), crate::js::number(index));
    Ok(Value::Object(out))
}

/// Port of `indexAtOffset` (`list-layout.ts:180`).
pub fn index_at_offset(table: Value, offset: f64) -> Result<f64, String> {
    let lengths_raw = prop_strict(&table, "lengths")?;
    let count = match &lengths_raw {
        Value::Array(items) => items.len(),
        Value::String(s) => s.encode_utf16().count(),
        _ => 0,
    };
    if count == 0 {
        return Ok(0.0);
    }
    let (lengths, offsets, _) = table_parts(&table)?;
    let mut lo: i64 = 0;
    let mut hi: i64 = count as i64 - 1;
    let mut found: i64 = count as i64 - 1;
    while lo <= hi {
        let mid = (lo + hi) >> 1;
        let end = to_number(&at(&offsets, mid as f64)) + to_number(&at(&lengths, mid as f64));
        if end > offset {
            found = mid;
            hi = mid - 1;
        } else {
            lo = mid + 1;
        }
    }
    Ok(found as f64)
}

/// Port of `anchorOffsetDelta` (`list-layout.ts:206`).
pub fn anchor_offset_delta(
    prev_ids: Vec<String>,
    prev_table: Value,
    next_ids: Vec<String>,
    next_table: Value,
    anchor_id: String,
) -> Result<Value, String> {
    let prev_index = prev_ids.iter().position(|id| id == &anchor_id);
    let next_index = next_ids.iter().position(|id| id == &anchor_id);
    let (Some(prev_index), Some(next_index)) = (prev_index, next_index) else {
        return Ok(Value::Null);
    };
    let (_, prev_offsets, _) = table_parts(&prev_table)?;
    let (_, next_offsets, _) = table_parts(&next_table)?;
    let delta = to_number(&at(&next_offsets, next_index as f64))
        - to_number(&at(&prev_offsets, prev_index as f64));
    Ok(crate::js::number(delta))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_and_heights() {
        let mut cache = serde_json::json!({"$map": []});
        assert!(record_measured_height(&mut cache, "a".into(), 100.0, None).unwrap());
        assert!(!record_measured_height(&mut cache, "a".into(), 100.4, None).unwrap());
        let out = build_layout_table(
            vec!["a".into()],
            serde_json::json!({"$map": [["a", 50]]}),
            10.0,
            None,
        )
        .unwrap();
        assert_eq!(out["totalLength"], 50);
    }
}
