//! The Rust port of `withKeyboardInsets.js`.
//!
//! `addKeyboardInsets` splices the Android IME insets listener into a
//! MainActivity.kt template: idempotent when already present, throws on
//! templates without the expected anchors. JS `String.replace` with a
//! string pattern replaces only the first occurrence; the inserted texts
//! contain no `$` replacement patterns, so literal `replacen` matches.

#![forbid(unsafe_code)]

use serde_json::Value;

const IMPORTS: &str = "import android.view.View\nimport androidx.core.view.ViewCompat\nimport androidx.core.view.WindowInsetsCompat\n";

const LISTENER: &str = "
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.VANILLA_ICE_CREAM) {
      val root = findViewById<View>(android.R.id.content)
      val bottom = root.paddingBottom
      // Android 15+ no longer resizes edge-to-edge windows for the IME.
      ViewCompat.setOnApplyWindowInsetsListener(root) { view, insets ->
        view.setPadding(view.paddingLeft, view.paddingTop, view.paddingRight, bottom + insets.getInsets(WindowInsetsCompat.Type.ime()).bottom)
        insets
      }
      ViewCompat.requestApplyInsets(root)
    }
";

const BUNDLE_IMPORT: &str = "import android.os.Bundle\n";
const ON_CREATE: &str = "    super.onCreate(null)\n";
const ALREADY: &str = "WindowInsetsCompat.Type.ime()";

/// Port of `addKeyboardInsets` (`withKeyboardInsets.js:21`).
pub fn add_keyboard_insets(contents: Value) -> Result<Value, String> {
    let Some(text) = contents.as_str() else {
        return add_keyboard_insets_non_string(&contents);
    };
    if text.contains(ALREADY) {
        return Ok(Value::String(text.to_string()));
    }
    if !text.contains(BUNDLE_IMPORT) || !text.contains(ON_CREATE) {
        return Err("Unsupported MainActivity.kt template".to_string());
    }
    let with_imports = text.replacen(BUNDLE_IMPORT, &format!("{BUNDLE_IMPORT}{IMPORTS}"), 1);
    let with_listener = with_imports.replacen(ON_CREATE, &format!("{ON_CREATE}{LISTENER}"), 1);
    Ok(Value::String(with_listener))
}

fn add_keyboard_insets_non_string(contents: &Value) -> Result<Value, String> {
    match contents {
        Value::Null => {
            Err("TypeError: Cannot read properties of null (reading 'includes')".to_string())
        }
        value if crate::js::is_undefined(value) => {
            Err("TypeError: Cannot read properties of undefined (reading 'includes')".to_string())
        }
        Value::Array(items) => {
            // Arrays have .includes (element equality) but no .replace.
            if items.iter().any(|item| item.as_str() == Some(ALREADY)) {
                return Ok(contents.clone());
            }
            let has = |needle: &str| items.iter().any(|item| item.as_str() == Some(needle));
            if !has(BUNDLE_IMPORT) || !has(ON_CREATE) {
                Err("Unsupported MainActivity.kt template".to_string())
            } else {
                Err("TypeError: contents.replace is not a function".to_string())
            }
        }
        _ => Err("TypeError: contents.includes is not a function".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn adds_listener_once() {
        let source =
            "import android.os.Bundle\nclass MainActivity {\n    super.onCreate(null)\n}\n";
        let result = add_keyboard_insets(json!(source)).unwrap();
        let result = result.as_str().unwrap();
        assert!(result.contains("WindowInsetsCompat.Type.ime()"));
        assert_eq!(add_keyboard_insets(json!(result)).unwrap(), json!(result));
    }

    #[test]
    fn unsupported_template_throws() {
        let err = add_keyboard_insets(json!("class MainActivity {}\n")).unwrap_err();
        assert_eq!(err, "Unsupported MainActivity.kt template");
    }

    #[test]
    fn null_throws_type_error() {
        let err = add_keyboard_insets(Value::Null).unwrap_err();
        assert!(err.starts_with("TypeError:"), "{err}");
    }
}
