//! JS bindings for `model-selection.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;

/// `isModelAvailable`.
fn is_model_available_inner(providers: String, selection: String) -> Result<bool, String> {
    let providers = crate::js::from_json(&providers)?;
    let selection = crate::js::from_json(&selection)?;
    let out = port::is_model_available(providers, selection)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "isModelAvailable")]
pub fn is_model_available(providers: String, selection: String) -> Result<bool, JsError> {
    is_model_available_inner(providers, selection).map_err(|e| JsError::new(&e))
}

/// `chooseModelSelection`.
fn choose_model_selection_inner(params: String) -> Result<String, String> {
    let params = crate::js::from_json(&params)?;
    let out = port::choose_model_selection(params)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "chooseModelSelection")]
pub fn choose_model_selection(params: String) -> Result<String, JsError> {
    choose_model_selection_inner(params).map_err(|e| JsError::new(&e))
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

static S_IS_MODEL_AVAILABLE_0: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    (
        "models",
        wire::Schema::List(&wire::Schema::Obj(&[("id", wire::Schema::Str16)])),
    ),
]));

/// `isModelAvailable` over the binary wire.
#[wasm_bindgen(js_name = "isModelAvailableWire")]
pub fn is_model_available_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let providers: Vec<serde_json::Value> =
            r.list(|r| wire::read_value(r, S_IS_MODEL_AVAILABLE_0.inner()))?;
        let selection: Option<serde_json::Value> = wire::read_dyn_opt(r)?;
        let out = &port::is_model_available(providers, selection)?;
        wire::write_dyn(w, &serde_json::to_value(out).map_err(|e| e.to_string())?);
        Ok(())
    })
}

static S_CHOOSE_MODEL_SELECTION_0: wire::Schema = wire::Schema::Dyn;
static S_CHOOSE_MODEL_SELECTION_OUT: wire::Schema = wire::Schema::OptJs(&wire::Schema::Obj(&[
    ("providerID", wire::Schema::Str16),
    ("modelID", wire::Schema::Str16),
]));

/// `chooseModelSelection` over the binary wire.
#[wasm_bindgen(js_name = "chooseModelSelectionWire")]
pub fn choose_model_selection_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let params: serde_json::Value = wire::read_value(r, &S_CHOOSE_MODEL_SELECTION_0)?;
        let out = &port::choose_model_selection(params)?;
        match out {
            Some(x0) => {
                w.tag(1);
                wire::write_value(w, x0, S_CHOOSE_MODEL_SELECTION_OUT.inner())?;
            }
            None => w.tag(2),
        }
        Ok(())
    })
}
