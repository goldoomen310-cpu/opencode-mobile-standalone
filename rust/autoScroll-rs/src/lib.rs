//! JS bindings for `auto-scroll.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod port;

/// `isAtBottom`.
fn is_at_bottom_inner(offset_y: f64, threshold: Option<f64>) -> Result<bool, String> {
    let out = port::is_at_bottom(offset_y, threshold)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "isAtBottom")]
pub fn is_at_bottom(offset_y: f64, threshold: Option<f64>) -> Result<bool, JsError> {
    is_at_bottom_inner(offset_y, threshold).map_err(|e| JsError::new(&e))
}

/// `shouldShowScrollButton`.
fn should_show_scroll_button_inner(offset_y: f64, threshold: Option<f64>) -> Result<bool, String> {
    let out = port::should_show_scroll_button(offset_y, threshold)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "shouldShowScrollButton")]
pub fn should_show_scroll_button(offset_y: f64, threshold: Option<f64>) -> Result<bool, JsError> {
    should_show_scroll_button_inner(offset_y, threshold).map_err(|e| JsError::new(&e))
}

/// `transcriptSignature`.
fn transcript_signature_inner(
    message_count: f64,
    newest_message_length: f64,
) -> Result<String, String> {
    let out = port::transcript_signature(message_count, newest_message_length)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "transcriptSignature")]
pub fn transcript_signature(
    message_count: f64,
    newest_message_length: f64,
) -> Result<String, JsError> {
    transcript_signature_inner(message_count, newest_message_length).map_err(|e| JsError::new(&e))
}
