//! JS bindings for `locale-resolve.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;

/// `matchSupportedLocale`.
fn match_supported_locale_inner(tag: String) -> Result<String, String> {
    let tag = crate::js::from_json(&tag)?;
    let out = port::match_supported_locale(tag)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "matchSupportedLocale")]
pub fn match_supported_locale(tag: String) -> Result<String, JsError> {
    match_supported_locale_inner(tag).map_err(|e| JsError::new(&e))
}

/// `resolveLocale`.
fn resolve_locale_inner(preference: String, device_tags: String) -> Result<String, String> {
    let preference = crate::js::from_json(&preference)?;
    let device_tags = crate::js::from_json(&device_tags)?;
    let out = port::resolve_locale(preference, device_tags)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "resolveLocale")]
pub fn resolve_locale(preference: String, device_tags: String) -> Result<String, JsError> {
    resolve_locale_inner(preference, device_tags).map_err(|e| JsError::new(&e))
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

static S_MATCH_SUPPORTED_LOCALE_0: wire::Schema = wire::Schema::Dyn;
static S_MATCH_SUPPORTED_LOCALE_OUT: wire::Schema = wire::Schema::OptJs(&wire::Schema::Str16);

/// `matchSupportedLocale` over the binary wire.
#[wasm_bindgen(js_name = "matchSupportedLocaleWire")]
pub fn match_supported_locale_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let tag: serde_json::Value = wire::read_value(r, &S_MATCH_SUPPORTED_LOCALE_0)?;
        let out = &port::match_supported_locale(tag)?;
        wire::write_value(w, out, &S_MATCH_SUPPORTED_LOCALE_OUT)?;
        Ok(())
    })
}

static S_RESOLVE_LOCALE_0: wire::Schema = wire::Schema::Dyn;
static S_RESOLVE_LOCALE_1: wire::Schema = wire::Schema::Dyn;
static S_RESOLVE_LOCALE_OUT: wire::Schema = wire::Schema::Str16;

/// `resolveLocale` over the binary wire.
#[wasm_bindgen(js_name = "resolveLocaleWire")]
pub fn resolve_locale_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let preference: serde_json::Value = wire::read_value(r, &S_RESOLVE_LOCALE_0)?;
        let device_tags: serde_json::Value = wire::read_value(r, &S_RESOLVE_LOCALE_1)?;
        let out = &port::resolve_locale(preference, device_tags)?;
        wire::write_value(w, out, &S_RESOLVE_LOCALE_OUT)?;
        Ok(())
    })
}
