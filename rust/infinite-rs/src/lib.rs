//! JS bindings for `infinite.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod port;
pub mod utf16;

/// `classifyOpenCodeError`.
fn classify_open_code_error_inner(message: String) -> Result<String, String> {
    let out = port::classify_open_code_error(message)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "classifyOpenCodeError")]
pub fn classify_open_code_error(message: String) -> Result<String, JsError> {
    classify_open_code_error_inner(message).map_err(|e| JsError::new(&e))
}

/// `parseProxyList`.
fn parse_proxy_list_inner(raw: String) -> Result<Vec<String>, String> {
    let out = port::parse_proxy_list(raw)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "parseProxyList")]
pub fn parse_proxy_list(raw: String) -> Result<Vec<String>, JsError> {
    parse_proxy_list_inner(raw).map_err(|e| JsError::new(&e))
}
