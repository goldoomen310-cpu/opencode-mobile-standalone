//! JS bindings for `waitlist.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `normalizeWaitlistEmail`.
fn normalize_waitlist_email_inner(raw: String) -> Result<String, String> {
    let out = port::normalize_waitlist_email(raw)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "normalizeWaitlistEmail")]
pub fn normalize_waitlist_email(raw: String) -> Result<String, JsError> {
    normalize_waitlist_email_inner(raw).map_err(|e| JsError::new(&e))
}

/// `buildWaitlistPayload`.
fn build_waitlist_payload_inner(email: String) -> Result<String, String> {
    let out = port::build_waitlist_payload(email)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "buildWaitlistPayload")]
pub fn build_waitlist_payload(email: String) -> Result<String, JsError> {
    build_waitlist_payload_inner(email).map_err(|e| JsError::new(&e))
}

/// `buildWaitlistMailtoUrl`.
fn build_waitlist_mailto_url_inner(
    email: String,
    app_version: Option<String>,
) -> Result<String, String> {
    let out = port::build_waitlist_mailto_url(email, app_version)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "buildWaitlistMailtoUrl")]
pub fn build_waitlist_mailto_url(
    email: String,
    app_version: Option<String>,
) -> Result<String, JsError> {
    build_waitlist_mailto_url_inner(email, app_version).map_err(|e| JsError::new(&e))
}

/// `isRetryableFailure`.
fn is_retryable_failure_inner(outcome: String) -> Result<bool, String> {
    let outcome = crate::js::from_json(&outcome)?;
    let out = port::is_retryable_failure(outcome)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "isRetryableFailure")]
pub fn is_retryable_failure(outcome: String) -> Result<bool, JsError> {
    is_retryable_failure_inner(outcome).map_err(|e| JsError::new(&e))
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

static S_NORMALIZE_WAITLIST_EMAIL_OUT: wire::Schema = wire::Schema::OptJs(&wire::Schema::Str16);

/// `normalizeWaitlistEmail` over the binary wire.
#[wasm_bindgen(js_name = "normalizeWaitlistEmailWire")]
pub fn normalize_waitlist_email_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let raw: String = r.string16()?;
        let out = &port::normalize_waitlist_email(raw)?;
        wire::write_value(w, out, &S_NORMALIZE_WAITLIST_EMAIL_OUT)?;
        Ok(())
    })
}

static S_BUILD_WAITLIST_PAYLOAD_OUT: wire::Schema = wire::Schema::Obj(&[
    ("email", wire::Schema::Str16),
    ("source", wire::Schema::Str16),
]);

/// `buildWaitlistPayload` over the binary wire.
#[wasm_bindgen(js_name = "buildWaitlistPayloadWire")]
pub fn build_waitlist_payload_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let email: String = r.string16()?;
        let out = &port::build_waitlist_payload(email)?;
        wire::write_value(w, out, &S_BUILD_WAITLIST_PAYLOAD_OUT)?;
        Ok(())
    })
}

static S_IS_RETRYABLE_FAILURE_0: wire::Schema = wire::Schema::Dyn;

/// `isRetryableFailure` over the binary wire.
#[wasm_bindgen(js_name = "isRetryableFailureWire")]
pub fn is_retryable_failure_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let outcome: serde_json::Value = wire::read_value(r, &S_IS_RETRYABLE_FAILURE_0)?;
        let out = &port::is_retryable_failure(outcome)?;
        w.bool(*out);
        Ok(())
    })
}
