//! Rust port of `noise-gate-report.mjs` pure functions (`grade`, `orgOutlook`,
//! `gatedShareFromPlay`, `resolveWindows`); API/main stay in JS. Env-derived
//! constants use their defaults (150 / 0.969 / 0.25) in the port.
#![forbid(unsafe_code)]
use serde_json::{Map, Value};
const MONTH_HOURS: f64 = 730.0;
const ORG_MONTHLY_GATE: f64 = 3500.0;
const PROJECT_MONTHLY_TARGET: f64 = 1500.0;
const TOLERANCE: f64 = 0.25;
const GATE_EFFICACY: f64 = 0.969;
const BASELINE_WINDOW: &str = "2026-08-14T07:00:00Z..2026-08-14T14:00:00Z";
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
    match v {
        v if num_marker(v).is_some() => {
            crate::js::number_to_string(num_marker(v).unwrap_or(f64::NAN))
        }
        Value::String(s) => s.clone(),
        Value::Number(n) => crate::js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::Bool(b) => b.to_string(),
        Value::Null => "null".into(),
        Value::Array(a) => a.iter().map(elem_string).collect::<Vec<_>>().join(","),
        v if crate::js::is_undefined(v) => "undefined".into(),
        _ => "[object Object]".into(),
    }
}
fn js_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}')
}
fn to_number(v: &Value) -> f64 {
    match v {
        v if num_marker(v).is_some() => num_marker(v).unwrap_or(f64::NAN),
        Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        Value::Bool(b) => f64::from(u8::from(*b)),
        Value::Null => 0.0,
        Value::Object(_) => f64::NAN,
        _ => {
            let s = js_string(v);
            let t = js_trim(&s);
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
fn num_value(x: f64) -> Value {
    serde_json::Number::from_f64(x).map_or_else(
        || serde_json::json!({"$num": crate::js::number_to_string(x)}),
        Value::Number,
    )
}
fn js_add(a: &Value, b: &Value) -> Value {
    match (a, b) {
        (Value::String(x), Value::String(y)) => Value::String(format!("{x}{y}")),
        (Value::String(x), _) => Value::String(format!("{x}{}", js_string(b))),
        (_, Value::String(y)) => Value::String(format!("{}{y}", js_string(a))),
        _ => num_value(to_number(a) + to_number(b)),
    }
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
            } else if let Some(i) = canonical_index(name) {
                text.encode_utf16()
                    .nth(i)
                    .map(|u| crate::js::utf16_string(&[u]))
                    .unwrap_or_else(crate::js::undefined)
            } else {
                crate::js::undefined()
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
fn to_fixed(x: f64, digits: u32) -> String {
    if x.is_nan() {
        return "NaN".to_string();
    }
    if x.abs() >= 1e21 {
        return crate::js::number_to_string(x);
    }
    let pow = 10f64.powi(digits as i32);
    let scaled = (x.abs() * pow + 0.5).floor() as u128;
    let sign = if x < 0.0 { "-" } else { "" };
    if digits == 0 {
        format!("{sign}{scaled}")
    } else {
        format!(
            "{sign}{}.{:0width$}",
            scaled / pow as u128,
            scaled % pow as u128,
            width = digits as usize
        )
    }
}
fn js_min2(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.min(b)
    }
}
fn js_max2(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.max(b)
    }
}
fn destructure(arg: &Value, first_field: &str) -> Result<Map<String, Value>, String> {
    match arg {
        Value::Null => Err(format!(
            "TypeError: Cannot destructure property '{first_field}' of 'null' as it is null."
        )),
        value if crate::js::is_undefined(value) => Err(format!(
            "TypeError: Cannot destructure property '{first_field}' of 'undefined' as it is undefined."
        )),
        Value::Object(map) => Ok(map.clone()),
        _ => Ok(Map::new()),
    }
}
fn field<'a>(map: &'a Map<String, Value>, name: &str) -> &'a Value {
    static UNDEFINED: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
    map.get(name)
        .unwrap_or_else(|| UNDEFINED.get_or_init(crate::js::undefined))
}
fn nn(v: Value) -> Value {
    match v {
        Value::Null => Value::Null,
        ref x if crate::js::is_undefined(x) => Value::Null,
        x => x,
    }
}
fn get_opt(v: &Value, name: &str) -> Value {
    if v.is_null() || crate::js::is_undefined(v) {
        crate::js::undefined()
    } else {
        prop_loose(v, name)
    }
}
/// Port of `grade` (`noise-gate-report.mjs:114`).
pub fn grade(arg0: Value) -> Result<Value, String> {
    let map = destructure(&arg0, "baselinePerHour")?;
    let baseline_raw = field(&map, "baselinePerHour").clone();
    let actual_raw = field(&map, "actualPerHour").clone();
    let gated_raw = field(&map, "gatedShare").clone();
    let efficacy_raw = field(&map, "efficacy").clone();
    let efficacy_value = if crate::js::is_undefined(&efficacy_raw) {
        Value::Number(serde_json::Number::from_f64(GATE_EFFICACY).unwrap()) // INFALLIBLE: GATE_EFFICACY is a finite const
    } else {
        efficacy_raw
    };
    let gate_live_raw = field(&map, "gateLive").clone();
    let gate_live = if crate::js::is_undefined(&gate_live_raw) {
        Value::Bool(true)
    } else {
        gate_live_raw
    };
    let post_phase_raw = field(&map, "postPhase").clone();
    let post_phase = if crate::js::is_undefined(&post_phase_raw) {
        Value::String("post".to_string())
    } else {
        post_phase_raw
    };

    let baseline = to_number(&baseline_raw);
    let actual = to_number(&actual_raw);
    let efficacy = to_number(&efficacy_value);
    let share = js_min2(js_max2(to_number(&nn(gated_raw)), 0.0), 1.0);
    let expected = baseline * (1.0 - share * efficacy);
    let ceiling = expected * (1.0 + TOLERANCE);
    let full_uptake = baseline * (1.0 - efficacy);
    let observed_reduction = if baseline > 0.0 {
        1.0 - actual / baseline
    } else {
        0.0
    };
    let implied = if share > 0.0 {
        Some(js_min2(js_max2(observed_reduction / share, 0.0), 1.0))
    } else {
        None
    };

    let (verdict, because) = if js_truthy(&post_phase)
        && post_phase != Value::String("post".to_string())
    {
        (
            "UNGRADED",
            format!(
                "the post window is [{}] — it does not lie entirely after the gate's production rollout, so it mixes gated and ungated devices. Re-run with a post window starting at the rollout instant.", // recorded-literal: template from original pieces
                js_string(&post_phase)
            ),
        )
    } else if !js_truthy(&gate_live) {
        ("UNGRADED", "client_discard/before_send is 0 in this window — no device ran the gate, so nothing here measures it. ".to_string() + "Check the release actually reached users before reading the rate.")
    } else if share == 0.0 {
        ("UNGRADED", "Play reports 0% of active users on a gated build; the rate cannot be attributed to the gate yet.".to_string())
    } else if actual <= ceiling {
        // Original calls .toFixed on the raw actualPerHour: non-numbers throw here.
        if !matches!(actual_raw, Value::Number(_)) && num_marker(&actual_raw).is_none() {
            return Err("TypeError: actualPerHour.toFixed is not a function".to_string());
        }
        (
            "ON_TRACK",
            format!(
                "measured {}/h is at or below the {}/h ceiling implied by {}% uptake (expected {}/h +{}%).",
                to_fixed(actual, 2),
                to_fixed(ceiling, 2),
                to_fixed(share * 100.0, 1),
                to_fixed(expected, 2),
                to_fixed(TOLERANCE * 100.0, 0)
            ),
        )
    } else {
        if !matches!(actual_raw, Value::Number(_)) && num_marker(&actual_raw).is_none() {
            return Err("TypeError: actualPerHour.toFixed is not a function".to_string());
        }
        (
            "OFF_TRACK",
            format!(
                "measured {}/h exceeds the {}/h ceiling for {}% uptake. Either the gate is not dropping what the replay said it would, or a new noise class appeared. Name it — do not widen the drop-list blindly.", // recorded-literal: template from original pieces
                to_fixed(actual, 2),
                to_fixed(ceiling, 2),
                to_fixed(share * 100.0, 1)
            ),
        )
    };

    let mut out = Map::new();
    out.insert("verdict".to_string(), Value::String(verdict.to_string()));
    out.insert("because".to_string(), Value::String(because));
    out.insert("postPhase".to_string(), post_phase);
    out.insert("gatedShare".to_string(), num_value(share));
    out.insert("efficacy".to_string(), efficacy_value);
    out.insert(
        "baselinePerMonth".to_string(),
        num_value(baseline * MONTH_HOURS),
    );
    out.insert(
        "actualPerMonth".to_string(),
        num_value(actual * MONTH_HOURS),
    );
    out.insert(
        "expectedPerMonth".to_string(),
        num_value(expected * MONTH_HOURS),
    );
    out.insert(
        "ceilingPerMonth".to_string(),
        num_value(ceiling * MONTH_HOURS),
    );
    out.insert(
        "fullUptakeProjection".to_string(),
        num_value(full_uptake * MONTH_HOURS),
    );
    out.insert(
        "observedReduction".to_string(),
        num_value(observed_reduction),
    );
    out.insert(
        "impliedEfficacy".to_string(),
        implied.map_or(Value::Null, num_value),
    );
    out.insert(
        "meetsProjectTargetAtFullUptake".to_string(),
        Value::Bool(full_uptake * MONTH_HOURS < PROJECT_MONTHLY_TARGET),
    );
    Ok(Value::Object(out))
}
/// Port of `orgOutlook` (`noise-gate-report.mjs:187`).
pub fn org_outlook(arg0: Value) -> Result<Value, String> {
    let map = destructure(&arg0, "orgPerHour")?;
    let org_per_hour = to_number(field(&map, "orgPerHour"));
    let project_per_hour = to_number(field(&map, "projectPerHour"));
    let other_per_month = js_max2(org_per_hour - project_per_hour, 0.0) * MONTH_HOURS;
    let projected = js_add(
        &num_value(other_per_month),
        field(&map, "projectFullUptakePerMonth"),
    );
    let clears = to_number(&projected) < ORG_MONTHLY_GATE;
    let mut out = Map::new();
    out.insert(
        "orgPerMonthNow".to_string(),
        num_value(org_per_hour * MONTH_HOURS),
    );
    out.insert(
        "otherProjectsPerMonth".to_string(),
        num_value(other_per_month),
    );
    out.insert(
        "projectedOrgPerMonthAtFullUptake".to_string(),
        projected.clone(),
    );
    out.insert("clearsOrgGate".to_string(), Value::Bool(clears));
    out.insert(
        "headroom".to_string(),
        num_value(ORG_MONTHLY_GATE - to_number(&projected)),
    );
    Ok(Value::Object(out))
}
/// Port of `gatedShareFromPlay` (`noise-gate-report.mjs:200`).
pub fn gated_share_from_play(
    play_json: Value,
    first_gated_version_code: Option<Value>,
) -> Result<Value, String> {
    let versions_raw = nn(get_opt(&play_json, "versions"));
    let versions: Vec<Value> = match &versions_raw {
        Value::Array(items) => items.clone(),
        Value::Null => Vec::new(),
        Value::Object(map) if map.is_empty() => Vec::new(),
        _ => return Err("TypeError: versions.reduce is not a function".to_string()),
    };
    let mut total = Value::Number(0.into());
    for v in &versions {
        let users = prop_strict(v, "users")?;
        let add = if js_truthy(&users) {
            users
        } else {
            Value::Number(0.into())
        };
        total = js_add(&total, &add);
    }
    let first_code = match &first_gated_version_code {
        None => 150.0,
        Some(v) => to_number(v),
    };
    let mut gated = Value::Number(0.into());
    for v in &versions {
        let code = prop_strict(v, "versionCode")?;
        if to_number(&code) >= first_code {
            let users = prop_strict(v, "users")?;
            let add = if js_truthy(&users) {
                users
            } else {
                Value::Number(0.into())
            };
            gated = js_add(&gated, &add);
        }
    }
    let total_num = to_number(&total);
    let share = if total_num > 0.0 {
        to_number(&gated) / total_num
    } else {
        0.0
    };
    let mut out = Map::new();
    out.insert("gated".to_string(), gated);
    out.insert("total".to_string(), total);
    out.insert("share".to_string(), num_value(share));
    out.insert("window".to_string(), nn(get_opt(&play_json, "window")));
    Ok(Value::Object(out))
}
fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = ((m + 9) % 12) as i64;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}
fn parse_iso_ms(text: &str) -> Option<i64> {
    let b = text.as_bytes();
    if b.len() < 19 {
        return None;
    }
    let num = |from: usize, len: usize| text.get(from..from + len)?.parse::<i64>().ok();
    let year = num(0, 4)?;
    let month = num(5, 2)? as u32;
    let day = num(8, 2)? as u32;
    let hour = num(11, 2)?;
    let min = num(14, 2)?;
    let sec = num(17, 2)?;
    let mut ms = 0i64;
    if b.get(19) == Some(&b'.') {
        let frac: String = text[20..]
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect();
        let mut padded = frac.clone();
        while padded.len() < 3 {
            padded.push('0');
        }
        ms = padded[..3].parse().ok()?;
    }
    Some((((days_from_civil(year, month, day) * 24 + hour) * 60 + min) * 60 + sec) * 1000 + ms)
}
fn iso_from_ms(ms: i64) -> String {
    let days = ms.div_euclid(86_400_000);
    let rem = ms.rem_euclid(86_400_000);
    let (y, m, d) = civil_from_days(days);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}.{:03}Z",
        rem / 3_600_000,
        rem % 3_600_000 / 60_000,
        rem % 60_000 / 1000,
        rem % 1000
    )
}
fn date_marker_ms(v: &Value) -> Option<(i64, String)> {
    let Value::Object(map) = v else { return None };
    let raw = map.get("$date")?.as_str()?;
    parse_iso_ms(raw).map(|ms| (ms, raw.to_string()))
}
/// Port of `resolveWindows` (`noise-gate-report.mjs:252`).
pub fn resolve_windows(
    args: Value,
    rollout_at: Value,
    now: Option<Value>,
) -> Result<Value, String> {
    let mut out: Map<String, Value> = spread_entries(&args).into_iter().collect();
    if !js_truthy(out.get("pre").unwrap_or(&Value::Null)) {
        out.insert(
            "pre".to_string(),
            Value::String(BASELINE_WINDOW.to_string()),
        );
    }
    if !js_truthy(out.get("post").unwrap_or(&Value::Null)) {
        if !js_truthy(&rollout_at) {
            return Err(
                "--post START..END is required (no rollout instant in docs/playstore.md)"
                    .to_string(),
            );
        }
        let now_ms = match &now {
            None => js_sys::Date::new_0().get_time() as i64,
            Some(value) => match date_marker_ms(value) {
                Some((ms, _)) => ms,
                None => return Err("TypeError: now.getTime is not a function".to_string()),
            },
        };
        let week_ms = now_ms - 7 * 86_400_000;
        let start_iso = match date_marker_ms(&rollout_at) {
            Some((rollout_ms, rollout_iso)) => {
                if week_ms > rollout_ms {
                    iso_from_ms(week_ms)
                } else {
                    rollout_iso
                }
            }
            None => {
                // JS compares Date > value via ToPrimitive string forms.
                let week_iso = iso_from_ms(week_ms);
                if week_iso.as_str() > js_string(&rollout_at).as_str() {
                    week_iso
                } else {
                    return Err("TypeError: start.toISOString is not a function".to_string());
                }
            }
        };
        out.insert(
            "post".to_string(),
            Value::String(format!("{start_iso}..now")),
        );
    }
    Ok(Value::Object(out))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn grade_on_track() {
        let out = grade(
            json!({"baselinePerHour": 10, "actualPerHour": 1, "gatedShare": 0.5, "gateLive": true}),
        )
        .unwrap();
        assert_eq!(out["verdict"], json!("ON_TRACK"));
    }
}
