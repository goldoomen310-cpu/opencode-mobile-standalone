//! Rust port of the `Value` cores of `demo-script.ts` builders.
#![forbid(unsafe_code)]

use serde_json::{Map, Value};

fn n(x: f64) -> Value {
    crate::js::number(x)
}

fn s(x: &str) -> Value {
    Value::String(x.to_string())
}

fn obj(entries: Vec<(&str, Value)>) -> Value {
    let mut map = Map::new();
    for (k, v) in entries {
        map.insert(k.to_string(), v);
    }
    Value::Object(map)
}

fn follow_up(now: f64, id: &str, part_id: &str, text: &str) -> Value {
    obj(vec![
        (
            "message",
            obj(vec![
                ("id", s(id)),
                ("sessionID", s("demo-session")),
                ("role", s("assistant")),
                (
                    "time",
                    obj(vec![("created", n(now)), ("completed", n(now))]),
                ),
                ("modelID", s("claude-opus-4-6")),
                ("providerID", s("anthropic")),
            ]),
        ),
        (
            "parts",
            Value::Array(vec![obj(vec![
                ("id", s(part_id)),
                ("messageID", s(id)),
                ("type", s("text")),
                ("text", s(text)),
            ])]),
        ),
    ])
}

/// Port of `buildDemoScriptValue` (`demo-script.ts`).
pub fn build_demo_script_value(now: f64) -> Result<Value, String> {
    let user = obj(vec![
        ("id", s("demo-msg-user")),
        ("sessionID", s("demo-session")),
        ("role", s("user")),
        ("time", obj(vec![("created", n(now - 9000.0))])),
    ]);
    let assistant = obj(vec![
        ("id", s("demo-msg-assistant")),
        ("sessionID", s("demo-session")),
        ("role", s("assistant")),
        (
            "time",
            obj(vec![
                ("created", n(now - 8000.0)),
                ("completed", n(now - 1000.0)),
            ]),
        ),
        ("modelID", s("claude-opus-4-6")),
        ("providerID", s("anthropic")),
        (
            "tokens",
            obj(vec![("input", n(812.0)), ("output", n(246.0))]),
        ),
        ("cost", n(0.0143)),
    ]);
    let parts = obj(vec![
        (
            "demo-msg-user",
            Value::Array(vec![obj(vec![
                ("id", s("demo-part-user-text")),
                ("messageID", s("demo-msg-user")),
                ("type", s("text")),
                (
                    "text",
                    s(
                        "The login button doesn't respond on Android when the keyboard is open — can you fix it?",
                    ),
                ),
            ])]),
        ),
        (
            "demo-msg-assistant",
            Value::Array(vec![
                obj(vec![
                    ("id", s("demo-part-reasoning")),
                    ("messageID", s("demo-msg-assistant")),
                    ("type", s("reasoning")),
                    (
                        "text",
                        s(
                            "The tap handler on the login button isn't firing while the Android keyboard is open — likely the surrounding scroll view is swallowing the first tap to dismiss the keyboard instead of forwarding it to the button. Let me check the handler and confirm.",
                        ),
                    ),
                ]),
                obj(vec![
                    ("id", s("demo-part-text-search")),
                    ("messageID", s("demo-msg-assistant")),
                    ("type", s("text")),
                    (
                        "text",
                        s(
                            "Found it — keyboardShouldPersistTaps isn't set on the form's scroll view, so Android eats the first tap. Searching for the file...",
                        ),
                    ),
                ]),
                obj(vec![
                    ("id", s("demo-part-tool-search")),
                    ("messageID", s("demo-msg-assistant")),
                    ("type", s("tool")),
                    ("tool", s("grep")),
                    ("callID", s("demo-call-search")),
                    (
                        "state",
                        obj(vec![
                            ("status", s("completed")),
                            ("title", s("Search: onPress in LoginButton")),
                            (
                                "input",
                                obj(vec![
                                    ("pattern", s("onPress")),
                                    ("path", s("src/components/LoginButton.tsx")),
                                ]),
                            ),
                            ("output", s("12: onPress={handleLogin}")),
                            (
                                "time",
                                obj(vec![("start", n(now - 6500.0)), ("end", n(now - 6200.0))]),
                            ),
                        ]),
                    ),
                ]),
                obj(vec![
                    ("id", s("demo-part-text-edit")),
                    ("messageID", s("demo-msg-assistant")),
                    ("type", s("text")),
                    (
                        "text",
                        s(
                            "Adding keyboardShouldPersistTaps=\"handled\" so taps reach the button even while the keyboard is up.",
                        ),
                    ),
                ]),
                obj(vec![
                    ("id", s("demo-part-tool-edit")),
                    ("messageID", s("demo-msg-assistant")),
                    ("type", s("tool")),
                    ("tool", s("edit")),
                    ("callID", s("demo-call-edit")),
                    (
                        "state",
                        obj(vec![
                            ("status", s("completed")),
                            ("title", s("Edit src/components/LoginButton.tsx")),
                            (
                                "input",
                                obj(vec![
                                    ("filePath", s("src/components/LoginButton.tsx")),
                                    (
                                        "oldString",
                                        s("<ScrollView contentContainerStyle={styles.form}>"),
                                    ),
                                    (
                                        "newString",
                                        s(
                                            "<ScrollView contentContainerStyle={styles.form} keyboardShouldPersistTaps=\"handled\">",
                                        ),
                                    ),
                                ]),
                            ),
                            (
                                "time",
                                obj(vec![("start", n(now - 5000.0)), ("end", n(now - 4700.0))]),
                            ),
                        ]),
                    ),
                ]),
            ]),
        ),
    ]);
    let permission = obj(vec![
        ("id", s("demo-permission-1")),
        ("permission", s("bash")),
        ("patterns", Value::Array(vec![s("npm test -- LoginButton")])),
    ]);
    Ok(obj(vec![
        ("messages", Value::Array(vec![user, assistant])),
        ("parts", parts),
        ("permission", permission),
    ]))
}

/// Port of `buildDemoCompletionMessageValue` (`demo-script.ts`).
pub fn build_demo_completion_message_value(now: f64) -> Result<Value, String> {
    Ok(follow_up(
        now,
        "demo-msg-completion",
        "demo-part-completion",
        "Tests passed — the login button now responds correctly with the keyboard open. Try it yourself with your own server.",
    ))
}

/// Port of `buildDemoDenialMessageValue` (`demo-script.ts`).
pub fn build_demo_denial_message_value(now: f64) -> Result<Value, String> {
    Ok(follow_up(
        now,
        "demo-msg-denial",
        "demo-part-denial",
        "No changes were made — permission was denied. You're always in control on your own server too.",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_script() {
        let out = build_demo_script_value(100000.0).unwrap();
        assert_eq!(out["messages"][0]["time"]["created"], 91000);
        assert_eq!(out["permission"]["id"], "demo-permission-1");
        let done = build_demo_completion_message_value(5.0).unwrap();
        assert_eq!(done["message"]["id"], "demo-msg-completion");
    }
}
