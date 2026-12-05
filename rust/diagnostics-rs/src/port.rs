//! Rust port of `formatReportTextValue` (`diagnostics.ts`): report formatting
//! with the recent-logs text injected. The live log buffer, probe, clipboard
//! and share paths stay in JS.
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

fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Value::String(s) => !s.is_empty(),
        _ => !crate::js::is_undefined(v),
    }
}

fn js_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}')
}

fn pad_end(s: &str, width: usize) -> String {
    let units = s.encode_utf16().count();
    if units < width {
        format!("{}{}", s, " ".repeat(width - units))
    } else {
        s.to_string()
    }
}

/// Port of `formatReportTextValue` (`diagnostics.ts`).
pub fn format_report_text_value(report_value: Value, logs_text: Value) -> Result<String, String> {
    let mut lines: Vec<String> = Vec::new();
    lines.push("=== OpenCode Mobile — Connection Diagnostic ===".to_string());
    lines.push(format!(
        "Time:        {}",
        js_string(&prop_strict(&report_value, "timestamp")?)
    ));
    let classification = prop_strict(&report_value, "classification")?;
    let Value::String(classification_text) = &classification else {
        return Err("TypeError: classification.toUpperCase is not a function".to_string());
    };
    lines.push(format!(
        "Result:      {}",
        classification_text
            .chars()
            .flat_map(|c| c.to_uppercase())
            .collect::<String>()
    ));
    lines.push(format!(
        "Summary:     {}",
        js_string(&prop_strict(&report_value, "summary")?)
    ));
    lines.push(String::new());
    lines.push(format!(
        "Target URL:  {}",
        js_string(&prop_strict(&report_value, "url")?)
    ));
    lines.push(format!(
        "  scheme={} host={} port={} hostname={}",
        js_string(&prop_strict(&report_value, "scheme")?),
        js_string(&prop_strict(&report_value, "host")?),
        js_string(&prop_strict(&report_value, "port")?),
        js_string(&prop_strict(&report_value, "isHostname")?)
    ));
    lines.push(String::new());
    lines.push("Probes:".to_string());
    let attempts_raw = prop_strict(&report_value, "attempts")?;
    let attempts: Vec<Value> = match &attempts_raw {
        Value::Array(items) => items.clone(),
        Value::String(text) => text.chars().map(|c| Value::String(c.to_string())).collect(),
        _ => return Err("TypeError: attempts is not iterable".to_string()),
    };
    for attempt in &attempts {
        let ok = prop_strict(attempt, "ok")?;
        let status_text = if js_truthy(&ok) {
            let status = prop_loose(attempt, "status");
            let shown = if status.is_null() || crate::js::is_undefined(&status) {
                String::new()
            } else {
                js_string(&status)
            };
            js_trim(&format!("OK {shown}")).to_string()
        } else {
            let error = prop_loose(attempt, "error");
            let shown = if error.is_null() || crate::js::is_undefined(&error) {
                String::new()
            } else {
                js_string(&error)
            };
            js_trim(&format!("FAIL {shown}")).to_string()
        };
        let name = prop_strict(attempt, "name")?;
        let Value::String(name_text) = &name else {
            return Err("TypeError: name.padEnd is not a function".to_string());
        };
        let target = prop_strict(attempt, "target")?;
        lines.push(format!(
            "  - {} {}",
            pad_end(name_text, 12),
            js_string(&target)
        ));
        let duration = prop_strict(attempt, "durationMs")?;
        let cause = prop_loose(attempt, "errorCause");
        let cause_text = if js_truthy(&cause) {
            format!(" cause={}", js_string(&cause))
        } else {
            String::new()
        };
        lines.push(format!(
            "      {status_text} ({}ms){cause_text}",
            js_string(&duration)
        ));
    }
    lines.push(String::new());
    lines.push("Device:".to_string());
    let device = prop_strict(&report_value, "device")?;
    lines.push(format!(
        "  {} {} | {} | app {}",
        js_string(&prop_strict(&device, "platform")?),
        js_string(&prop_strict(&device, "osVersion")?),
        js_string(&prop_strict(&device, "model")?),
        js_string(&prop_strict(&device, "appVersion")?)
    ));
    lines.push(String::new());
    lines.push("Recent logs:".to_string());
    lines.push(js_string(&logs_text));
    Ok(lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_report() {
        let report = serde_json::json!({
            "timestamp": "t", "classification": "ok", "summary": "s", "url": "u",
            "scheme": "https", "host": "h", "port": "443", "isHostname": true,
            "attempts": [], "device": {"platform": "android", "osVersion": "35", "model": "Pixel", "appVersion": "1.0"}
        });
        let out = format_report_text_value(report, Value::String("logs".into())).unwrap();
        assert!(out.contains("Result:      OK"));
        assert!(out.ends_with("logs"));
    }
}
