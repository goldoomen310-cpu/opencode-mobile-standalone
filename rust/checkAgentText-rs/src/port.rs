//! The Rust port of `check-agent-text.mjs` (pure checkers; `main` and the
//! filesystem-reading `inventory` stay in JS). Parameters arrive as JSON
//! values, so JS coercion points (RegExp.test stringifies, method calls
//! throw) are reproduced explicitly.

#![forbid(unsafe_code)]

use serde_json::{Map, Value};

const AGENTS_MD_MAX: f64 = 2500.0;
const AGENT_MD_DIRS: [&str; 3] = [".agents/", ".autopilot/", ".tasks/"];
const FORBIDDEN_CUA_PHRASES: [&str; 4] = [
    "even if empty",
    "empty is fine",
    "may be empty",
    "list may be empty",
];

fn is_js_space(c: char) -> bool {
    matches!(
        c,
        ' ' | '\t' | '\n' | '\u{000B}' | '\u{000C}' | '\r' | '\u{00A0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200A}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202F}'
                | '\u{205F}'
                | '\u{3000}'
                | '\u{FEFF}'
    )
}
fn js_trim(s: &str) -> &str {
    s.trim_matches(is_js_space)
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
fn js_string(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => crate::js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::Bool(b) => b.to_string(),
        Value::Null => "null".to_string(),
        Value::Array(items) => items
            .iter()
            .map(|item| {
                if item.is_null() || crate::js::is_undefined(item) {
                    String::new()
                } else {
                    js_string(item)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        value if crate::js::is_undefined(value) => "undefined".to_string(),
        _ => "[object Object]".to_string(),
    }
}
fn js_number(v: &Value) -> f64 {
    match v {
        Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        Value::String(s) => parse_js_number(s),
        Value::Bool(b) => {
            if *b {
                1.0
            } else {
                0.0
            }
        }
        Value::Null => 0.0,
        Value::Array(_) => parse_js_number(&js_string(v)),
        _ => f64::NAN,
    }
}
fn parse_js_number(raw: &str) -> f64 {
    let s = js_trim(raw);
    if s.is_empty() {
        return 0.0;
    }
    match s {
        "Infinity" | "+Infinity" => f64::INFINITY,
        "-Infinity" => f64::NEG_INFINITY,
        _ => {
            if let Some(hex) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
                return i64::from_str_radix(hex, 16)
                    .map(|n| n as f64)
                    .unwrap_or(f64::NAN);
            }
            s.parse::<f64>().unwrap_or(f64::NAN)
        }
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
        // JS destructuring boxes primitives: named reads are undefined.
        _ => Ok(Map::new()),
    }
}
fn field<'a>(map: &'a Map<String, Value>, name: &str) -> &'a Value {
    static UNDEFINED: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
    map.get(name)
        .unwrap_or_else(|| UNDEFINED.get_or_init(crate::js::undefined))
}
fn method_string(v: &Value, method: &str) -> Result<String, String> {
    match v {
        Value::String(s) => Ok(s.clone()),
        Value::Null => Err(format!(
            "TypeError: Cannot read properties of null (reading '{method}')"
        )),
        value if crate::js::is_undefined(value) => Err(format!(
            "TypeError: Cannot read properties of undefined (reading '{method}')"
        )),
        _ => Err(format!("TypeError: .{method} is not a function")),
    }
}
fn problems_value(values: Vec<String>) -> Value {
    Value::Array(values.into_iter().map(Value::String).collect())
}

/// Port of `isAgentMd` (`check-agent-text.mjs:15`).
pub fn is_agent_md(file: Value) -> Result<Value, String> {
    if file == Value::String("AGENTS.md".to_string()) {
        return Ok(Value::Bool(true));
    }
    let text = method_string(&file, "startsWith")?;
    Ok(Value::Bool(
        AGENT_MD_DIRS.iter().any(|d| text.starts_with(d)),
    ))
}

/// Port of `checkGradleInvariants` (`check-agent-text.mjs:19`).
pub fn check_gradle_invariants(arg0: Value) -> Result<Value, String> {
    let map = destructure(&arg0, "gradleProperties")?;
    let gradle = js_string(field(&map, "gradleProperties"));
    let standalone = js_string(field(&map, "standaloneBuildGradle"));
    let manifest = js_string(field(&map, "manifest"));
    let mut problems = Vec::new();
    let has_line = |text: &str, line: &str| text.split('\n').any(|l| l == line);
    // Mirror the original: problems are `missing ${label}` compositions.
    let mut need = |present: bool, label: &str| {
        if !present {
            problems.push(format!("missing {label}"));
        }
    };
    need(
        has_line(&gradle, "org.gradle.caching=true"),
        "org.gradle.caching=true (build cache; without it every local build recompiles all native modules)",
    );
    need(
        has_line(&gradle, "expo.useLegacyPackaging=true"),
        "expo.useLegacyPackaging=true",
    );
    need(
        gradle.contains("doNotStrip=**/libopencode.so"),
        "packaging doNotStrip libopencode.so",
    );
    need(
        gradle.contains("pickFirsts=META-INF/versions/9/OSGI-INF/MANIFEST.MF"),
        "packaging pickFirsts META-INF",
    );
    need(
        manifest.contains("extractNativeLibs=\"true\""),
        "manifest extractNativeLibs=\"true\"",
    );
    if !standalone.contains("com.flyfishxu:kadb:1.2.1") {
        problems.push(
            "kadb must stay pinned to 1.2.1 (2.x needs Kotlin 2.4 metadata, Expo 54 ships 2.1)"
                .to_string(),
        );
    }
    let drift = standalone
        .match_indices("com.flyfishxu:kadb:")
        .any(|(idx, _)| !standalone[idx + "com.flyfishxu:kadb:".len()..].starts_with("1.2.1\""));
    if drift {
        problems.push("kadb version drift from 1.2.1".to_string());
    }
    Ok(problems_value(problems))
}

fn capture_digits_after(text: &str, marker: &str) -> Option<String> {
    let start = text.find(marker)? + marker.len();
    let rest = &text[start..];
    let trimmed = rest.trim_start_matches(is_js_space);
    // pattern is marker \s* = \s* "http://127.0.0.1:(\d+)" | marker \s*=\s* (\d+)
    let after_eq = trimmed.strip_prefix('=')?;
    let after_eq = after_eq.trim_start_matches(is_js_space);
    let digits: String = after_eq
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    if digits.is_empty() {
        None
    } else {
        Some(digits)
    }
}

/// Port of `checkCrossPorts` (`check-agent-text.mjs:32`).
pub fn check_cross_ports(arg0: Value) -> Result<Value, String> {
    let map = destructure(&arg0, "kotlinServer")?;
    let ts_standalone = method_string(field(&map, "tsStandalone"), "match")?;
    let kotlin_server = method_string(field(&map, "kotlinServer"), "match")?;
    let kotlin_bridge = field(&map, "kotlinBridge").clone();

    let ts_port = (|| {
        let marker = ts_standalone.find("STANDALONE_CONNECTION_URL")?;
        let url_at = ts_standalone.find("\"http://127.0.0.1:")?;
        if marker > url_at {
            return None;
        }
        let between = ts_standalone[marker + "STANDALONE_CONNECTION_URL".len()..url_at]
            .trim_start_matches(is_js_space);
        if !between.starts_with('=') {
            return None;
        }
        let digits: String = ts_standalone[url_at + "\"http://127.0.0.1:".len()..]
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect();
        if digits.is_empty() {
            None
        } else {
            Some(digits)
        }
    })();
    let kt_port = capture_digits_after(&kotlin_server, "currentPort");
    let mut problems = Vec::new();
    if ts_port.is_none() {
        problems.push("TS STANDALONE_CONNECTION_URL port not found".to_string());
    }
    if kt_port.is_none() {
        problems.push("Kotlin currentPort not found".to_string());
    }
    if let (Some(ts), Some(kt)) = (&ts_port, &kt_port)
        && ts != kt
    {
        problems.push(format!("server port mismatch TS {ts} vs Kotlin {kt}"));
    }
    let bridge_text = method_string(&kotlin_bridge, "match")?;
    let bridge_port = capture_digits_after(&bridge_text, "BRIDGE_PORT");
    if bridge_port.is_none() {
        problems.push("Kotlin BRIDGE_PORT not found".to_string());
    }
    if let Some(bridge) = &bridge_port
        && !kotlin_server.contains(&format!("127.0.0.1:{bridge}"))
    {
        problems.push(format!(
            "on-device shizuku script does not reference bridge port {bridge}"
        ));
    }
    Ok(problems_value(problems))
}

/// Port of `checkPackageParity` (`check-agent-text.mjs:45`).
pub fn check_package_parity(arg0: Value) -> Result<Value, String> {
    let map = destructure(&arg0, "appJsonPackage")?;
    let names = ["appJsonPackage", "gradleNamespace", "gradleApplicationId"];
    let values: Vec<&Value> = names.iter().map(|n| field(&map, n)).collect();
    let mut problems = Vec::new();
    for (name, value) in names.iter().zip(&values) {
        if !js_truthy(value) {
            problems.push(format!("{name} missing"));
        }
    }
    let present: Vec<&Value> = values.iter().copied().filter(|v| js_truthy(v)).collect();
    let mut unique = 0usize;
    let mut seen: Vec<String> = Vec::new();
    for (idx, value) in present.iter().enumerate() {
        let key = match value {
            Value::String(s) => format!("s:{s}"),
            Value::Number(n) => format!(
                "n:{}",
                crate::js::number_to_string(n.as_f64().unwrap_or(f64::NAN))
            ),
            Value::Bool(b) => format!("b:{b}"),
            _ => format!("o:{idx}"),
        };
        if !seen.contains(&key) {
            seen.push(key);
            unique += 1;
        }
    }
    if unique > 1 {
        let mut obj = Map::new();
        for (name, value) in names.iter().zip(&values) {
            if !crate::js::is_undefined(value) {
                obj.insert(name.to_string(), (*value).clone());
            }
        }
        problems.push(format!("package mismatch: {}", Value::Object(obj)));
    }
    Ok(problems_value(problems))
}

/// Port of `checkSetupNotRouted` (`check-agent-text.mjs:54`).
pub fn check_setup_not_routed(arg0: Value) -> Result<Value, String> {
    let map = destructure(&arg0, "layout")?;
    let layout = js_string(field(&map, "layout"));
    let routed = layout.match_indices("router.replace(").any(|(idx, _)| {
        let rest = &layout[idx + "router.replace(".len()..];
        let mut chars = rest.chars();
        matches!(chars.next(), Some('"' | '\''))
            && chars.as_str().starts_with("/setup")
            && matches!(chars.as_str().chars().nth(6), Some('"' | '\''))
    });
    Ok(problems_value(if routed {
        vec!["app/_layout.tsx must not router.replace('/setup') before Stack mounts — render SetupScreen inline".to_string()]
    } else {
        Vec::new()
    }))
}

fn search_run(text: &str, needle: &str) -> i64 {
    // JS String.search returns a UTF-16 code-unit index; only ordering
    // against another search result is observable here, so byte index is
    // equivalent.
    text.find(needle).map(|i| i as i64).unwrap_or(-1)
}

/// Port of `checkCuaScript` (`check-agent-text.mjs:62`).
pub fn check_cua_script(text: Value) -> Result<Value, String> {
    let text = method_string(&text, "toLowerCase")?;
    let lower = text.to_lowercase();
    let mut problems = Vec::new();
    for phrase in FORBIDDEN_CUA_PHRASES {
        if lower.contains(phrase) {
            problems.push(format!("CUA goal contains vacuous phrase \"{phrase}\" — an empty-result pass condition hides the bug it guards"));
        }
    }
    let reload = search_run(&text, "_run(\"sessions_reload\"");
    let typescript = search_run(&text, "_run(\"typescript\"");
    if reload == -1 {
        problems.push("showcase sessions_reload phase not found".to_string());
    }
    if typescript == -1 {
        problems.push("showcase typescript phase not found".to_string());
    }
    if reload != -1 && typescript != -1 && reload > typescript {
        problems.push(
            "sessions_reload must run before the model-dependent typescript phase".to_string(),
        );
    }
    Ok(problems_value(problems))
}

/// Port of `checkFastlaneLimits` (`check-agent-text.mjs:78`).
pub fn check_fastlane_limits(arg0: Value) -> Result<Value, String> {
    let map = destructure(&arg0, "title")?;
    let len_of = |value: &Value| -> Result<usize, String> {
        if !js_truthy(value) {
            return Ok(js_trim("").chars().count());
        }
        let text = method_string(value, "trim")?;
        Ok(js_trim(&text).chars().count())
    };
    let limits = [
        (
            "title",
            30usize,
            "fastlane title {n} > 30 chars (Play limit)",
        ),
        (
            "short",
            80usize,
            "fastlane short_description {n} > 80 chars (Play limit)",
        ),
        (
            "full",
            4000usize,
            "fastlane full_description {n} > 4000 chars (Play limit)",
        ),
    ];
    let mut problems = Vec::new();
    for (name, limit, template) in limits {
        let n = len_of(field(&map, name))?;
        if n > limit {
            problems.push(template.replace("{n}", &n.to_string()));
        }
    }
    Ok(problems_value(problems))
}

/// Port of `countAny` (`check-agent-text.mjs:87`).
pub fn count_any(text: Value) -> Result<Value, String> {
    let text = method_string(&text, "match")?;
    let bytes: Vec<char> = text.chars().collect();
    let mut count = 0usize;
    let mut i = 0usize;
    while i < bytes.len() {
        let matched_len = match_at(&bytes, i);
        if let Some(len) = matched_len {
            count += 1;
            i += len;
        } else {
            i += 1;
        }
    }
    // \b after `any`: next char (if any) must be a non-word char.
    fn match_at(bytes: &[char], i: usize) -> Option<usize> {
        let is_word = |c: char| c.is_ascii_alphanumeric() || c == '_';
        let boundary = |end: usize| end >= bytes.len() || !is_word(bytes[end]);
        let starts =
            |pat: &str, at: usize| bytes[at..].starts_with(&pat.chars().collect::<Vec<_>>());
        if bytes[i] == ':' {
            let mut j = i + 1;
            while j < bytes.len() && is_js_space_pub(bytes[j]) {
                j += 1;
            }
            if starts("any", j) && boundary(j + 3) {
                return Some(j + 3 - i);
            }
        }
        if starts("as any", i) && boundary(i + 6) {
            return Some(6);
        }
        if starts("<any>", i) {
            return Some(5);
        }
        None
    }
    fn is_js_space_pub(c: char) -> bool {
        is_js_space(c)
    }
    Ok(Value::Number(count.into()))
}

/// Port of `checkTrackedFiles` (`check-agent-text.mjs:91`).
pub fn check_tracked_files(files: Value) -> Result<Value, String> {
    let items: Vec<Value> = match &files {
        Value::Array(items) => items.clone(),
        Value::String(text) => text.chars().map(|c| Value::String(c.to_string())).collect(),
        _ => return Err("TypeError: files is not iterable".to_string()),
    };
    let mut problems = Vec::new();
    for f in &items {
        if *f == Value::String(".env".to_string()) {
            problems.push(format!(
                "tracked env file {} — secrets belong in the vault/CI secrets, never git",
                js_string(f)
            ));
        }
        let text = method_string(f, "startsWith")?;
        if text.starts_with(".env.") {
            problems.push(format!(
                "tracked env file {text} — secrets belong in the vault/CI secrets, never git"
            ));
        }
        if text.starts_with(".supervisor/") {
            problems.push(format!(
                "tracked supervisor log {text} — ephemeral agent state must not be committed"
            ));
        }
    }
    Ok(problems_value(problems))
}

/// Port of `checkAgentBudgets` (`check-agent-text.mjs:100`).
pub fn check_agent_budgets(arg0: Value) -> Result<Value, String> {
    let map = destructure(&arg0, "agentsMdBytes")?;
    let bytes = field(&map, "agentsMdBytes");
    let mut problems = Vec::new();
    if js_number(bytes) > AGENTS_MD_MAX {
        problems.push(format!(
            "AGENTS.md {}B exceeds budget 2500B — move enforceable claims into this script/tests",
            js_string(bytes)
        ));
    }
    Ok(problems_value(problems))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn agent_md_paths() {
        assert_eq!(is_agent_md(json!("AGENTS.md")).unwrap(), json!(true));
        assert_eq!(is_agent_md(json!("src/x.md")).unwrap(), json!(false));
    }

    #[test]
    fn any_count_and_limits() {
        assert_eq!(
            count_any(json!("const x: any = 1; y as any")).unwrap(),
            json!(2)
        );
        assert_eq!(
            check_fastlane_limits(json!({"title": "x".repeat(31), "short": "", "full": ""}))
                .unwrap(),
            json!(["fastlane title 31 > 30 chars (Play limit)"])
        );
    }
}
