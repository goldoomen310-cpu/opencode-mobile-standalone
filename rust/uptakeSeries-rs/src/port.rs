//! Rust port of `uptake-series.mjs` store transforms (`loadStore`, `trend`,
//! `renderMarkdown`, and `main` stay in JS). JS spread/access/coercion
//! semantics reproduced over JSON values; clock reads JS `Date`.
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
fn num_marker(v: &Value) -> Option<f64> {
    let Value::Object(m) = v else { return None };
    m.get("$num")?.as_str()?.parse().ok()
}
fn elem_string(i: &Value) -> String {
    match i {
        Value::Null => String::new(),
        v if crate::js::is_undefined(v) => String::new(),
        v => js_string(v),
    }
}
fn js_string(v: &Value) -> String {
    if let Some(n) = num_marker(v) {
        return crate::js::number_to_string(n);
    }
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => crate::js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::Bool(b) => b.to_string(),
        Value::Null => "null".into(),
        Value::Array(a) => a.iter().map(elem_string).collect::<Vec<_>>().join(","),
        v if crate::js::is_undefined(v) => "undefined".into(),
        _ => "[object Object]".into(),
    }
}
fn to_number(v: &Value) -> f64 {
    if let Some(n) = num_marker(v) {
        return n;
    }
    match v {
        Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        Value::Bool(b) => f64::from(u8::from(*b)),
        Value::Null => 0.0,
        Value::Object(_) => f64::NAN,
        _ => {
            let s = js_string(v);
            let t = s.trim_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}');
            if t.is_empty() {
                0.0
            } else {
                t.parse().unwrap_or(f64::NAN)
            }
        }
    }
}
fn num_value(x: f64) -> Value {
    serde_json::Number::from_f64(x).map_or_else(
        || serde_json::json!({"$num": crate::js::number_to_string(x)}),
        Value::Number,
    )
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
fn object_keys(v: &Value) -> Vec<String> {
    match v {
        Value::Object(map) => map.keys().cloned().collect(),
        Value::Array(items) => (0..items.len()).map(|i| i.to_string()).collect(),
        Value::String(text) => (0..text.encode_utf16().count())
            .map(|i| i.to_string())
            .collect(),
        _ => Vec::new(),
    }
}
fn spread_entries(v: &Value) -> Vec<(String, Value)> {
    if crate::js::is_undefined(v) {
        return Vec::new();
    }
    object_keys(v)
        .into_iter()
        .map(|k| {
            let val = prop_loose(v, &k);
            (k, val)
        })
        .collect()
}
fn js_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    a.encode_utf16().cmp(b.encode_utf16())
}
fn js_sort(mut keys: Vec<String>) -> Vec<String> {
    keys.sort_by(|x, y| js_cmp(x, y));
    keys
}
fn now_iso() -> String {
    js_sys::Date::new_0()
        .to_iso_string()
        .as_string()
        .unwrap_or_default()
}
fn opts_field(opts: &Option<Value>, name: &str) -> Result<Value, String> {
    match opts {
        None => Ok(crate::js::undefined()),
        Some(Value::Null) => Err("TypeError: Cannot destructure property of null".to_string()),
        Some(value) => Ok(prop_loose(value, name)),
    }
}
fn observed_at(opts: &Option<Value>) -> Result<Value, String> {
    let observed = opts_field(opts, "observedAt")?;
    if observed.is_null() || crate::js::is_undefined(&observed) {
        Ok(Value::String(now_iso()))
    } else {
        Ok(observed)
    }
}
fn slice10(at: &Value) -> Result<String, String> {
    let text = match at {
        Value::String(s) => s.clone(),
        Value::Null => {
            return Err("TypeError: Cannot read properties of null (reading 'slice')".to_string());
        }
        value if crate::js::is_undefined(value) => {
            return Err(
                "TypeError: Cannot read properties of undefined (reading 'slice')".to_string(),
            );
        }
        _ => return Err("TypeError: at.slice is not a function".to_string()),
    };
    Ok(
        crate::js::utf16_string(&text.encode_utf16().take(10).collect::<Vec<_>>())
            .as_str()
            .unwrap_or_default()
            .to_string(),
    )
}
fn is_date(v: &Value) -> bool {
    let Value::String(s) = v else { return false };
    let b = s.as_bytes();
    b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b.iter()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
}
fn nn(v: Value) -> Value {
    match v {
        Value::Null => Value::Null,
        ref x if crate::js::is_undefined(x) => Value::Null,
        x => x,
    }
}
/// Port of `emptyStore` (`uptake-series.mjs:61`).
pub fn empty_store() -> Result<Value, String> {
    let mut store = Map::new();
    store.insert("schema".to_string(), Value::Number(1.into()));
    store.insert("gateVersion".to_string(), Value::Null);
    store.insert("days".to_string(), Value::Object(Map::new()));
    store.insert("snapshots".to_string(), Value::Object(Map::new()));
    Ok(Value::Object(store))
}
/// Port of `mergeDaily` (`uptake-series.mjs:74`).
pub fn merge_daily(store: Value, report: Value, arg2: Option<Value>) -> Result<Value, String> {
    let at = observed_at(&arg2)?;
    let today = slice10(&at)?;
    let days_value = prop_strict(&store, "days")?;
    let mut next: Map<String, Value> = spread_entries(&store).into_iter().collect();
    let mut days: Map<String, Value> = spread_entries(&days_value).into_iter().collect();
    let gate_version = prop_loose(&report, "gateVersion");
    if js_truthy(&gate_version) {
        next.insert("gateVersion".to_string(), gate_version);
    }
    let series = prop_loose(&report, "series");
    let series_values: Vec<Value> = if series.is_null() || crate::js::is_undefined(&series) {
        Vec::new()
    } else {
        match &series {
            Value::Array(items) => items.clone(),
            Value::String(text) => text.chars().map(|c| Value::String(c.to_string())).collect(),
            _ => return Err("TypeError: report?.series is not iterable".to_string()),
        }
    };
    for point in &series_values {
        let date = prop_loose(point, "date");
        if !is_date(&date) {
            continue;
        }
        let date_str = date.as_str().unwrap_or_default().to_string();
        let partial = date_str.as_str() >= today.as_str();
        let prev = days.get(&date_str).cloned();
        if let Some(prev) = &prev
            && js_truthy(prev)
            && prop_loose(prev, "partial") == Value::Bool(false)
            && partial
        {
            continue;
        }
        let gated_raw = prop_loose(point, "gated");
        let total_raw = prop_loose(point, "total");
        let gated = if gated_raw.is_null() || crate::js::is_undefined(&gated_raw) {
            0.0
        } else {
            to_number(&gated_raw)
        };
        let total = if total_raw.is_null() || crate::js::is_undefined(&total_raw) {
            0.0
        } else {
            to_number(&total_raw)
        };
        let mut entry = Map::new();
        entry.insert("gated".to_string(), num_value(gated));
        entry.insert("total".to_string(), num_value(total));
        entry.insert("share".to_string(), nn(prop_loose(point, "share")));
        entry.insert("partial".to_string(), Value::Bool(partial));
        entry.insert("observedAt".to_string(), at.clone());
        days.insert(date_str, Value::Object(entry));
    }
    next.insert("days".to_string(), Value::Object(days));
    Ok(Value::Object(next))
}
/// Port of `recordSnapshot` (`uptake-series.mjs:99`).
pub fn record_snapshot(store: Value, report: Value, arg2: Option<Value>) -> Result<Value, String> {
    let at = observed_at(&arg2)?;
    let summary = prop_loose(&report, "summary");
    if !js_truthy(&summary) {
        return Ok(store);
    }
    let snapshots_value = prop_strict(&store, "snapshots")?;
    let mut snapshots: Map<String, Value> = spread_entries(&snapshots_value).into_iter().collect();
    let users = prop_loose(&summary, "users");
    let sessions = prop_loose(&summary, "sessions");
    let stale = prop_loose(&report, "stale");
    let zero_or = |v: Value| {
        if v.is_null() || crate::js::is_undefined(&v) {
            Value::Number(0.into())
        } else {
            v
        }
    };
    let pair = |src: &Value, k: &str| (k.to_string(), zero_or(prop_loose(src, k)));
    let mut snapshot = Map::new();
    snapshot.insert("observedAt".to_string(), at.clone());
    snapshot.insert("windowDays".to_string(), nn(prop_loose(&report, "days")));
    snapshot.insert("share".to_string(), nn(prop_loose(&summary, "share")));
    snapshot.insert(
        "shareBySession".to_string(),
        nn(prop_loose(&summary, "shareBySession")),
    );
    snapshot.insert(
        "users".to_string(),
        Value::Object(
            vec![pair(&users, "gated"), pair(&users, "total")]
                .into_iter()
                .collect(),
        ),
    );
    snapshot.insert(
        "sessions".to_string(),
        Value::Object(
            vec![pair(&sessions, "gated"), pair(&sessions, "total")]
                .into_iter()
                .collect(),
        ),
    );
    snapshot.insert(
        "staleVersion".to_string(),
        nn(prop_loose(&stale, "version")),
    );
    snapshot.insert("staleShare".to_string(), nn(prop_loose(&stale, "share")));
    snapshots.insert(slice10(&at)?, Value::Object(snapshot));
    let mut out: Map<String, Value> = spread_entries(&store).into_iter().collect();
    out.insert("snapshots".to_string(), Value::Object(snapshots));
    Ok(Value::Object(out))
}
/// Port of `sortedDays` (`uptake-series.mjs:122`).
pub fn sorted_days(store: Value) -> Result<Value, String> {
    let days = prop_loose(&store, "days");
    let days_obj = if days.is_null() || crate::js::is_undefined(&days) {
        Value::Object(Map::new())
    } else {
        days
    };
    let mut rows = Vec::new();
    for date in js_sort(object_keys(&days_obj)) {
        let day = prop_loose(&days_obj, &date);
        let mut row = Map::new();
        row.insert("date".to_string(), Value::String(date));
        for (key, value) in spread_entries(&day) {
            row.insert(key, value);
        }
        rows.push(Value::Object(row));
    }
    Ok(Value::Array(rows))
}
/// Port of `serialize` (`uptake-series.mjs:196`).
pub fn serialize(store: Value) -> Result<Value, String> {
    let with_default = |name: &str, fallback: Value| -> Result<Value, String> {
        let v = prop_strict(&store, name)?;
        Ok(if v.is_null() || crate::js::is_undefined(&v) {
            fallback
        } else {
            v
        })
    };
    let sorted_section = |field: &str| -> Result<Value, String> {
        let raw = prop_strict(&store, field)?;
        let section = if raw.is_null() || crate::js::is_undefined(&raw) {
            Value::Object(Map::new())
        } else {
            raw
        };
        Ok(Value::Object(
            js_sort(object_keys(&section))
                .into_iter()
                .map(|k| {
                    let v = prop_loose(&section, &k);
                    (k, v)
                })
                .collect(),
        ))
    };
    let mut ordered = Map::new();
    ordered.insert(
        "schema".to_string(),
        with_default("schema", Value::Number(1.into()))?,
    );
    ordered.insert(
        "gateVersion".to_string(),
        with_default("gateVersion", Value::Null)?,
    );
    ordered.insert("days".to_string(), sorted_section("days")?);
    ordered.insert("snapshots".to_string(), sorted_section("snapshots")?);
    let mut text =
        serde_json::to_string_pretty(&Value::Object(ordered)).map_err(|e| e.to_string())?;
    text.push('\n');
    Ok(Value::String(text))
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn merge_and_trend() {
        let store = empty_store().unwrap();
        let report = json!({"gateVersion": 21, "series": [{"date": "2026-08-14", "gated": 10, "total": 100, "share": 0.1}]});
        let next = merge_daily(
            store,
            report,
            Some(json!({"observedAt": "2026-08-15T10:00:00.000Z"})),
        )
        .unwrap();
        assert_eq!(next["days"]["2026-08-14"]["partial"], json!(false));
    }
}
