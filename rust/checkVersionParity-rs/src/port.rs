//! Rust port of `versionParityErrors` (`check-version-parity.mjs`), the pure
//! core of the version-parity check script. Filesystem reads stay in JS.
#![forbid(unsafe_code)]

use serde_json::Value;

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

/// Named-field read; only plain objects carry the fields this port reads.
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

/// JS `\s` / `String.prototype.trim` whitespace set.
fn is_js_ws(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\x0B' | '\x0C' | '\r')
        || matches!(
            c,
            '\u{00A0}' | '\u{1680}' | '\u{2028}' | '\u{2029}' | '\u{FEFF}'
        )
        || ('\u{2000}'..='\u{200A}').contains(&c)
        || matches!(c, '\u{202F}' | '\u{205F}' | '\u{3000}')
}

fn js_trim(s: &str) -> &str {
    s.trim_matches(is_js_ws)
}

/// Leftmost match of `/^\s*<literal>\s+<capture>/m` where the capture is
/// `"([^"]+)"` when `quoted`, else `(\d+)`. Returns the captured text.
fn scan_gradle(gradle: &str, literal: &str, quoted: bool) -> Option<String> {
    let chars: Vec<char> = gradle.chars().collect();
    let lit: Vec<char> = literal.chars().collect();
    let mut starts: Vec<usize> = vec![0];
    for (i, &c) in chars.iter().enumerate() {
        if matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}') {
            starts.push(i + 1);
        }
    }
    for start in starts {
        let mut i = start;
        while chars.get(i).is_some_and(|&c| is_js_ws(c)) {
            i += 1;
        }
        if chars.get(i..i + lit.len()) != Some(lit.as_slice()) {
            continue;
        }
        let mut j = i + lit.len();
        let ws_start = j;
        while chars.get(j).is_some_and(|&c| is_js_ws(c)) {
            j += 1;
        }
        if j == ws_start {
            continue;
        }
        if quoted {
            if chars.get(j) != Some(&'"') {
                continue;
            }
            let cap_start = j + 1;
            let mut k = cap_start;
            while chars.get(k).is_some_and(|&c| c != '"') {
                k += 1;
            }
            if k == cap_start || chars.get(k) != Some(&'"') {
                continue;
            }
            return Some(chars[cap_start..k].iter().collect());
        }
        let cap_start = j;
        while chars.get(j).is_some_and(|&c| c.is_ascii_digit()) {
            j += 1;
        }
        if j == cap_start {
            continue;
        }
        return Some(chars[cap_start..j].iter().collect());
    }
    None
}

/// Port of `versionParityErrors` (`check-version-parity.mjs:10`).
pub fn version_parity_errors(arg0: Value) -> Result<Value, String> {
    if arg0.is_null() {
        return Err(
            "TypeError: Cannot destructure property 'app' of 'null' as it is null.".to_string(),
        );
    }
    if crate::js::is_undefined(&arg0) {
        return Err(
            "TypeError: Cannot destructure property 'app' of 'undefined' as it is undefined."
                .to_string(),
        );
    }
    let app = prop_loose(&arg0, "app");
    let pkg = prop_loose(&arg0, "pkg");
    let gradle = prop_loose(&arg0, "gradle");
    let changelog = prop_loose(&arg0, "changelog");
    let fastlane_exists = prop_loose(&arg0, "fastlaneExists");

    let gradle_text = match &gradle {
        Value::String(s) => s.clone(),
        _ => return Err("TypeError: gradle.match is not a function".to_string()),
    };
    let name = scan_gradle(&gradle_text, "versionName", true);
    let code_text = scan_gradle(&gradle_text, "versionCode", false);
    let code: f64 = code_text
        .as_deref()
        .map_or(f64::NAN, |t| t.parse().unwrap_or(f64::NAN));

    let expo = prop_strict(&app, "expo")?;
    let expected_name = prop_strict(&expo, "version")?;
    let android = prop_strict(&expo, "android")?;
    let expected_code = prop_strict(&android, "versionCode")?;

    let en = js_string(&expected_name);
    let ec = js_string(&expected_code);
    let mut errors: Vec<Value> = Vec::new();
    let pkg_version = prop_strict(&pkg, "version")?;
    if !strict_eq(&pkg_version, &expected_name) {
        errors.push(Value::String(format!(
            "package.json version {} != app.json version {en}",
            js_string(&pkg_version)
        )));
    }
    let name_matches = match &name {
        Some(text) => strict_eq(&Value::String(text.clone()), &expected_name),
        None => crate::js::is_undefined(&expected_name),
    };
    if !name_matches {
        errors.push(Value::String(format!(
            "Gradle versionName {} != app.json version {en}",
            name.as_deref().unwrap_or("missing")
        )));
    }
    let code_matches = crate::js::as_number(&expected_code).is_some_and(|e| code == e);
    if !code_matches {
        let shown = if code.is_nan() {
            "missing".to_string()
        } else {
            crate::js::number_to_string(code)
        };
        errors.push(Value::String(format!(
            "Gradle versionCode {shown} != app.json versionCode {ec}"
        )));
    }
    let changelog_path = format!("distribution/changelogs/{ec}.txt");
    match &changelog {
        Value::Null => errors.push(Value::String(format!(
            "{changelog_path} is missing — every release needs a changelog named after its versionCode"
        ))),
        Value::String(text) => {
            let first_line = js_trim(text.split('\n').next().unwrap_or_default());
            if !first_line.starts_with(&format!("v{en}")) {
                errors.push(Value::String(format!(
                    "{changelog_path} describes \"{first_line}\", not v{en} — versionCode {ec} belongs to an earlier release, so bump it"
                )));
            }
        }
        _ => return Err("TypeError: changelog.split is not a function".to_string()),
    }
    if !js_truthy(&fastlane_exists) {
        errors.push(Value::String(format!(
            "fastlane/metadata/android/en-US/changelogs/{ec}.txt is missing — F-Droid reads its release notes from here"
        )));
    }

    Ok(Value::Array(errors))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scans_gradle_fields() {
        let gradle = "\tversionCode 56\n\tversionName \"0.4.15\"";
        assert_eq!(
            scan_gradle(gradle, "versionName", true).as_deref(),
            Some("0.4.15")
        );
        assert_eq!(
            scan_gradle(gradle, "versionCode", false).as_deref(),
            Some("56")
        );
        assert_eq!(
            scan_gradle("x versionName \"1\"", "versionName", true),
            None
        );
    }
}
