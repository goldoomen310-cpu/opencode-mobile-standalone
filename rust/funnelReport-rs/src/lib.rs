//! JS bindings for `funnel-report.mjs`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `eventUsers`.
fn event_users_inner(rows: String) -> Result<String, String> {
    let rows = crate::js::from_json(&rows)?;
    let out = port::event_users(rows)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "eventUsers")]
pub fn event_users(rows: String) -> Result<String, JsError> {
    event_users_inner(rows).map_err(|e| JsError::new(&e))
}

/// `pct`.
fn pct_inner(n: String, d: String) -> Result<String, String> {
    let n = crate::js::from_json(&n)?;
    let d = crate::js::from_json(&d)?;
    let out = port::pct(n, d)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "pct")]
pub fn pct(n: String, d: String) -> Result<String, JsError> {
    pct_inner(n, d).map_err(|e| JsError::new(&e))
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

static S_EVENT_USERS_0: wire::Schema = wire::Schema::Dyn;
static S_EVENT_USERS_OUT: wire::Schema = wire::Schema::Dyn;

/// `eventUsers` over the binary wire.
#[wasm_bindgen(js_name = "eventUsersWire")]
pub fn event_users_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let rows: serde_json::Value = wire::read_value(r, &S_EVENT_USERS_0)?;
        let out = &port::event_users(rows)?;
        wire::write_value(w, out, &S_EVENT_USERS_OUT)?;
        Ok(())
    })
}

static S_PCT_0: wire::Schema = wire::Schema::Dyn;
static S_PCT_1: wire::Schema = wire::Schema::Dyn;
static S_PCT_OUT: wire::Schema = wire::Schema::Dyn;

/// `pct` over the binary wire.
#[wasm_bindgen(js_name = "pctWire")]
pub fn pct_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let n: serde_json::Value = wire::read_value(r, &S_PCT_0)?;
        let d: serde_json::Value = wire::read_value(r, &S_PCT_1)?;
        let out = &port::pct(n, d)?;
        wire::write_value(w, out, &S_PCT_OUT)?;
        Ok(())
    })
}
