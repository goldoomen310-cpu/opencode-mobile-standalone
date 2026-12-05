//! JS bindings for `verify-release-bundle.mjs`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `checkBundle`.
fn check_bundle_inner(bundle: String, opts: String) -> Result<String, String> {
    let bundle = crate::js::from_json(&bundle)?;
    let opts = crate::js::from_json(&opts)?;
    let out = port::check_bundle(bundle, opts)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "checkBundle")]
pub fn check_bundle(bundle: String, opts: String) -> Result<String, JsError> {
    check_bundle_inner(bundle, opts).map_err(|e| JsError::new(&e))
}

/// `bundleDebugId`.
fn bundle_debug_id_inner(bundle: String) -> Result<String, String> {
    let bundle = crate::js::from_json(&bundle)?;
    let out = port::bundle_debug_id(bundle)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "bundleDebugId")]
pub fn bundle_debug_id(bundle: String) -> Result<String, JsError> {
    bundle_debug_id_inner(bundle).map_err(|e| JsError::new(&e))
}

/// `sourceMapDebugId`.
fn source_map_debug_id_inner(source_map: String) -> Result<String, String> {
    let source_map = crate::js::from_json(&source_map)?;
    let out = port::source_map_debug_id(source_map)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "sourceMapDebugId")]
pub fn source_map_debug_id(source_map: String) -> Result<String, JsError> {
    source_map_debug_id_inner(source_map).map_err(|e| JsError::new(&e))
}

/// `checkDebugId`.
fn check_debug_id_inner(bundle: String, source_map: String) -> Result<String, String> {
    let bundle = crate::js::from_json(&bundle)?;
    let source_map = crate::js::from_json(&source_map)?;
    let out = port::check_debug_id(bundle, source_map)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "checkDebugId")]
pub fn check_debug_id(bundle: String, source_map: String) -> Result<String, JsError> {
    check_debug_id_inner(bundle, source_map).map_err(|e| JsError::new(&e))
}

/// `dsnProjectId`.
fn dsn_project_id_inner(dsn: String) -> Result<String, String> {
    let dsn = crate::js::from_json(&dsn)?;
    let out = port::dsn_project_id(dsn)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "dsnProjectId")]
pub fn dsn_project_id(dsn: String) -> Result<String, JsError> {
    dsn_project_id_inner(dsn).map_err(|e| JsError::new(&e))
}

/// `checkAppConfig`.
fn check_app_config_inner(config_json: String, expected_version: String) -> Result<String, String> {
    let config_json = crate::js::from_json(&config_json)?;
    let expected_version = crate::js::from_json(&expected_version)?;
    let out = port::check_app_config(config_json, expected_version)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "checkAppConfig")]
pub fn check_app_config(config_json: String, expected_version: String) -> Result<String, JsError> {
    check_app_config_inner(config_json, expected_version).map_err(|e| JsError::new(&e))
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

static S_CHECK_BUNDLE_0: wire::Schema = wire::Schema::Dyn;
static S_CHECK_BUNDLE_OUT: wire::Schema = wire::Schema::Dyn;

/// `checkBundle` over the binary wire.
#[wasm_bindgen(js_name = "checkBundleWire")]
pub fn check_bundle_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let bundle: serde_json::Value = wire::read_value(r, &S_CHECK_BUNDLE_0)?;
        let opts: Option<serde_json::Value> = wire::read_dyn_opt(r)?;
        let out = &port::check_bundle(bundle, opts)?;
        wire::write_value(w, out, &S_CHECK_BUNDLE_OUT)?;
        Ok(())
    })
}

static S_BUNDLE_DEBUG_ID_0: wire::Schema = wire::Schema::Dyn;
static S_BUNDLE_DEBUG_ID_OUT: wire::Schema = wire::Schema::Dyn;

/// `bundleDebugId` over the binary wire.
#[wasm_bindgen(js_name = "bundleDebugIdWire")]
pub fn bundle_debug_id_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let bundle: serde_json::Value = wire::read_value(r, &S_BUNDLE_DEBUG_ID_0)?;
        let out = &port::bundle_debug_id(bundle)?;
        wire::write_value(w, out, &S_BUNDLE_DEBUG_ID_OUT)?;
        Ok(())
    })
}

static S_SOURCE_MAP_DEBUG_ID_0: wire::Schema = wire::Schema::Dyn;
static S_SOURCE_MAP_DEBUG_ID_OUT: wire::Schema = wire::Schema::Dyn;

/// `sourceMapDebugId` over the binary wire.
#[wasm_bindgen(js_name = "sourceMapDebugIdWire")]
pub fn source_map_debug_id_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let source_map: serde_json::Value = wire::read_value(r, &S_SOURCE_MAP_DEBUG_ID_0)?;
        let out = &port::source_map_debug_id(source_map)?;
        wire::write_value(w, out, &S_SOURCE_MAP_DEBUG_ID_OUT)?;
        Ok(())
    })
}

static S_CHECK_DEBUG_ID_0: wire::Schema = wire::Schema::Dyn;
static S_CHECK_DEBUG_ID_1: wire::Schema = wire::Schema::Dyn;
static S_CHECK_DEBUG_ID_OUT: wire::Schema = wire::Schema::Dyn;

/// `checkDebugId` over the binary wire.
#[wasm_bindgen(js_name = "checkDebugIdWire")]
pub fn check_debug_id_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let bundle: serde_json::Value = wire::read_value(r, &S_CHECK_DEBUG_ID_0)?;
        let source_map: serde_json::Value = wire::read_value(r, &S_CHECK_DEBUG_ID_1)?;
        let out = &port::check_debug_id(bundle, source_map)?;
        wire::write_value(w, out, &S_CHECK_DEBUG_ID_OUT)?;
        Ok(())
    })
}

static S_DSN_PROJECT_ID_0: wire::Schema = wire::Schema::Dyn;
static S_DSN_PROJECT_ID_OUT: wire::Schema = wire::Schema::Dyn;

/// `dsnProjectId` over the binary wire.
#[wasm_bindgen(js_name = "dsnProjectIdWire")]
pub fn dsn_project_id_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let dsn: serde_json::Value = wire::read_value(r, &S_DSN_PROJECT_ID_0)?;
        let out = &port::dsn_project_id(dsn)?;
        wire::write_value(w, out, &S_DSN_PROJECT_ID_OUT)?;
        Ok(())
    })
}

static S_CHECK_APP_CONFIG_0: wire::Schema = wire::Schema::Dyn;
static S_CHECK_APP_CONFIG_1: wire::Schema = wire::Schema::Dyn;
static S_CHECK_APP_CONFIG_OUT: wire::Schema = wire::Schema::Dyn;

/// `checkAppConfig` over the binary wire.
#[wasm_bindgen(js_name = "checkAppConfigWire")]
pub fn check_app_config_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let config_json: serde_json::Value = wire::read_value(r, &S_CHECK_APP_CONFIG_0)?;
        let expected_version: serde_json::Value = wire::read_value(r, &S_CHECK_APP_CONFIG_1)?;
        let out = &port::check_app_config(config_json, expected_version)?;
        wire::write_value(w, out, &S_CHECK_APP_CONFIG_OUT)?;
        Ok(())
    })
}
