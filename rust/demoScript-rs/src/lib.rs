//! JS bindings for `demo-script.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;

/// `buildDemoScriptValue`.
fn build_demo_script_value_inner(now: f64) -> Result<String, String> {
    let out = port::build_demo_script_value(now)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "buildDemoScriptValue")]
pub fn build_demo_script_value(now: f64) -> Result<String, JsError> {
    build_demo_script_value_inner(now).map_err(|e| JsError::new(&e))
}

/// `buildDemoCompletionMessageValue`.
fn build_demo_completion_message_value_inner(now: f64) -> Result<String, String> {
    let out = port::build_demo_completion_message_value(now)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "buildDemoCompletionMessageValue")]
pub fn build_demo_completion_message_value(now: f64) -> Result<String, JsError> {
    build_demo_completion_message_value_inner(now).map_err(|e| JsError::new(&e))
}

/// `buildDemoDenialMessageValue`.
fn build_demo_denial_message_value_inner(now: f64) -> Result<String, String> {
    let out = port::build_demo_denial_message_value(now)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "buildDemoDenialMessageValue")]
pub fn build_demo_denial_message_value(now: f64) -> Result<String, JsError> {
    build_demo_denial_message_value_inner(now).map_err(|e| JsError::new(&e))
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

static S_BUILD_DEMO_SCRIPT_VALUE_OUT: wire::Schema = wire::Schema::Dyn;

/// `buildDemoScriptValue` over the binary wire.
#[wasm_bindgen(js_name = "buildDemoScriptValueWire")]
pub fn build_demo_script_value_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let now: f64 = r.f64()?;
        let out = &port::build_demo_script_value(now)?;
        wire::write_value(w, out, &S_BUILD_DEMO_SCRIPT_VALUE_OUT)?;
        Ok(())
    })
}

static S_BUILD_DEMO_COMPLETION_MESSAGE_VALUE_OUT: wire::Schema = wire::Schema::Dyn;

/// `buildDemoCompletionMessageValue` over the binary wire.
#[wasm_bindgen(js_name = "buildDemoCompletionMessageValueWire")]
pub fn build_demo_completion_message_value_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let now: f64 = r.f64()?;
        let out = &port::build_demo_completion_message_value(now)?;
        wire::write_value(w, out, &S_BUILD_DEMO_COMPLETION_MESSAGE_VALUE_OUT)?;
        Ok(())
    })
}

static S_BUILD_DEMO_DENIAL_MESSAGE_VALUE_OUT: wire::Schema = wire::Schema::Dyn;

/// `buildDemoDenialMessageValue` over the binary wire.
#[wasm_bindgen(js_name = "buildDemoDenialMessageValueWire")]
pub fn build_demo_denial_message_value_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let now: f64 = r.f64()?;
        let out = &port::build_demo_denial_message_value(now)?;
        wire::write_value(w, out, &S_BUILD_DEMO_DENIAL_MESSAGE_VALUE_OUT)?;
        Ok(())
    })
}
