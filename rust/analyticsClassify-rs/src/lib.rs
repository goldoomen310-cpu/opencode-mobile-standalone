//! JS bindings for `analytics-classify.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod port;

/// `classifyConnectionError`.
fn classify_connection_error_inner(message: Option<String>) -> Result<String, String> {
    let out = port::classify_connection_error(message)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "classifyConnectionError")]
pub fn classify_connection_error(message: Option<String>) -> Result<String, JsError> {
    classify_connection_error_inner(message).map_err(|e| JsError::new(&e))
}
