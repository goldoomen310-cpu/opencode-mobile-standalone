//! JS bindings for `speech-errors.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod port;

/// `isBenignSpeechError`.
fn is_benign_speech_error_inner(code: Option<String>) -> Result<bool, String> {
    let out = port::is_benign_speech_error(code)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "isBenignSpeechError")]
pub fn is_benign_speech_error(code: Option<String>) -> Result<bool, JsError> {
    is_benign_speech_error_inner(code).map_err(|e| JsError::new(&e))
}
