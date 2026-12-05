//! JS bindings for `sentry-noise.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `eventText`.
fn event_text_inner(event: String) -> Result<String, String> {
    let event = crate::js::from_json(&event)?;
    let out = port::event_text(event)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "eventText")]
pub fn event_text(event: String) -> Result<String, JsError> {
    event_text_inner(event).map_err(|e| JsError::new(&e))
}

/// `isFatalEvent`.
fn is_fatal_event_inner(event: String) -> Result<bool, String> {
    let event = crate::js::from_json(&event)?;
    let out = port::is_fatal_event(event)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "isFatalEvent")]
pub fn is_fatal_event(event: String) -> Result<bool, JsError> {
    is_fatal_event_inner(event).map_err(|e| JsError::new(&e))
}

/// `isTransportNoise`.
fn is_transport_noise_inner(text: String) -> Result<bool, String> {
    let out = port::is_transport_noise(text)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "isTransportNoise")]
pub fn is_transport_noise(text: String) -> Result<bool, JsError> {
    is_transport_noise_inner(text).map_err(|e| JsError::new(&e))
}

/// `isAlwaysSend`.
fn is_always_send_inner(text: String) -> Result<bool, String> {
    let out = port::is_always_send(text)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "isAlwaysSend")]
pub fn is_always_send(text: String) -> Result<bool, JsError> {
    is_always_send_inner(text).map_err(|e| JsError::new(&e))
}

/// `fingerprint`.
fn fingerprint_inner(text: String) -> Result<String, String> {
    let out = port::fingerprint(text)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "fingerprint")]
pub fn fingerprint(text: String) -> Result<String, JsError> {
    fingerprint_inner(text).map_err(|e| JsError::new(&e))
}

/// `normalizeDsn`.
fn normalize_dsn_inner(dsn: String) -> Result<String, String> {
    let dsn = crate::js::from_json(&dsn)?;
    let out = port::normalize_dsn(dsn)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "normalizeDsn")]
pub fn normalize_dsn(dsn: String) -> Result<String, JsError> {
    normalize_dsn_inner(dsn).map_err(|e| JsError::new(&e))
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

static S_EVENT_TEXT_0: wire::Schema = wire::Schema::Dyn;

/// `eventText` over the binary wire.
#[wasm_bindgen(js_name = "eventTextWire")]
pub fn event_text_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let event: serde_json::Value = wire::read_value(r, &S_EVENT_TEXT_0)?;
        let out = &port::event_text(event)?;
        w.string16(out);
        Ok(())
    })
}

static S_IS_FATAL_EVENT_0: wire::Schema = wire::Schema::Dyn;

/// `isFatalEvent` over the binary wire.
#[wasm_bindgen(js_name = "isFatalEventWire")]
pub fn is_fatal_event_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let event: serde_json::Value = wire::read_value(r, &S_IS_FATAL_EVENT_0)?;
        let out = &port::is_fatal_event(event)?;
        w.bool(*out);
        Ok(())
    })
}

static S_FINGERPRINT_OUT: wire::Schema = wire::Schema::Str16;

/// `fingerprint` over the binary wire.
#[wasm_bindgen(js_name = "fingerprintWire")]
pub fn fingerprint_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let text: String = r.string16()?;
        let out = &port::fingerprint(text)?;
        wire::write_value(w, out, &S_FINGERPRINT_OUT)?;
        Ok(())
    })
}

static S_NORMALIZE_DSN_0: wire::Schema = wire::Schema::Dyn;
static S_NORMALIZE_DSN_OUT: wire::Schema = wire::Schema::OptJs(&wire::Schema::Str16);

/// `normalizeDsn` over the binary wire.
#[wasm_bindgen(js_name = "normalizeDsnWire")]
pub fn normalize_dsn_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let dsn: serde_json::Value = wire::read_value(r, &S_NORMALIZE_DSN_0)?;
        let out = &port::normalize_dsn(dsn)?;
        wire::write_value(w, out, &S_NORMALIZE_DSN_OUT)?;
        Ok(())
    })
}
