//! JS bindings for `list-layout.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `recordMeasuredHeight`.
fn record_measured_height_inner(
    cache: String,
    id: String,
    height: f64,
    epsilon: Option<f64>,
) -> Result<String, String> {
    let mut cache = crate::js::from_json(&cache)?;
    let (ret, error): (serde_json::Value, Option<String>) =
        match port::record_measured_height(&mut cache, id, height, epsilon) {
            // Local patch (not generated): clippy needless-borrow on &bool; lost on refresh.
            Ok(out) => (serde_json::to_value(out).map_err(|e| e.to_string())?, None),
            Err(e) => (crate::js::undefined(), Some(e)),
        };
    let mut after = serde_json::Map::new();
    after.insert(
        "0".to_string(),
        serde_json::to_value(&cache).map_err(|e| e.to_string())?,
    );
    crate::js::to_json(
        &serde_json::json!({ "ret": ret, "after": after, "error": error, "stdout": String::new() }),
    )
}

#[wasm_bindgen(js_name = "recordMeasuredHeight")]
pub fn record_measured_height(
    cache: String,
    id: String,
    height: f64,
    epsilon: Option<f64>,
) -> Result<String, JsError> {
    record_measured_height_inner(cache, id, height, epsilon).map_err(|e| JsError::new(&e))
}

/// `buildLayoutTable`.
fn build_layout_table_inner(
    ids: Vec<String>,
    heights: String,
    leading_offset: f64,
    fallback_estimate: Option<f64>,
) -> Result<String, String> {
    let heights = crate::js::from_json(&heights)?;
    let out = port::build_layout_table(ids, heights, leading_offset, fallback_estimate)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "buildLayoutTable")]
pub fn build_layout_table(
    ids: Vec<String>,
    heights: String,
    leading_offset: f64,
    fallback_estimate: Option<f64>,
) -> Result<String, JsError> {
    build_layout_table_inner(ids, heights, leading_offset, fallback_estimate)
        .map_err(|e| JsError::new(&e))
}

/// `layoutForIndex`.
fn layout_for_index_inner(table: String, index: f64) -> Result<String, String> {
    let table = crate::js::from_json(&table)?;
    let out = port::layout_for_index(table, index)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "layoutForIndex")]
pub fn layout_for_index(table: String, index: f64) -> Result<String, JsError> {
    layout_for_index_inner(table, index).map_err(|e| JsError::new(&e))
}

/// `indexAtOffset`.
fn index_at_offset_inner(table: String, offset: f64) -> Result<f64, String> {
    let table = crate::js::from_json(&table)?;
    let out = port::index_at_offset(table, offset)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "indexAtOffset")]
pub fn index_at_offset(table: String, offset: f64) -> Result<f64, JsError> {
    index_at_offset_inner(table, offset).map_err(|e| JsError::new(&e))
}

/// `anchorOffsetDelta`.
fn anchor_offset_delta_inner(
    prev_ids: Vec<String>,
    prev_table: String,
    next_ids: Vec<String>,
    next_table: String,
    anchor_id: String,
) -> Result<String, String> {
    let prev_table = crate::js::from_json(&prev_table)?;
    let next_table = crate::js::from_json(&next_table)?;
    let out = port::anchor_offset_delta(prev_ids, prev_table, next_ids, next_table, anchor_id)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "anchorOffsetDelta")]
pub fn anchor_offset_delta(
    prev_ids: Vec<String>,
    prev_table: String,
    next_ids: Vec<String>,
    next_table: String,
    anchor_id: String,
) -> Result<String, JsError> {
    anchor_offset_delta_inner(prev_ids, prev_table, next_ids, next_table, anchor_id)
        .map_err(|e| JsError::new(&e))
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

static S_BUILD_LAYOUT_TABLE_1: wire::Schema = wire::Schema::Dyn;
static S_BUILD_LAYOUT_TABLE_OUT: wire::Schema = wire::Schema::Obj(&[
    ("lengths", wire::Schema::List(&wire::Schema::Num)),
    ("offsets", wire::Schema::List(&wire::Schema::Num)),
    ("estimate", wire::Schema::Num),
    ("totalLength", wire::Schema::Num),
]);

/// `buildLayoutTable` over the binary wire.
#[wasm_bindgen(js_name = "buildLayoutTableWire")]
pub fn build_layout_table_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let ids: Vec<String> = r.list(|r| r.string16())?;
        let heights: serde_json::Value = wire::read_value(r, &S_BUILD_LAYOUT_TABLE_1)?;
        let leading_offset: f64 = r.f64()?;
        let fallback_estimate: Option<f64> = r.opt_js(|r| r.f64())?;
        let out = &port::build_layout_table(ids, heights, leading_offset, fallback_estimate)?;
        wire::write_value(w, out, &S_BUILD_LAYOUT_TABLE_OUT)?;
        Ok(())
    })
}

static S_LAYOUT_FOR_INDEX_0: wire::Schema = wire::Schema::Dyn;
static S_LAYOUT_FOR_INDEX_OUT: wire::Schema = wire::Schema::Obj(&[
    ("length", wire::Schema::Num),
    ("offset", wire::Schema::Num),
    ("index", wire::Schema::Num),
]);

/// `layoutForIndex` over the binary wire.
#[wasm_bindgen(js_name = "layoutForIndexWire")]
pub fn layout_for_index_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let table: serde_json::Value = wire::read_value(r, &S_LAYOUT_FOR_INDEX_0)?;
        let index: f64 = r.f64()?;
        let out = &port::layout_for_index(table, index)?;
        wire::write_value(w, out, &S_LAYOUT_FOR_INDEX_OUT)?;
        Ok(())
    })
}

static S_INDEX_AT_OFFSET_0: wire::Schema = wire::Schema::Dyn;

/// `indexAtOffset` over the binary wire.
#[wasm_bindgen(js_name = "indexAtOffsetWire")]
pub fn index_at_offset_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let table: serde_json::Value = wire::read_value(r, &S_INDEX_AT_OFFSET_0)?;
        let offset: f64 = r.f64()?;
        let out = &port::index_at_offset(table, offset)?;
        w.f64(*out);
        Ok(())
    })
}

static S_ANCHOR_OFFSET_DELTA_1: wire::Schema = wire::Schema::Dyn;
static S_ANCHOR_OFFSET_DELTA_3: wire::Schema = wire::Schema::Dyn;
static S_ANCHOR_OFFSET_DELTA_OUT: wire::Schema = wire::Schema::OptJs(&wire::Schema::Num);

/// `anchorOffsetDelta` over the binary wire.
#[wasm_bindgen(js_name = "anchorOffsetDeltaWire")]
pub fn anchor_offset_delta_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let prev_ids: Vec<String> = r.list(|r| r.string16())?;
        let prev_table: serde_json::Value = wire::read_value(r, &S_ANCHOR_OFFSET_DELTA_1)?;
        let next_ids: Vec<String> = r.list(|r| r.string16())?;
        let next_table: serde_json::Value = wire::read_value(r, &S_ANCHOR_OFFSET_DELTA_3)?;
        let anchor_id: String = r.string16()?;
        let out =
            &port::anchor_offset_delta(prev_ids, prev_table, next_ids, next_table, anchor_id)?;
        wire::write_value(w, out, &S_ANCHOR_OFFSET_DELTA_OUT)?;
        Ok(())
    })
}
