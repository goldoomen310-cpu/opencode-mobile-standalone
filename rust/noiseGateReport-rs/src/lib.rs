//! JS bindings for `noise-gate-report.mjs`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `grade`.
fn grade_inner(arg0: String) -> Result<String, String> {
    let arg0 = crate::js::from_json(&arg0)?;
    let out = port::grade(arg0)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "grade")]
pub fn grade(arg0: String) -> Result<String, JsError> {
    grade_inner(arg0).map_err(|e| JsError::new(&e))
}

/// `orgOutlook`.
fn org_outlook_inner(arg0: String) -> Result<String, String> {
    let arg0 = crate::js::from_json(&arg0)?;
    let out = port::org_outlook(arg0)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "orgOutlook")]
pub fn org_outlook(arg0: String) -> Result<String, JsError> {
    org_outlook_inner(arg0).map_err(|e| JsError::new(&e))
}

/// `gatedShareFromPlay`.
fn gated_share_from_play_inner(
    play_json: String,
    first_gated_version_code: String,
) -> Result<String, String> {
    let play_json = crate::js::from_json(&play_json)?;
    let first_gated_version_code = crate::js::from_json(&first_gated_version_code)?;
    let out = port::gated_share_from_play(play_json, first_gated_version_code)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "gatedShareFromPlay")]
pub fn gated_share_from_play(
    play_json: String,
    first_gated_version_code: String,
) -> Result<String, JsError> {
    gated_share_from_play_inner(play_json, first_gated_version_code).map_err(|e| JsError::new(&e))
}

/// `resolveWindows`.
fn resolve_windows_inner(args: String, rollout_at: String, now: String) -> Result<String, String> {
    let args = crate::js::from_json(&args)?;
    let rollout_at = crate::js::from_json(&rollout_at)?;
    let now = crate::js::from_json(&now)?;
    let out = port::resolve_windows(args, rollout_at, now)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "resolveWindows")]
pub fn resolve_windows(args: String, rollout_at: String, now: String) -> Result<String, JsError> {
    resolve_windows_inner(args, rollout_at, now).map_err(|e| JsError::new(&e))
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

static S_GRADE_0: wire::Schema = wire::Schema::Dyn;
static S_GRADE_OUT: wire::Schema = wire::Schema::Dyn;

/// `grade` over the binary wire.
#[wasm_bindgen(js_name = "gradeWire")]
pub fn grade_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let arg0: serde_json::Value = wire::read_value(r, &S_GRADE_0)?;
        let out = &port::grade(arg0)?;
        wire::write_value(w, out, &S_GRADE_OUT)?;
        Ok(())
    })
}

static S_ORG_OUTLOOK_0: wire::Schema = wire::Schema::Dyn;
static S_ORG_OUTLOOK_OUT: wire::Schema = wire::Schema::Dyn;

/// `orgOutlook` over the binary wire.
#[wasm_bindgen(js_name = "orgOutlookWire")]
pub fn org_outlook_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let arg0: serde_json::Value = wire::read_value(r, &S_ORG_OUTLOOK_0)?;
        let out = &port::org_outlook(arg0)?;
        wire::write_value(w, out, &S_ORG_OUTLOOK_OUT)?;
        Ok(())
    })
}

static S_GATED_SHARE_FROM_PLAY_0: wire::Schema = wire::Schema::Dyn;
static S_GATED_SHARE_FROM_PLAY_OUT: wire::Schema = wire::Schema::Dyn;

/// `gatedShareFromPlay` over the binary wire.
#[wasm_bindgen(js_name = "gatedShareFromPlayWire")]
pub fn gated_share_from_play_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let play_json: serde_json::Value = wire::read_value(r, &S_GATED_SHARE_FROM_PLAY_0)?;
        let first_gated_version_code: Option<serde_json::Value> = wire::read_dyn_opt(r)?;
        let out = &port::gated_share_from_play(play_json, first_gated_version_code)?;
        wire::write_value(w, out, &S_GATED_SHARE_FROM_PLAY_OUT)?;
        Ok(())
    })
}

static S_RESOLVE_WINDOWS_0: wire::Schema = wire::Schema::Dyn;
static S_RESOLVE_WINDOWS_1: wire::Schema = wire::Schema::Dyn;
static S_RESOLVE_WINDOWS_OUT: wire::Schema = wire::Schema::Dyn;

/// `resolveWindows` over the binary wire.
#[wasm_bindgen(js_name = "resolveWindowsWire")]
pub fn resolve_windows_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let args: serde_json::Value = wire::read_value(r, &S_RESOLVE_WINDOWS_0)?;
        let rollout_at: serde_json::Value = wire::read_value(r, &S_RESOLVE_WINDOWS_1)?;
        let now: Option<serde_json::Value> = wire::read_dyn_opt(r)?;
        let out = &port::resolve_windows(args, rollout_at, now)?;
        wire::write_value(w, out, &S_RESOLVE_WINDOWS_OUT)?;
        Ok(())
    })
}
