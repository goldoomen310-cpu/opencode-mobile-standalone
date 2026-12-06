//! Rust port of the `Value` conversion cores of `v2-shape.ts`. The
//! pending-request registry and the stateful `V2EventTranslator` class
//! stay in JS.
#![forbid(unsafe_code)]

use serde_json::{Map, Value};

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

fn key_eq(a: &Value, b: &Value) -> bool {
    // JS Map/Set SameValueZero.
    match (crate::js::as_number(a), crate::js::as_number(b)) {
        (Some(x), Some(y)) => x == y || (x.is_nan() && y.is_nan()),
        _ => strict_eq(a, b),
    }
}

fn to_number(v: &Value) -> f64 {
    if let Some(n) = crate::js::as_number(v) {
        return n;
    }
    match v {
        Value::Bool(b) => f64::from(u8::from(*b)),
        Value::Null => 0.0,
        Value::Array(a) => to_number(&Value::String(
            a.iter().map(elem_string).collect::<Vec<_>>().join(","),
        )),
        Value::Object(_) => f64::NAN,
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

fn marker(v: &Value, key: &'static str) -> Option<Value> {
    match v {
        Value::Object(map) if map.len() == 1 => map.get(key).cloned(),
        _ => None,
    }
}

/// Transform bridge markers into plain values for JSON.stringify;
/// `Err` where JS throws (BigInt anywhere).
fn jsify(v: &Value) -> Result<Option<Value>, String> {
    if crate::js::is_undefined(v) {
        return Ok(None);
    }
    if marker(v, "$bigint").is_some() {
        return Err("TypeError: Do not know how to serialize a BigInt".to_string());
    }
    if let Some(date) = marker(v, "$date").and_then(|val| val.as_str().map(str::to_string)) {
        return Ok(Some(Value::String(date)));
    }
    if let Some(units) = marker(v, "$utf16").and_then(|val| match val {
        Value::Array(items) => Some(items),
        _ => None,
    }) {
        let units: Vec<u16> = units
            .iter()
            .filter_map(|u| u.as_u64().and_then(|n| u16::try_from(n).ok()))
            .collect();
        return Ok(Some(Value::String(String::from_utf16_lossy(&units))));
    }
    match v {
        Value::Number(n) => Ok(Some(match n.as_f64() {
            Some(x) if x.is_finite() && x.fract() == 0.0 && x.abs() < 9.0e15 => {
                Value::Number((x as i64).into())
            }
            Some(x) if x.is_finite() => {
                Value::Number(serde_json::Number::from_f64(x).unwrap_or_else(|| 0.into()))
            }
            _ => Value::Null,
        })),
        Value::Array(items) => {
            let converted: Result<Vec<Value>, String> = items
                .iter()
                .map(|i| Ok(jsify(i)?.unwrap_or(Value::Null)))
                .collect();
            Ok(Some(Value::Array(converted?)))
        }
        Value::Object(map) => {
            let mut out = Map::new();
            for (k, val) in map {
                if let Some(converted) = jsify(val)? {
                    out.insert(k.clone(), converted);
                }
            }
            Ok(Some(Value::Object(out)))
        }
        other => Ok(Some(other.clone())),
    }
}

/// JS `JSON.stringify(value)` (compact); `None` where JS yields undefined.
fn stringify_compact(v: &Value) -> Result<Option<String>, String> {
    Ok(jsify(v)?.map(|converted| serde_json::to_string(&converted).unwrap_or_default()))
}

fn structured_error_message(error: &Value) -> Result<Value, String> {
    if !js_truthy(error) {
        return Ok(Value::String("Session error occurred".to_string()));
    }
    if let Value::String(s) = error {
        return Ok(Value::String(s.clone()));
    }
    let message = prop_loose(error, "message");
    if js_truthy(&message) {
        return Ok(message);
    }
    let data = prop_loose(error, "data");
    let data_message = prop_loose(&data, "message");
    if js_truthy(&data_message) {
        return Ok(data_message);
    }
    Ok(match stringify_compact(error)? {
        Some(text) => Value::String(text),
        None => crate::js::undefined(),
    })
}

fn nullish_or(v: Value, fallback: Value) -> Value {
    if v.is_null() || crate::js::is_undefined(&v) {
        fallback
    } else {
        v
    }
}

fn obj(entries: Vec<(&str, Value)>) -> Value {
    let mut map = Map::new();
    for (k, v) in entries {
        map.insert(k.to_string(), v);
    }
    Value::Object(map)
}

/// Port of `toSessionValue` (`v2-shape.ts`).
pub fn to_session_value(info: Value) -> Result<Value, String> {
    let id = prop_strict(&info, "id")?;
    let location = prop_loose(&info, "location");
    let directory = nullish_or(
        prop_loose(&location, "directory"),
        Value::String(String::new()),
    );
    let time = prop_loose(&info, "time");
    let mut out = Map::new();
    out.insert("id".to_string(), id);
    out.insert("slug".to_string(), Value::String(String::new()));
    out.insert("projectID".to_string(), prop_loose(&info, "projectID"));
    out.insert("directory".to_string(), directory);
    out.insert("parentID".to_string(), prop_loose(&info, "parentID"));
    out.insert(
        "title".to_string(),
        nullish_or(prop_loose(&info, "title"), Value::String(String::new())),
    );
    out.insert("version".to_string(), Value::String(String::new()));
    let agent = prop_loose(&info, "agent");
    if !crate::js::is_undefined(&agent) {
        out.insert("agent".to_string(), agent);
    }
    let model = prop_loose(&info, "model");
    if js_truthy(&model) {
        out.insert(
            "model".to_string(),
            obj(vec![
                ("providerID", prop_loose(&model, "providerID")),
                ("modelID", prop_loose(&model, "id")),
            ]),
        );
    }
    let mut time_map = Map::new();
    time_map.insert(
        "created".to_string(),
        nullish_or(prop_loose(&time, "created"), Value::Number(0.into())),
    );
    time_map.insert(
        "updated".to_string(),
        nullish_or(prop_loose(&time, "updated"), Value::Number(0.into())),
    );
    time_map.insert("archived".to_string(), prop_loose(&time, "archived"));
    let idle = prop_loose(&time, "idle");
    if !crate::js::is_undefined(&idle) {
        time_map.insert("idle".to_string(), idle);
    }
    out.insert("time".to_string(), Value::Object(time_map));
    let revert = prop_loose(&info, "revert");
    let revert_out = if js_truthy(&revert) {
        obj(vec![
            ("messageID", prop_loose(&revert, "messageID")),
            ("partID", prop_loose(&revert, "partID")),
        ])
    } else {
        crate::js::undefined()
    };
    out.insert("revert".to_string(), revert_out);
    Ok(Value::Object(out))
}

fn attachment_url(f: &Value) -> Result<Value, String> {
    let uri = prop_strict(f, "uri")?;
    if js_truthy(&uri) {
        return Ok(uri);
    }
    let data = prop_loose(f, "data");
    let mime = prop_loose(f, "mime");
    if js_truthy(&data) && js_truthy(&mime) {
        return Ok(Value::String(format!(
            "data:{};base64,{}",
            js_string(&mime),
            js_string(&data)
        )));
    }
    let source = prop_loose(f, "source");
    let path = prop_loose(&source, "path");
    if js_truthy(&path) {
        return Ok(path);
    }
    Ok(Value::String(String::new()))
}

fn iterable_items(v: &Value) -> Result<Vec<Value>, String> {
    match v {
        Value::Array(items) => Ok(items.clone()),
        Value::String(text) => Ok(text.chars().map(|c| Value::String(c.to_string())).collect()),
        _ => Err("TypeError: value is not iterable".to_string()),
    }
}

fn user_parts(message_id: &Value, msg: &Value) -> Result<Vec<Value>, String> {
    let mut parts: Vec<Value> = Vec::new();
    let text = prop_loose(msg, "text");
    if js_truthy(&text) {
        parts.push(obj(vec![
            (
                "id",
                Value::String(format!("{}-text", js_string(message_id))),
            ),
            ("messageID", message_id.clone()),
            ("type", Value::String("text".to_string())),
            ("text", text),
        ]));
    }
    let files = prop_loose(msg, "files");
    if js_truthy(&files) {
        for f in &iterable_items(&files)? {
            let url = attachment_url(f)?;
            if !js_truthy(&url) {
                continue;
            }
            parts.push(obj(vec![
                (
                    "id",
                    Value::String(format!("{}-file-{}", js_string(message_id), parts.len())),
                ),
                ("messageID", message_id.clone()),
                ("type", Value::String("file".to_string())),
                ("mime", prop_loose(f, "mime")),
                ("url", url),
                ("filename", prop_loose(f, "name")),
            ]));
        }
    }
    Ok(parts)
}

fn tool_output(content: &Value) -> Result<Value, String> {
    if content.is_null() || crate::js::is_undefined(content) {
        return Ok(crate::js::undefined());
    }
    let Value::Array(items) = content else {
        return Err("TypeError: content.map is not a function".to_string());
    };
    if items.is_empty() {
        return Ok(crate::js::undefined());
    }
    let mut texts: Vec<Value> = Vec::new();
    for c in items {
        let ty = prop_strict(c, "type")?;
        let entry = if ty == Value::String("text".to_string()) {
            prop_loose(c, "text")
        } else {
            let uri = prop_loose(c, "uri");
            if js_truthy(&uri) {
                let name = prop_loose(c, "name");
                let shown = if js_truthy(&name) {
                    js_string(&name)
                } else {
                    js_string(&uri)
                };
                Value::String(format!("[{shown}]"))
            } else {
                Value::String(String::new())
            }
        };
        if js_truthy(&entry) {
            texts.push(entry);
        }
    }
    if texts.is_empty() {
        return Ok(crate::js::undefined());
    }
    Ok(Value::String(
        texts.iter().map(js_string).collect::<Vec<_>>().join("\n"),
    ))
}

fn map_tool_state(state: &Value) -> Result<Value, String> {
    if !js_truthy(state) {
        return Ok(obj(vec![("status", Value::String("pending".to_string()))]));
    }
    let metadata = prop_loose(state, "metadata");
    let title_raw = prop_loose(&metadata, "title");
    let title = match &title_raw {
        Value::String(_) => title_raw.clone(),
        _ => crate::js::undefined(),
    };
    let status = prop_strict(state, "status")?;
    let input = prop_loose(state, "input");
    if status == Value::String("streaming".to_string())
        || status == Value::String("running".to_string())
    {
        return Ok(obj(vec![
            ("status", Value::String("running".to_string())),
            ("input", input),
            ("title", title),
        ]));
    }
    if status == Value::String("completed".to_string()) {
        return Ok(obj(vec![
            ("status", Value::String("completed".to_string())),
            ("input", input),
            ("output", tool_output(&prop_loose(state, "content"))?),
            ("title", title),
        ]));
    }
    Ok(obj(vec![
        ("status", Value::String("error".to_string())),
        ("input", input),
        ("output", tool_output(&prop_loose(state, "content"))?),
        ("title", title),
        (
            "error",
            obj(vec![(
                "message",
                structured_error_message(&prop_loose(state, "error"))?,
            )]),
        ),
    ]))
}

fn assistant_parts(message_id: &Value, content: &Value) -> Result<Vec<Value>, String> {
    let mut parts: Vec<Value> = Vec::new();
    if content.is_null() || crate::js::is_undefined(content) {
        return Ok(parts);
    }
    let items = match content {
        Value::Array(items) => items.clone(),
        Value::String(text) => text.chars().map(|c| Value::String(c.to_string())).collect(),
        _ => return Ok(parts),
    };
    for (i, c) in items.iter().enumerate() {
        let ty = prop_strict(c, "type")?;
        if ty == Value::String("text".to_string()) || ty == Value::String("reasoning".to_string()) {
            let text = nullish_or(prop_loose(c, "text"), Value::String(String::new()));
            parts.push(obj(vec![
                (
                    "id",
                    Value::String(format!("{}-{}-{i}", js_string(message_id), js_string(&ty))),
                ),
                ("messageID", message_id.clone()),
                ("type", ty),
                ("text", text),
            ]));
            continue;
        }
        if ty == Value::String("tool".to_string()) {
            let cid = prop_loose(c, "id");
            let suffix = if js_truthy(&cid) {
                js_string(&cid)
            } else {
                crate::js::number_to_string(i as f64)
            };
            let time_v = prop_loose(c, "time");
            parts.push(obj(vec![
                (
                    "id",
                    Value::String(format!("{}-tool-{suffix}", js_string(message_id))),
                ),
                ("messageID", message_id.clone()),
                ("type", Value::String("tool".to_string())),
                ("tool", prop_loose(c, "name")),
                ("callID", cid),
                ("state", map_tool_state(&prop_loose(c, "state"))?),
                (
                    "time",
                    obj(vec![
                        ("start", prop_loose(&time_v, "created")),
                        ("end", prop_loose(&time_v, "completed")),
                    ]),
                ),
            ]));
        }
    }
    Ok(parts)
}

/// Port of `toMessageWithPartsValue` (`v2-shape.ts`).
pub fn to_message_with_parts_value(messages: Value) -> Result<Value, String> {
    let items = iterable_items(&messages)?;
    let mut out: Vec<Value> = Vec::new();
    for m in &items {
        let ty = prop_strict(m, "type")?;
        let id = prop_loose(m, "id");
        let session_id = nullish_or(prop_loose(m, "sessionID"), Value::String(String::new()));
        let time_v = prop_loose(m, "time");
        let created = nullish_or(prop_loose(&time_v, "created"), Value::Number(0.into()));
        let agent = prop_loose(m, "agent");
        let model_v = prop_loose(m, "model");
        if ty == Value::String("user".to_string()) {
            let model = if js_truthy(&model_v) {
                obj(vec![
                    ("providerID", prop_loose(&model_v, "providerID")),
                    ("modelID", prop_loose(&model_v, "id")),
                ])
            } else {
                crate::js::undefined()
            };
            let info = obj(vec![
                ("id", id.clone()),
                ("sessionID", session_id),
                ("role", Value::String("user".to_string())),
                ("time", obj(vec![("created", created)])),
                ("agent", agent),
                ("model", model),
            ]);
            out.push(obj(vec![
                ("info", info),
                ("parts", Value::Array(user_parts(&id, m)?)),
            ]));
            continue;
        }
        if ty == Value::String("assistant".to_string()) {
            let tokens_v = prop_loose(m, "tokens");
            let tokens = if js_truthy(&tokens_v) {
                obj(vec![
                    ("input", prop_loose(&tokens_v, "input")),
                    ("output", prop_loose(&tokens_v, "output")),
                    ("reasoning", prop_loose(&tokens_v, "reasoning")),
                    ("cache", prop_loose(&tokens_v, "cache")),
                ])
            } else {
                crate::js::undefined()
            };
            let error_v = prop_loose(m, "error");
            let error_out = if js_truthy(&error_v) {
                obj(vec![("message", structured_error_message(&error_v)?)])
            } else {
                crate::js::undefined()
            };
            let info = obj(vec![
                ("id", id.clone()),
                ("sessionID", session_id),
                ("role", Value::String("assistant".to_string())),
                (
                    "time",
                    obj(vec![
                        ("created", created),
                        ("completed", prop_loose(&time_v, "completed")),
                    ]),
                ),
                ("agent", agent),
                ("modelID", prop_loose(&model_v, "id")),
                ("providerID", prop_loose(&model_v, "providerID")),
                ("cost", prop_loose(m, "cost")),
                ("tokens", tokens),
                ("error", error_out),
                ("finish", prop_loose(m, "finish")),
            ]);
            out.push(obj(vec![
                ("info", info),
                (
                    "parts",
                    Value::Array(assistant_parts(&id, &prop_loose(m, "content"))?),
                ),
            ]));
        }
    }
    Ok(Value::Array(out))
}

/// Port of `toPermissionRequestValue` (`v2-shape.ts`).
pub fn to_permission_request_value(req: Value) -> Result<Value, String> {
    let id = prop_strict(&req, "id")?;
    let session_id = prop_loose(&req, "sessionID");
    let action = prop_loose(&req, "action");
    let resources = prop_loose(&req, "resources");
    let patterns = if js_truthy(&resources) {
        resources
    } else {
        Value::Array(vec![])
    };
    let metadata = prop_loose(&req, "metadata");
    let metadata = if js_truthy(&metadata) {
        metadata
    } else {
        Value::Object(Map::new())
    };
    let source = prop_loose(&req, "source");
    let source_type = prop_loose(&source, "type");
    let source_mid = prop_loose(&source, "messageID");
    let tool = if source_type == Value::String("tool".to_string()) && js_truthy(&source_mid) {
        let call_id = nullish_or(prop_loose(&source, "id"), Value::String(String::new()));
        obj(vec![("messageID", source_mid), ("callID", call_id)])
    } else {
        crate::js::undefined()
    };
    Ok(obj(vec![
        ("id", id),
        ("sessionID", session_id),
        ("permission", action),
        ("patterns", patterns),
        ("metadata", metadata),
        ("tool", tool),
    ]))
}

fn answer_fields(fields: &Value) -> Result<Vec<Value>, String> {
    if !js_truthy(fields) {
        return Ok(vec![]);
    }
    let items = match fields {
        Value::Array(items) => items.clone(),
        _ => return Err("TypeError: fields.filter is not a function".to_string()),
    };
    let mut out = Vec::new();
    for f in &items {
        let ty = prop_strict(f, "type")?;
        if ty != Value::String("external".to_string()) {
            out.push(f.clone());
        }
    }
    Ok(out)
}

fn first_truthy(values: &[&Value]) -> Value {
    for v in values {
        if js_truthy(v) {
            return (*v).clone();
        }
    }
    values
        .last()
        .map(|v| (*v).clone())
        .unwrap_or_else(crate::js::undefined)
}

/// Port of `toQuestionRequestValue` (`v2-shape.ts`).
pub fn to_question_request_value(form: Value) -> Result<Value, String> {
    let fields_raw = prop_strict(&form, "fields")?;
    let fields = answer_fields(&fields_raw)?;
    let mut questions: Vec<Value> = Vec::new();
    for f in &fields {
        let options_raw = prop_loose(f, "options");
        let option_items: Vec<Value> = if js_truthy(&options_raw) {
            match &options_raw {
                Value::Array(items) => items.clone(),
                _ => return Err("TypeError: options.map is not a function".to_string()),
            }
        } else {
            Vec::new()
        };
        let mut options: Vec<Value> = Vec::new();
        for o in &option_items {
            let label_raw = prop_strict(o, "label")?;
            let value_raw = prop_loose(o, "value");
            let label = if js_truthy(&label_raw) {
                label_raw
            } else {
                value_raw
            };
            options.push(obj(vec![
                ("label", label),
                ("description", {
                    let d = prop_loose(o, "description");
                    if js_truthy(&d) {
                        d
                    } else {
                        Value::String(String::new())
                    }
                }),
            ]));
        }
        let description = prop_loose(f, "description");
        let title = prop_loose(f, "title");
        let key = prop_loose(f, "key");
        let question = first_truthy(&[&description, &title, &key]);
        let header = first_truthy(&[&title, &key]);
        let ty = prop_loose(f, "type");
        if ty == Value::String("boolean".to_string()) {
            questions.push(obj(vec![
                ("question", question),
                ("header", header),
                (
                    "options",
                    Value::Array(vec![
                        obj(vec![("label", s_("Yes")), ("description", s_(""))]),
                        obj(vec![("label", s_("No")), ("description", s_(""))]),
                    ]),
                ),
                ("multiple", Value::Bool(false)),
                ("custom", Value::Bool(false)),
            ]));
            continue;
        }
        let has_options = !options.is_empty();
        let custom_v = prop_loose(f, "custom");
        let type_ok = matches!(
            ty,
            Value::String(ref t) if t == "string" || t == "number" || t == "integer"
        );
        let custom = custom_v != Value::Bool(false) && (type_ok || !has_options);
        questions.push(obj(vec![
            ("question", question),
            ("header", header),
            ("options", Value::Array(options)),
            (
                "multiple",
                Value::Bool(ty == Value::String("multiselect".to_string())),
            ),
            ("custom", Value::Bool(custom)),
        ]));
    }
    Ok(obj(vec![
        ("id", prop_loose(&form, "id")),
        ("sessionID", prop_loose(&form, "sessionID")),
        ("questions", Value::Array(questions)),
        ("tool", crate::js::undefined()),
    ]))
}

fn s_(x: &str) -> Value {
    Value::String(x.to_string())
}

fn at_index(items: &[Value], i: usize) -> Value {
    items.get(i).cloned().unwrap_or_else(crate::js::undefined)
}

/// Port of `formAnswerFromFieldsValue` (`v2-shape.ts`).
pub fn form_answer_from_fields_value(fields: Value, answers: Value) -> Result<Value, String> {
    let field_items: Vec<Value> = match &fields {
        Value::Array(items) => items.clone(),
        Value::String(text) => text.chars().map(|c| Value::String(c.to_string())).collect(),
        _ => Vec::new(),
    };
    let answer_items: Vec<Value> = match &answers {
        Value::Array(items) => items.clone(),
        Value::String(text) => text.chars().map(|c| Value::String(c.to_string())).collect(),
        _ => Vec::new(),
    };
    let mut answer = Map::new();
    for (i, f) in field_items.iter().enumerate() {
        let selected = at_index(&answer_items, i);
        let selected_items: Vec<Value> = match &selected {
            Value::Array(items) => items.clone(),
            Value::String(text) => text.chars().map(|c| Value::String(c.to_string())).collect(),
            _ => Vec::new(),
        };
        if selected_items.is_empty() {
            continue;
        }
        let ty = prop_strict(f, "type")?;
        let key = js_string(&prop_loose(f, "key"));
        let value_of = |label: &Value| -> Result<Value, String> {
            let options = prop_loose(f, "options");
            if js_truthy(&options) {
                let Value::Array(opts) = &options else {
                    return Err("TypeError: options.find is not a function".to_string());
                };
                for o in opts {
                    let o_label = prop_strict(o, "label")?;
                    let o_value = prop_loose(o, "value");
                    let shown = if js_truthy(&o_label) {
                        o_label
                    } else {
                        o_value.clone()
                    };
                    if strict_eq(&shown, label) {
                        return Ok(o_value);
                    }
                }
            }
            Ok(label.clone())
        };
        if ty == Value::String("multiselect".to_string()) {
            if !matches!(&selected, Value::Array(_)) {
                return Err("TypeError: selected.map is not a function".to_string());
            }
            let mapped: Result<Vec<Value>, String> = selected_items.iter().map(value_of).collect();
            answer.insert(key, Value::Array(mapped?));
        } else if ty == Value::String("boolean".to_string()) {
            let first = &selected_items[0];
            let yes = *first == Value::String("Yes".to_string())
                || *first == Value::String("true".to_string());
            answer.insert(key, Value::Bool(yes));
        } else if ty == Value::String("number".to_string())
            || ty == Value::String("integer".to_string())
        {
            let n = to_number(&selected_items[0]);
            if !n.is_nan() {
                answer.insert(key, crate::js::number(n));
            }
        } else {
            answer.insert(key, value_of(&selected_items[0])?);
        }
    }
    Ok(Value::Object(answer))
}

/// Port of `toAgentValue` (`v2-shape.ts`).
pub fn to_agent_value(a: Value) -> Result<Value, String> {
    let id = prop_strict(&a, "id")?;
    let model = prop_loose(&a, "model");
    let model_out = if js_truthy(&model) {
        obj(vec![
            ("modelID", prop_loose(&model, "id")),
            ("providerID", prop_loose(&model, "providerID")),
        ])
    } else {
        crate::js::undefined()
    };
    Ok(obj(vec![
        ("name", id),
        ("description", prop_loose(&a, "description")),
        ("mode", prop_loose(&a, "mode")),
        ("hidden", prop_loose(&a, "hidden")),
        ("color", prop_loose(&a, "color")),
        ("model", model_out),
        ("options", Value::Object(Map::new())),
        ("steps", prop_loose(&a, "steps")),
    ]))
}

/// Port of `toCommandValue` (`v2-shape.ts`).
pub fn to_command_value(c: Value) -> Result<Value, String> {
    let name = prop_strict(&c, "name")?;
    Ok(obj(vec![
        ("name", name),
        ("description", prop_loose(&c, "description")),
        ("template", Value::String(String::new())),
        ("hints", Value::Array(vec![])),
        ("mcp", Value::Bool(false)),
    ]))
}

/// Port of `toProjectValue` (`v2-shape.ts`).
pub fn to_project_value(p: Value) -> Result<Value, String> {
    let id = prop_strict(&p, "id")?;
    let canonical = prop_loose(&p, "canonical");
    Ok(obj(vec![
        ("id", id),
        ("name", canonical.clone()),
        (
            "path",
            obj(vec![
                ("cwd", canonical.clone()),
                ("root", canonical.clone()),
                ("absolute", canonical),
            ]),
        ),
    ]))
}

fn collapse_slashes(s: &str) -> String {
    let mut out = String::new();
    let mut last_slash = false;
    for c in s.chars() {
        if c == '/' {
            if !last_slash {
                out.push(c);
            }
            last_slash = true;
        } else {
            out.push(c);
            last_slash = false;
        }
    }
    out
}

/// Port of `toFileEntriesValue` (`v2-shape.ts`).
pub fn to_file_entries_value(location: Value, entries: Value) -> Result<Value, String> {
    let base = nullish_or(
        prop_loose(&location, "directory"),
        Value::String(String::new()),
    );
    let items: Vec<Value> = match &entries {
        Value::Array(items) => items.clone(),
        Value::String(text) => text.chars().map(|c| Value::String(c.to_string())).collect(),
        _ => return Err("TypeError: entries.map is not a function".to_string()),
    };
    let mut out: Vec<Value> = Vec::new();
    for e in &items {
        let path_v = prop_strict(e, "path")?;
        let Value::String(path_text) = &path_v else {
            return Err("TypeError: path.split is not a function".to_string());
        };
        let segments: Vec<&str> = path_text.split('/').filter(|seg| !seg.is_empty()).collect();
        let last_segment = segments.last().copied().unwrap_or(path_text.as_str());
        let name = if last_segment.is_empty() {
            path_text.clone()
        } else {
            last_segment.to_string()
        };
        let absolute = if path_text.starts_with('/') {
            path_v.clone()
        } else {
            Value::String(collapse_slashes(&format!(
                "{}/{}",
                js_string(&base),
                path_text
            )))
        };
        out.push(obj(vec![
            ("name", Value::String(name)),
            ("path", path_v),
            ("absolute", absolute),
            ("type", prop_loose(e, "type")),
            ("ignored", Value::Bool(false)),
        ]));
    }
    Ok(Value::Array(out))
}

fn js_object_from_pairs(pairs: Vec<(String, Value)>) -> Value {
    let index_of = |key: &str| -> Option<u32> {
        if key.is_empty() || !key.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        if key.len() > 1 && key.starts_with('0') {
            return None;
        }
        let n: u32 = key.parse().ok()?;
        (n < u32::MAX).then_some(n)
    };
    let mut indexed: Vec<(u32, usize)> = pairs
        .iter()
        .enumerate()
        .filter_map(|(i, (k, _))| index_of(k).map(|n| (n, i)))
        .collect();
    indexed.sort();
    let mut map = Map::new();
    for &(_, i) in &indexed {
        map.insert(pairs[i].0.clone(), pairs[i].1.clone());
    }
    for (k, v) in &pairs {
        if index_of(k).is_none() {
            map.insert(k.clone(), v.clone());
        }
    }
    Value::Object(map)
}

fn includes_str(v: &Value, needle: &str) -> Result<bool, String> {
    match v {
        Value::Array(items) => Ok(items
            .iter()
            .any(|i| *i == Value::String(needle.to_string()))),
        Value::String(s) => Ok(s.contains(needle)),
        _ => {
            if js_truthy(v) {
                Err("TypeError: value.includes is not a function".to_string())
            } else {
                Ok(false)
            }
        }
    }
}

fn iterable_or_empty(v: &Value) -> Result<Vec<Value>, String> {
    if !js_truthy(v) {
        return Ok(vec![]);
    }
    match v {
        Value::Array(items) => Ok(items.clone()),
        Value::String(text) => Ok(text.chars().map(|c| Value::String(c.to_string())).collect()),
        _ => Err("TypeError: value is not iterable".to_string()),
    }
}

type ProviderEntry = (Value, Value, Vec<(String, Value)>);

/// Port of `toProviderCatalogValue` (`v2-shape.ts`).
pub fn to_provider_catalog_value(
    providers: Value,
    models: Value,
    default_model: Value,
) -> Result<Value, String> {
    // (provider key, entry object with models as ordered pairs)
    let mut by_provider: Vec<ProviderEntry> = Vec::new();
    let find_entry = |list: &Vec<ProviderEntry>, key: &Value| -> Option<usize> {
        list.iter().position(|(k, _, _)| key_eq(k, key))
    };
    for p in &iterable_or_empty(&providers)? {
        let pid = prop_strict(p, "id")?;
        by_provider.push((
            pid.clone(),
            obj(vec![("id", pid), ("name", prop_loose(p, "name"))]),
            Vec::new(),
        ));
    }
    let mut connected: Vec<Value> = Vec::new();
    for m in &iterable_or_empty(&models)? {
        let provider_id = prop_strict(m, "providerID")?;
        if find_entry(&by_provider, &provider_id).is_none() {
            by_provider.push((
                provider_id.clone(),
                obj(vec![
                    ("id", provider_id.clone()),
                    ("name", provider_id.clone()),
                ]),
                Vec::new(),
            ));
        }
        if prop_loose(m, "enabled") == Value::Bool(false) {
            continue;
        }
        if !connected.iter().any(|c| key_eq(c, &provider_id)) {
            connected.push(provider_id.clone());
        }
        let variants_raw = prop_loose(m, "variants");
        let variant_items = iterable_or_empty(&variants_raw)?;
        let mut variant_pairs: Vec<(String, Value)> = Vec::new();
        for v in &variant_items {
            let vid = prop_strict(v, "id")?;
            let settings = prop_loose(v, "settings");
            let reasoning = prop_loose(&settings, "reasoning");
            let effort = prop_loose(&reasoning, "effort");
            let entry = obj(vec![("reasoningEffort", effort)]);
            let key = js_string(&vid);
            match variant_pairs.iter_mut().find(|(k, _)| *k == key) {
                Some((_, slot)) => *slot = entry,
                None => variant_pairs.push((key, entry)),
            }
        }
        let capabilities = prop_loose(m, "capabilities");
        let input_v = prop_loose(&capabilities, "input");
        let input_list = if js_truthy(&input_v) {
            input_v.clone()
        } else {
            Value::Array(vec![])
        };
        let attachment = includes_str(&input_list, "image")?;
        let mut reasoning_flag = includes_str(&input_list, "reasoning")?;
        if !reasoning_flag {
            for v in &variant_items {
                let settings = prop_loose(v, "settings");
                let reasoning = prop_loose(&settings, "reasoning");
                if js_truthy(&reasoning) && prop_loose(&reasoning, "enabled") != Value::Bool(false)
                {
                    reasoning_flag = true;
                    break;
                }
            }
        }
        let cost_raw = prop_loose(m, "cost");
        let cost0 = match &cost_raw {
            Value::Array(items) => items.first().cloned().unwrap_or_else(crate::js::undefined),
            Value::String(text) => text
                .chars()
                .next()
                .map(|c| Value::String(c.to_string()))
                .unwrap_or_else(crate::js::undefined),
            _ => crate::js::undefined(),
        };
        let cost_out = if js_truthy(&cost0) {
            obj(vec![
                ("input", prop_loose(&cost0, "input")),
                ("output", prop_loose(&cost0, "output")),
            ])
        } else {
            crate::js::undefined()
        };
        let limit_v = prop_loose(m, "limit");
        let name_v = prop_loose(m, "name");
        let model_id_v = prop_loose(m, "modelID");
        let model_entry = obj(vec![
            ("id", prop_strict(m, "id")?),
            (
                "name",
                if js_truthy(&name_v) {
                    name_v
                } else {
                    model_id_v.clone()
                },
            ),
            ("attachment", Value::Bool(attachment)),
            ("reasoning", Value::Bool(reasoning_flag)),
            (
                "tool_call",
                Value::Bool(js_truthy(&prop_loose(&capabilities, "tools"))),
            ),
            ("cost", cost_out),
            (
                "limit",
                obj(vec![
                    (
                        "context",
                        nullish_or(prop_loose(&limit_v, "context"), Value::Number(0.into())),
                    ),
                    (
                        "output",
                        nullish_or(prop_loose(&limit_v, "output"), Value::Number(0.into())),
                    ),
                ]),
            ),
            ("status", prop_loose(m, "status")),
            (
                "variants",
                if variant_pairs.is_empty() {
                    crate::js::undefined()
                } else {
                    js_object_from_pairs(variant_pairs)
                },
            ),
        ]);
        let idx = find_entry(&by_provider, &provider_id).unwrap_or(0);
        let model_key = js_string(&model_id_v_for_key(m));
        let models_list = &mut by_provider[idx].2;
        match models_list.iter_mut().find(|(k, _)| *k == model_key) {
            Some((_, slot)) => *slot = model_entry,
            None => models_list.push((model_key, model_entry)),
        }
    }
    let mut default_pairs: Vec<(String, Value)> = Vec::new();
    if js_truthy(&default_model) {
        let pid = prop_loose(&default_model, "providerID");
        let mid = prop_loose(&default_model, "id");
        default_pairs.push((js_string(&pid), mid));
    }
    let all: Vec<Value> = by_provider
        .into_iter()
        .filter(|(_, _, models_list)| !models_list.is_empty())
        .map(|(_, entry, models_list)| {
            let mut map = match entry {
                Value::Object(m) => m,
                _ => Map::new(),
            };
            map.insert("models".to_string(), js_object_from_pairs(models_list));
            // Rebuild in id/name/models order.
            let id = map.get("id").cloned().unwrap_or_else(crate::js::undefined);
            let name = map
                .get("name")
                .cloned()
                .unwrap_or_else(crate::js::undefined);
            let models_obj = map
                .get("models")
                .cloned()
                .unwrap_or_else(crate::js::undefined);
            obj(vec![("id", id), ("name", name), ("models", models_obj)])
        })
        .collect();
    Ok(obj(vec![
        ("all", Value::Array(all)),
        ("default", js_object_from_pairs(default_pairs)),
        ("connected", Value::Array(connected)),
    ]))
}

fn model_id_v_for_key(m: &Value) -> Value {
    prop_loose(m, "id")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conversions() {
        let s = to_session_value(
            serde_json::json!({"id": "s", "projectID": "p", "time": {"created": 1, "updated": 2}}),
        )
        .unwrap();
        assert_eq!(s["directory"], "");
        let catalog = to_provider_catalog_value(
            serde_json::json!([{"id": "prov", "name": "P"}]),
            serde_json::json!([{"id": "m1", "modelID": "mid", "providerID": "prov", "name": "M", "capabilities": {"tools": true, "input": [], "output": []}, "limit": {"context": 1, "output": 1}}]),
            Value::Null,
        )
        .unwrap();
        assert_eq!(catalog["all"][0]["models"]["m1"]["name"], "M");
    }
}
