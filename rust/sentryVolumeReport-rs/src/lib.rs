//! JS bindings for `sentry-volume-report.mjs`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `parseRolloutHistory`.
fn parse_rollout_history_inner(markdown: String) -> Result<String, String> {
    let markdown = crate::js::from_json(&markdown)?;
    let out = port::parse_rollout_history(markdown)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "parseRolloutHistory")]
pub fn parse_rollout_history(markdown: String) -> Result<String, JsError> {
    parse_rollout_history_inner(markdown).map_err(|e| JsError::new(&e))
}

/// `gateRollout`.
fn gate_rollout_inner(rows: String, first_gated_version_code: String) -> Result<String, String> {
    let rows = crate::js::from_json(&rows)?;
    let first_gated_version_code = crate::js::from_json(&first_gated_version_code)?;
    let out = port::gate_rollout(rows, first_gated_version_code)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "gateRollout")]
pub fn gate_rollout(rows: String, first_gated_version_code: String) -> Result<String, JsError> {
    gate_rollout_inner(rows, first_gated_version_code).map_err(|e| JsError::new(&e))
}

/// `classifyWindow`.
fn classify_window_inner(win: String, rollout_at: String) -> Result<String, String> {
    let win = crate::js::from_json(&win)?;
    let rollout_at = crate::js::from_json(&rollout_at)?;
    let out = port::classify_window(win, rollout_at)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "classifyWindow")]
pub fn classify_window(win: String, rollout_at: String) -> Result<String, JsError> {
    classify_window_inner(win, rollout_at).map_err(|e| JsError::new(&e))
}

// ---- the binary wire ------------------------------------------------------------------------

thread_local! {
    static WIRE_IN: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
    static WIRE_OUT: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// This module's memory, where `index.cjs` reads and writes the wire buffers.
#[wasm_bindgen(js_name = "rustAnythingWireMemory")]
pub fn rust_anything_wire_memory() -> JsValue {
    wasm_bindgen::memory()
}

/// The address of an argument buffer of `len` bytes.
#[wasm_bindgen(js_name = "rustAnythingWireIn")]
pub fn rust_anything_wire_in(len: u32) -> u32 {
    WIRE_IN.with(|b| {
        let mut b = b.borrow_mut();
        b.resize(len as usize, 0);
        b.as_mut_ptr() as usize as u32
    })
}

/// The address of the last result.
#[wasm_bindgen(js_name = "rustAnythingWireOut")]
pub fn rust_anything_wire_out() -> u32 {
    WIRE_OUT.with(|b| b.borrow().as_ptr() as usize as u32)
}

/// Reads `len` argument bytes, runs `f`, and keeps its result for `rustAnythingWireOut`.
fn wire_io(
    len: u32,
    f: impl FnOnce(&mut wire::Reader, &mut wire::Writer) -> Result<(), String>,
) -> Result<u32, JsError> {
    let input = WIRE_IN.with(|b| std::mem::take(&mut *b.borrow_mut()));
    let mut w = wire::Writer::default();
    let result = f(
        &mut wire::Reader::new(&input[..(len as usize).min(input.len())]),
        &mut w,
    );
    WIRE_IN.with(|b| *b.borrow_mut() = input);
    match result {
        // A result of another shape than the TS type: JS runs the call through JSON.
        Err(e) if e.starts_with(wire::MISMATCH) => return Ok(u32::MAX),
        other => other.map_err(|e| JsError::new(&e))?,
    }
    let n = w.0.len();
    WIRE_OUT.with(|b| *b.borrow_mut() = w.0);
    Ok(u32::try_from(n).unwrap_or(u32::MAX))
}

static S_PARSE_ROLLOUT_HISTORY_0: wire::Schema = wire::Schema::Dyn;
static S_PARSE_ROLLOUT_HISTORY_OUT: wire::Schema = wire::Schema::Dyn;

/// `parseRolloutHistory` over the binary wire.
#[wasm_bindgen(js_name = "parseRolloutHistoryWire")]
pub fn parse_rollout_history_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let markdown: serde_json::Value = wire::read_value(r, &S_PARSE_ROLLOUT_HISTORY_0)?;
        let out = &port::parse_rollout_history(markdown)?;
        wire::write_value(w, out, &S_PARSE_ROLLOUT_HISTORY_OUT)?;
        Ok(())
    })
}

static S_GATE_ROLLOUT_0: wire::Schema = wire::Schema::Dyn;
static S_GATE_ROLLOUT_OUT: wire::Schema = wire::Schema::Dyn;

/// `gateRollout` over the binary wire.
#[wasm_bindgen(js_name = "gateRolloutWire")]
pub fn gate_rollout_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let rows: serde_json::Value = wire::read_value(r, &S_GATE_ROLLOUT_0)?;
        let first_gated_version_code: Option<serde_json::Value> = wire::read_dyn_opt(r)?;
        let out = &port::gate_rollout(rows, first_gated_version_code)?;
        wire::write_value(w, out, &S_GATE_ROLLOUT_OUT)?;
        Ok(())
    })
}

static S_CLASSIFY_WINDOW_0: wire::Schema = wire::Schema::Dyn;
static S_CLASSIFY_WINDOW_1: wire::Schema = wire::Schema::Dyn;
static S_CLASSIFY_WINDOW_OUT: wire::Schema = wire::Schema::Dyn;

/// `classifyWindow` over the binary wire.
#[wasm_bindgen(js_name = "classifyWindowWire")]
pub fn classify_window_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let win: serde_json::Value = wire::read_value(r, &S_CLASSIFY_WINDOW_0)?;
        let rollout_at: serde_json::Value = wire::read_value(r, &S_CLASSIFY_WINDOW_1)?;
        let out = &port::classify_window(win, rollout_at)?;
        wire::write_value(w, out, &S_CLASSIFY_WINDOW_OUT)?;
        Ok(())
    })
}
