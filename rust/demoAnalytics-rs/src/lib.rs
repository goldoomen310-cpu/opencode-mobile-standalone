//! JS bindings for `demo-analytics.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;

/// `demoStepAdvancedProps`.
fn demo_step_advanced_props_inner(reply: String) -> Result<String, String> {
    let out = port::demo_step_advanced_props(reply)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "demoStepAdvancedProps")]
pub fn demo_step_advanced_props(reply: String) -> Result<String, JsError> {
    demo_step_advanced_props_inner(reply).map_err(|e| JsError::new(&e))
}

/// `demoCompletedOutcome`.
fn demo_completed_outcome_inner(reply: String) -> Result<String, String> {
    let out = port::demo_completed_outcome(reply)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "demoCompletedOutcome")]
pub fn demo_completed_outcome(reply: String) -> Result<String, JsError> {
    demo_completed_outcome_inner(reply).map_err(|e| JsError::new(&e))
}

/// `demoExitedToConnectProps`.
fn demo_exited_to_connect_props_inner(reached_completion: bool) -> Result<String, String> {
    let out = port::demo_exited_to_connect_props(reached_completion)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "demoExitedToConnectProps")]
pub fn demo_exited_to_connect_props(reached_completion: bool) -> Result<String, JsError> {
    demo_exited_to_connect_props_inner(reached_completion).map_err(|e| JsError::new(&e))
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

static S_DEMO_STEP_ADVANCED_PROPS_OUT: wire::Schema = wire::Schema::Map16(&wire::Schema::Dyn);

/// `demoStepAdvancedProps` over the binary wire.
#[wasm_bindgen(js_name = "demoStepAdvancedPropsWire")]
pub fn demo_step_advanced_props_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let reply: String = r.string16()?;
        let out = &port::demo_step_advanced_props(reply)?;
        wire::write_value(w, out, &S_DEMO_STEP_ADVANCED_PROPS_OUT)?;
        Ok(())
    })
}

static S_DEMO_EXITED_TO_CONNECT_PROPS_OUT: wire::Schema = wire::Schema::Map16(&wire::Schema::Dyn);

/// `demoExitedToConnectProps` over the binary wire.
#[wasm_bindgen(js_name = "demoExitedToConnectPropsWire")]
pub fn demo_exited_to_connect_props_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let reached_completion: bool = r.bool()?;
        let out = &port::demo_exited_to_connect_props(reached_completion)?;
        wire::write_value(w, out, &S_DEMO_EXITED_TO_CONNECT_PROPS_OUT)?;
        Ok(())
    })
}
