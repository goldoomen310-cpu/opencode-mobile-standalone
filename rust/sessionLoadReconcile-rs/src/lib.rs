//! JS bindings for `session-load-reconcile.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod port;

/// `isColdSessionLoad`.
fn is_cold_session_load_inner(
    current_session_id: Option<String>,
    target_session_id: String,
) -> Result<bool, String> {
    let out = port::is_cold_session_load(current_session_id, target_session_id)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "isColdSessionLoad")]
pub fn is_cold_session_load(
    current_session_id: Option<String>,
    target_session_id: String,
) -> Result<bool, JsError> {
    is_cold_session_load_inner(current_session_id, target_session_id).map_err(|e| JsError::new(&e))
}

/// `isLiveEventForSession`.
fn is_live_event_for_session_inner(
    event_session_id: Option<String>,
    active_session_id: Option<String>,
) -> Result<bool, String> {
    let out = port::is_live_event_for_session(event_session_id, active_session_id)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "isLiveEventForSession")]
pub fn is_live_event_for_session(
    event_session_id: Option<String>,
    active_session_id: Option<String>,
) -> Result<bool, JsError> {
    is_live_event_for_session_inner(event_session_id, active_session_id)
        .map_err(|e| JsError::new(&e))
}
