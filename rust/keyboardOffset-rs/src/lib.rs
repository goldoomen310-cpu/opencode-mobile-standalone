//! JS bindings for `keyboard-offset.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;

/// `keyboardPadding`.
fn keyboard_padding_inner(platform: String, keyboard_height: f64) -> Result<f64, String> {
    let out = port::keyboard_padding(platform, keyboard_height)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "keyboardPadding")]
pub fn keyboard_padding(platform: String, keyboard_height: f64) -> Result<f64, JsError> {
    keyboard_padding_inner(platform, keyboard_height).map_err(|e| JsError::new(&e))
}

/// `keyboardVerticalOffset`.
fn keyboard_vertical_offset_inner(platform: String, _inset_top: f64) -> Result<f64, String> {
    let out = port::keyboard_vertical_offset(platform, _inset_top)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "keyboardVerticalOffset")]
pub fn keyboard_vertical_offset(platform: String, _inset_top: f64) -> Result<f64, JsError> {
    keyboard_vertical_offset_inner(platform, _inset_top).map_err(|e| JsError::new(&e))
}

/// `jsKeyboardPaddingApplies`.
fn js_keyboard_padding_applies_inner(platform: String, api_level: String) -> Result<bool, String> {
    let api_level = crate::js::from_json(&api_level)?;
    let out = port::js_keyboard_padding_applies(platform, api_level)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "jsKeyboardPaddingApplies")]
pub fn js_keyboard_padding_applies(platform: String, api_level: String) -> Result<bool, JsError> {
    js_keyboard_padding_applies_inner(platform, api_level).map_err(|e| JsError::new(&e))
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

static S_JS_KEYBOARD_PADDING_APPLIES_1: wire::Schema = wire::Schema::Dyn;

/// `jsKeyboardPaddingApplies` over the binary wire.
#[wasm_bindgen(js_name = "jsKeyboardPaddingAppliesWire")]
pub fn js_keyboard_padding_applies_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let platform: String = r.string16()?;
        let api_level: serde_json::Value = wire::read_value(r, &S_JS_KEYBOARD_PADDING_APPLIES_1)?;
        let out = &port::js_keyboard_padding_applies(platform, api_level)?;
        w.bool(*out);
        Ok(())
    })
}
