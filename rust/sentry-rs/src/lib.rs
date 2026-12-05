//! JS bindings for `sentry.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;

/// `scrubEventValue`.
fn scrub_event_value_inner(event: String) -> Result<String, String> {
    let mut event = crate::js::from_json(&event)?;
    let (ret, error): (serde_json::Value, Option<String>) =
        match port::scrub_event_value(&mut event) {
            Ok(out) => (serde_json::to_value(&out).map_err(|e| e.to_string())?, None),
            Err(e) => (crate::js::undefined(), Some(e)),
        };
    let mut after = serde_json::Map::new();
    after.insert(
        "0".to_string(),
        serde_json::to_value(&event).map_err(|e| e.to_string())?,
    );
    crate::js::to_json(
        &serde_json::json!({ "ret": ret, "after": after, "error": error, "stdout": String::new() }),
    )
}

#[wasm_bindgen(js_name = "scrubEventValue")]
pub fn scrub_event_value(event: String) -> Result<String, JsError> {
    scrub_event_value_inner(event).map_err(|e| JsError::new(&e))
}
