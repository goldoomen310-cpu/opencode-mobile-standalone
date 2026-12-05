//! JS bindings for `diagnostics-classify.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;

/// `parseUrl`.
fn parse_url_inner(url: String) -> Result<String, String> {
    let out = port::parse_url(url)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "parseUrl")]
pub fn parse_url(url: String) -> Result<String, JsError> {
    parse_url_inner(url).map_err(|e| JsError::new(&e))
}

/// `classify`.
fn classify_inner(
    parsed: String,
    health: String,
    internet: String,
    root: String,
) -> Result<String, String> {
    let parsed = crate::js::from_json(&parsed)?;
    let health = crate::js::from_json(&health)?;
    let internet = crate::js::from_json(&internet)?;
    let root = crate::js::from_json(&root)?;
    let out = port::classify(parsed, health, internet, root)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "classify")]
pub fn classify(
    parsed: String,
    health: String,
    internet: String,
    root: String,
) -> Result<String, JsError> {
    classify_inner(parsed, health, internet, root).map_err(|e| JsError::new(&e))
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

static S_PARSE_URL_OUT: wire::Schema = wire::Schema::Obj(&[
    ("valid", wire::Schema::Bool),
    ("scheme", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("host", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("port", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("isHostname", wire::Schema::Bool),
]);

/// `parseUrl` over the binary wire.
#[wasm_bindgen(js_name = "parseUrlWire")]
pub fn parse_url_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let url: String = r.string16()?;
        let out = &port::parse_url(url)?;
        wire::write_value(w, out, &S_PARSE_URL_OUT)?;
        Ok(())
    })
}

static S_CLASSIFY_0: wire::Schema = wire::Schema::Dyn;
static S_CLASSIFY_1: wire::Schema = wire::Schema::Dyn;
static S_CLASSIFY_2: wire::Schema = wire::Schema::Dyn;
static S_CLASSIFY_3: wire::Schema = wire::Schema::Dyn;
static S_CLASSIFY_OUT: wire::Schema = wire::Schema::Obj(&[
    ("classification", wire::Schema::Str16),
    ("summary", wire::Schema::Str16),
]);

/// `classify` over the binary wire.
#[wasm_bindgen(js_name = "classifyWire")]
pub fn classify_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let parsed: serde_json::Value = wire::read_value(r, &S_CLASSIFY_0)?;
        let health: serde_json::Value = wire::read_value(r, &S_CLASSIFY_1)?;
        let internet: serde_json::Value = wire::read_value(r, &S_CLASSIFY_2)?;
        let root: serde_json::Value = wire::read_value(r, &S_CLASSIFY_3)?;
        let out = &port::classify(parsed, health, internet, root)?;
        wire::write_value(w, out, &S_CLASSIFY_OUT)?;
        Ok(())
    })
}
