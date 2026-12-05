//! JS bindings for `api-detect.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod port;

/// `isLegacyApi`.
fn is_legacy_api_inner(api: Option<String>) -> Result<bool, String> {
    let out = port::is_legacy_api(api)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "isLegacyApi")]
pub fn is_legacy_api(api: Option<String>) -> Result<bool, JsError> {
    is_legacy_api_inner(api).map_err(|e| JsError::new(&e))
}
