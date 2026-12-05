//! JS bindings for `scrub.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;

/// `scrubUrl`.
fn scrub_url_inner(url: String) -> Result<String, String> {
    let out = port::scrub_url(url)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "scrubUrl")]
pub fn scrub_url(url: String) -> Result<String, JsError> {
    scrub_url_inner(url).map_err(|e| JsError::new(&e))
}

/// `scrubString`.
fn scrub_string_inner(s: String) -> Result<String, String> {
    let out = port::scrub_string(s)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "scrubString")]
pub fn scrub_string(s: String) -> Result<String, JsError> {
    scrub_string_inner(s).map_err(|e| JsError::new(&e))
}

/// `redactHostAndUrls`.
fn redact_host_and_urls_inner(text: String, hosts: String) -> Result<String, String> {
    let hosts = crate::js::from_json(&hosts)?;
    let out = port::redact_host_and_urls(text, hosts)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "redactHostAndUrls")]
pub fn redact_host_and_urls(text: String, hosts: String) -> Result<String, JsError> {
    redact_host_and_urls_inner(text, hosts).map_err(|e| JsError::new(&e))
}

/// `scrubObject`.
fn scrub_object_inner(obj: String) -> Result<String, String> {
    let obj = crate::js::from_json(&obj)?;
    let out = port::scrub_object(obj)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "scrubObject")]
pub fn scrub_object(obj: String) -> Result<String, JsError> {
    scrub_object_inner(obj).map_err(|e| JsError::new(&e))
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

/// `redactHostAndUrls` over the binary wire.
#[wasm_bindgen(js_name = "redactHostAndUrlsWire")]
pub fn redact_host_and_urls_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let text: String = r.string16()?;
        let hosts: Option<Vec<Option<String>>> =
            r.opt_js(|r| r.list(|r| r.opt_js(|r| r.string16())))?;
        let out = &port::redact_host_and_urls(text, hosts)?;
        w.string16(out);
        Ok(())
    })
}

static S_SCRUB_OBJECT_0: wire::Schema = wire::Schema::Dyn;
static S_SCRUB_OBJECT_OUT: wire::Schema = wire::Schema::Map16(&wire::Schema::Dyn);

/// `scrubObject` over the binary wire.
#[wasm_bindgen(js_name = "scrubObjectWire")]
pub fn scrub_object_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let obj: serde_json::Value = wire::read_value(r, &S_SCRUB_OBJECT_0)?;
        let out = &port::scrub_object(obj)?;
        wire::write_value(w, out, &S_SCRUB_OBJECT_OUT)?;
        Ok(())
    })
}
