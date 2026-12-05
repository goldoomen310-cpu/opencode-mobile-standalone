//! JS bindings for `session-layout.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod port;

/// `composerMaxHeight`.
fn composer_max_height_inner(
    platform: String,
    window_height: f64,
    keyboard_y: Option<f64>,
    inset_top: f64,
    font_scale: Option<f64>,
) -> Result<f64, String> {
    let out =
        port::composer_max_height(platform, window_height, keyboard_y, inset_top, font_scale)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "composerMaxHeight")]
pub fn composer_max_height(
    platform: String,
    window_height: f64,
    keyboard_y: Option<f64>,
    inset_top: f64,
    font_scale: Option<f64>,
) -> Result<f64, JsError> {
    composer_max_height_inner(platform, window_height, keyboard_y, inset_top, font_scale)
        .map_err(|e| JsError::new(&e))
}
