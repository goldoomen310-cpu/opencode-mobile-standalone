//! JS bindings for `uptake-series.mjs`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `emptyStore`.
fn empty_store_inner() -> Result<String, String> {
    let out = port::empty_store()?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "emptyStore")]
pub fn empty_store() -> Result<String, JsError> {
    empty_store_inner().map_err(|e| JsError::new(&e))
}

/// `mergeDaily`.
fn merge_daily_inner(store: String, report: String, arg2: String) -> Result<String, String> {
    let store = crate::js::from_json(&store)?;
    let report = crate::js::from_json(&report)?;
    let arg2 = crate::js::from_json(&arg2)?;
    let out = port::merge_daily(store, report, arg2)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "mergeDaily")]
pub fn merge_daily(store: String, report: String, arg2: String) -> Result<String, JsError> {
    merge_daily_inner(store, report, arg2).map_err(|e| JsError::new(&e))
}

/// `recordSnapshot`.
fn record_snapshot_inner(store: String, report: String, arg2: String) -> Result<String, String> {
    let store = crate::js::from_json(&store)?;
    let report = crate::js::from_json(&report)?;
    let arg2 = crate::js::from_json(&arg2)?;
    let out = port::record_snapshot(store, report, arg2)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "recordSnapshot")]
pub fn record_snapshot(store: String, report: String, arg2: String) -> Result<String, JsError> {
    record_snapshot_inner(store, report, arg2).map_err(|e| JsError::new(&e))
}

/// `sortedDays`.
fn sorted_days_inner(store: String) -> Result<String, String> {
    let store = crate::js::from_json(&store)?;
    let out = port::sorted_days(store)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "sortedDays")]
pub fn sorted_days(store: String) -> Result<String, JsError> {
    sorted_days_inner(store).map_err(|e| JsError::new(&e))
}

/// `serialize`.
fn serialize_inner(store: String) -> Result<String, String> {
    let store = crate::js::from_json(&store)?;
    let out = port::serialize(store)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "serialize")]
pub fn serialize(store: String) -> Result<String, JsError> {
    serialize_inner(store).map_err(|e| JsError::new(&e))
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

static S_EMPTY_STORE_OUT: wire::Schema = wire::Schema::Dyn;

/// `emptyStore` over the binary wire.
#[wasm_bindgen(js_name = "emptyStoreWire")]
pub fn empty_store_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |_r, w| {
        let out = &port::empty_store()?;
        wire::write_value(w, out, &S_EMPTY_STORE_OUT)?;
        Ok(())
    })
}

static S_MERGE_DAILY_0: wire::Schema = wire::Schema::Dyn;
static S_MERGE_DAILY_1: wire::Schema = wire::Schema::Dyn;
static S_MERGE_DAILY_OUT: wire::Schema = wire::Schema::Dyn;

/// `mergeDaily` over the binary wire.
#[wasm_bindgen(js_name = "mergeDailyWire")]
pub fn merge_daily_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let store: serde_json::Value = wire::read_value(r, &S_MERGE_DAILY_0)?;
        let report: serde_json::Value = wire::read_value(r, &S_MERGE_DAILY_1)?;
        let arg2: Option<serde_json::Value> = wire::read_dyn_opt(r)?;
        let out = &port::merge_daily(store, report, arg2)?;
        wire::write_value(w, out, &S_MERGE_DAILY_OUT)?;
        Ok(())
    })
}

static S_RECORD_SNAPSHOT_0: wire::Schema = wire::Schema::Dyn;
static S_RECORD_SNAPSHOT_1: wire::Schema = wire::Schema::Dyn;
static S_RECORD_SNAPSHOT_OUT: wire::Schema = wire::Schema::Dyn;

/// `recordSnapshot` over the binary wire.
#[wasm_bindgen(js_name = "recordSnapshotWire")]
pub fn record_snapshot_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let store: serde_json::Value = wire::read_value(r, &S_RECORD_SNAPSHOT_0)?;
        let report: serde_json::Value = wire::read_value(r, &S_RECORD_SNAPSHOT_1)?;
        let arg2: Option<serde_json::Value> = wire::read_dyn_opt(r)?;
        let out = &port::record_snapshot(store, report, arg2)?;
        wire::write_value(w, out, &S_RECORD_SNAPSHOT_OUT)?;
        Ok(())
    })
}

static S_SORTED_DAYS_0: wire::Schema = wire::Schema::Dyn;
static S_SORTED_DAYS_OUT: wire::Schema = wire::Schema::Dyn;

/// `sortedDays` over the binary wire.
#[wasm_bindgen(js_name = "sortedDaysWire")]
pub fn sorted_days_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let store: serde_json::Value = wire::read_value(r, &S_SORTED_DAYS_0)?;
        let out = &port::sorted_days(store)?;
        wire::write_value(w, out, &S_SORTED_DAYS_OUT)?;
        Ok(())
    })
}

static S_SERIALIZE_0: wire::Schema = wire::Schema::Dyn;
static S_SERIALIZE_OUT: wire::Schema = wire::Schema::Dyn;

/// `serialize` over the binary wire.
#[wasm_bindgen(js_name = "serializeWire")]
pub fn serialize_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let store: serde_json::Value = wire::read_value(r, &S_SERIALIZE_0)?;
        let out = &port::serialize(store)?;
        wire::write_value(w, out, &S_SERIALIZE_OUT)?;
        Ok(())
    })
}
