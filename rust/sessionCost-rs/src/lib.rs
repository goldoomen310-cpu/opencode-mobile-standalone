//! JS bindings for `session-cost.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod port;

/// `formatSessionCost`.
fn format_session_cost_inner(cost: f64) -> Result<String, String> {
    let out = port::format_session_cost(cost)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "formatSessionCost")]
pub fn format_session_cost(cost: f64) -> Result<String, JsError> {
    format_session_cost_inner(cost).map_err(|e| JsError::new(&e))
}
