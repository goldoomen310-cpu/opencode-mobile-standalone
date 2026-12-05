//! JS bindings for `release-uptake.mjs`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `versionOf`.
fn version_of_inner(release: String) -> Result<String, String> {
    let release = crate::js::from_json(&release)?;
    let out = port::version_of(release)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "versionOf")]
pub fn version_of(release: String) -> Result<String, JsError> {
    version_of_inner(release).map_err(|e| JsError::new(&e))
}

/// `compareVersions`.
fn compare_versions_inner(a: String, b: String) -> Result<String, String> {
    let a = crate::js::from_json(&a)?;
    let b = crate::js::from_json(&b)?;
    let out = port::compare_versions(a, b)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "compareVersions")]
pub fn compare_versions(a: String, b: String) -> Result<String, JsError> {
    compare_versions_inner(a, b).map_err(|e| JsError::new(&e))
}

/// `gatedShareFromSessions`.
fn gated_share_from_sessions_inner(
    sessions_json: String,
    gate_version: String,
) -> Result<String, String> {
    let sessions_json = crate::js::from_json(&sessions_json)?;
    let gate_version = crate::js::from_json(&gate_version)?;
    let out = port::gated_share_from_sessions(sessions_json, gate_version)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "gatedShareFromSessions")]
pub fn gated_share_from_sessions(
    sessions_json: String,
    gate_version: String,
) -> Result<String, JsError> {
    gated_share_from_sessions_inner(sessions_json, gate_version).map_err(|e| JsError::new(&e))
}

/// `staleLeader`.
fn stale_leader_inner(summary: String) -> Result<String, String> {
    let summary = crate::js::from_json(&summary)?;
    let out = port::stale_leader(summary)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "staleLeader")]
pub fn stale_leader(summary: String) -> Result<String, JsError> {
    stale_leader_inner(summary).map_err(|e| JsError::new(&e))
}

/// `dailySeries`.
fn daily_series_inner(sessions_json: String, gate_version: String) -> Result<String, String> {
    let sessions_json = crate::js::from_json(&sessions_json)?;
    let gate_version = crate::js::from_json(&gate_version)?;
    let out = port::daily_series(sessions_json, gate_version)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "dailySeries")]
pub fn daily_series(sessions_json: String, gate_version: String) -> Result<String, JsError> {
    daily_series_inner(sessions_json, gate_version).map_err(|e| JsError::new(&e))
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

static S_VERSION_OF_0: wire::Schema = wire::Schema::Dyn;
static S_VERSION_OF_OUT: wire::Schema = wire::Schema::Dyn;

/// `versionOf` over the binary wire.
#[wasm_bindgen(js_name = "versionOfWire")]
pub fn version_of_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let release: serde_json::Value = wire::read_value(r, &S_VERSION_OF_0)?;
        let out = &port::version_of(release)?;
        wire::write_value(w, out, &S_VERSION_OF_OUT)?;
        Ok(())
    })
}

static S_COMPARE_VERSIONS_0: wire::Schema = wire::Schema::Dyn;
static S_COMPARE_VERSIONS_1: wire::Schema = wire::Schema::Dyn;
static S_COMPARE_VERSIONS_OUT: wire::Schema = wire::Schema::Dyn;

/// `compareVersions` over the binary wire.
#[wasm_bindgen(js_name = "compareVersionsWire")]
pub fn compare_versions_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let a: serde_json::Value = wire::read_value(r, &S_COMPARE_VERSIONS_0)?;
        let b: serde_json::Value = wire::read_value(r, &S_COMPARE_VERSIONS_1)?;
        let out = &port::compare_versions(a, b)?;
        wire::write_value(w, out, &S_COMPARE_VERSIONS_OUT)?;
        Ok(())
    })
}

static S_GATED_SHARE_FROM_SESSIONS_0: wire::Schema = wire::Schema::Dyn;
static S_GATED_SHARE_FROM_SESSIONS_1: wire::Schema = wire::Schema::Dyn;
static S_GATED_SHARE_FROM_SESSIONS_OUT: wire::Schema = wire::Schema::Dyn;

/// `gatedShareFromSessions` over the binary wire.
#[wasm_bindgen(js_name = "gatedShareFromSessionsWire")]
pub fn gated_share_from_sessions_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let sessions_json: serde_json::Value = wire::read_value(r, &S_GATED_SHARE_FROM_SESSIONS_0)?;
        let gate_version: serde_json::Value = wire::read_value(r, &S_GATED_SHARE_FROM_SESSIONS_1)?;
        let out = &port::gated_share_from_sessions(sessions_json, gate_version)?;
        wire::write_value(w, out, &S_GATED_SHARE_FROM_SESSIONS_OUT)?;
        Ok(())
    })
}

static S_STALE_LEADER_0: wire::Schema = wire::Schema::Dyn;
static S_STALE_LEADER_OUT: wire::Schema = wire::Schema::Dyn;

/// `staleLeader` over the binary wire.
#[wasm_bindgen(js_name = "staleLeaderWire")]
pub fn stale_leader_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let summary: serde_json::Value = wire::read_value(r, &S_STALE_LEADER_0)?;
        let out = &port::stale_leader(summary)?;
        wire::write_value(w, out, &S_STALE_LEADER_OUT)?;
        Ok(())
    })
}

static S_DAILY_SERIES_0: wire::Schema = wire::Schema::Dyn;
static S_DAILY_SERIES_1: wire::Schema = wire::Schema::Dyn;
static S_DAILY_SERIES_OUT: wire::Schema = wire::Schema::Dyn;

/// `dailySeries` over the binary wire.
#[wasm_bindgen(js_name = "dailySeriesWire")]
pub fn daily_series_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let sessions_json: serde_json::Value = wire::read_value(r, &S_DAILY_SERIES_0)?;
        let gate_version: serde_json::Value = wire::read_value(r, &S_DAILY_SERIES_1)?;
        let out = &port::daily_series(sessions_json, gate_version)?;
        wire::write_value(w, out, &S_DAILY_SERIES_OUT)?;
        Ok(())
    })
}
