//! JS bindings for `session-children.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;

/// `selectChildrenValue`.
fn select_children_value_inner(all: String, parent_id: String) -> Result<String, String> {
    let all = crate::js::from_json(&all)?;
    let parent_id = crate::js::from_json(&parent_id)?;
    let out = port::select_children_value(all, parent_id)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "selectChildrenValue")]
pub fn select_children_value(all: String, parent_id: String) -> Result<String, JsError> {
    select_children_value_inner(all, parent_id).map_err(|e| JsError::new(&e))
}

/// `deriveChildStatusValue`.
fn derive_child_status_value_inner(
    child: String,
    session_status: String,
    session_errors: String,
) -> Result<String, String> {
    let child = crate::js::from_json(&child)?;
    let session_status = crate::js::from_json(&session_status)?;
    let session_errors = crate::js::from_json(&session_errors)?;
    let out = port::derive_child_status_value(child, session_status, session_errors)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "deriveChildStatusValue")]
pub fn derive_child_status_value(
    child: String,
    session_status: String,
    session_errors: String,
) -> Result<String, JsError> {
    derive_child_status_value_inner(child, session_status, session_errors)
        .map_err(|e| JsError::new(&e))
}

/// `summarizeChildrenValue`.
fn summarize_children_value_inner(
    children: String,
    session_status: String,
    session_errors: String,
) -> Result<String, String> {
    let children = crate::js::from_json(&children)?;
    let session_status = crate::js::from_json(&session_status)?;
    let session_errors = crate::js::from_json(&session_errors)?;
    let out = port::summarize_children_value(children, session_status, session_errors)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "summarizeChildrenValue")]
pub fn summarize_children_value(
    children: String,
    session_status: String,
    session_errors: String,
) -> Result<String, JsError> {
    summarize_children_value_inner(children, session_status, session_errors)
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

static S_SELECT_CHILDREN_VALUE_0: wire::Schema = wire::Schema::Dyn;
static S_SELECT_CHILDREN_VALUE_1: wire::Schema = wire::Schema::Dyn;
static S_SELECT_CHILDREN_VALUE_OUT: wire::Schema = wire::Schema::List(&wire::Schema::Dyn);

/// `selectChildrenValue` over the binary wire.
#[wasm_bindgen(js_name = "selectChildrenValueWire")]
pub fn select_children_value_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let all: serde_json::Value = wire::read_value(r, &S_SELECT_CHILDREN_VALUE_0)?;
        let parent_id: serde_json::Value = wire::read_value(r, &S_SELECT_CHILDREN_VALUE_1)?;
        let out = &port::select_children_value(all, parent_id)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_SELECT_CHILDREN_VALUE_OUT.inner())?;
        }
        Ok(())
    })
}

static S_DERIVE_CHILD_STATUS_VALUE_0: wire::Schema = wire::Schema::Dyn;
static S_DERIVE_CHILD_STATUS_VALUE_1: wire::Schema = wire::Schema::Dyn;
static S_DERIVE_CHILD_STATUS_VALUE_2: wire::Schema = wire::Schema::Dyn;

/// `deriveChildStatusValue` over the binary wire.
#[wasm_bindgen(js_name = "deriveChildStatusValueWire")]
pub fn derive_child_status_value_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let child: serde_json::Value = wire::read_value(r, &S_DERIVE_CHILD_STATUS_VALUE_0)?;
        let session_status: serde_json::Value =
            wire::read_value(r, &S_DERIVE_CHILD_STATUS_VALUE_1)?;
        let session_errors: serde_json::Value =
            wire::read_value(r, &S_DERIVE_CHILD_STATUS_VALUE_2)?;
        let out = &port::derive_child_status_value(child, session_status, session_errors)?;
        w.string16(out);
        Ok(())
    })
}

static S_SUMMARIZE_CHILDREN_VALUE_0: wire::Schema = wire::Schema::Dyn;
static S_SUMMARIZE_CHILDREN_VALUE_1: wire::Schema = wire::Schema::Dyn;
static S_SUMMARIZE_CHILDREN_VALUE_2: wire::Schema = wire::Schema::Dyn;
static S_SUMMARIZE_CHILDREN_VALUE_OUT: wire::Schema = wire::Schema::Obj(&[
    ("total", wire::Schema::Num),
    ("running", wire::Schema::Num),
    ("done", wire::Schema::Num),
    ("failed", wire::Schema::Num),
    ("idle", wire::Schema::Num),
    ("worst", wire::Schema::Str16),
]);

/// `summarizeChildrenValue` over the binary wire.
#[wasm_bindgen(js_name = "summarizeChildrenValueWire")]
pub fn summarize_children_value_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let children: serde_json::Value = wire::read_value(r, &S_SUMMARIZE_CHILDREN_VALUE_0)?;
        let session_status: serde_json::Value = wire::read_value(r, &S_SUMMARIZE_CHILDREN_VALUE_1)?;
        let session_errors: serde_json::Value = wire::read_value(r, &S_SUMMARIZE_CHILDREN_VALUE_2)?;
        let out = &port::summarize_children_value(children, session_status, session_errors)?;
        wire::write_value(w, out, &S_SUMMARIZE_CHILDREN_VALUE_OUT)?;
        Ok(())
    })
}
