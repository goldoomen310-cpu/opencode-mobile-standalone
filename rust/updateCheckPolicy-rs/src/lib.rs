//! JS bindings for `update-check-policy.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;

/// `parseVersion`.
fn parse_version_inner(raw: Option<String>) -> Result<String, String> {
    let out = port::parse_version(raw)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "parseVersion")]
pub fn parse_version(raw: Option<String>) -> Result<String, JsError> {
    parse_version_inner(raw).map_err(|e| JsError::new(&e))
}

/// `compareVersions`.
fn compare_versions_inner(a: String, b: String) -> Result<f64, String> {
    let out = port::compare_versions(a, b)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "compareVersions")]
pub fn compare_versions(a: String, b: String) -> Result<f64, JsError> {
    compare_versions_inner(a, b).map_err(|e| JsError::new(&e))
}

/// `isNewer`.
fn is_newer_inner(latest: Option<String>, current: Option<String>) -> Result<bool, String> {
    let out = port::is_newer(latest, current)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "isNewer")]
pub fn is_newer(latest: Option<String>, current: Option<String>) -> Result<bool, JsError> {
    is_newer_inner(latest, current).map_err(|e| JsError::new(&e))
}

/// `shouldCheck`.
fn should_check_inner(input: String) -> Result<bool, String> {
    let input = crate::js::from_json(&input)?;
    let out = port::should_check(input)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "shouldCheck")]
pub fn should_check(input: String) -> Result<bool, JsError> {
    should_check_inner(input).map_err(|e| JsError::new(&e))
}

/// `routeUpdateUrl`.
fn route_update_url_inner(
    installer_package_name: Option<String>,
    github_url: String,
) -> Result<String, String> {
    let out = port::route_update_url(installer_package_name, github_url)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "routeUpdateUrl")]
pub fn route_update_url(
    installer_package_name: Option<String>,
    github_url: String,
) -> Result<String, JsError> {
    route_update_url_inner(installer_package_name, github_url).map_err(|e| JsError::new(&e))
}

/// `shouldPrompt`.
fn should_prompt_inner(input: String) -> Result<bool, String> {
    let input = crate::js::from_json(&input)?;
    let out = port::should_prompt(input)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "shouldPrompt")]
pub fn should_prompt(input: String) -> Result<bool, JsError> {
    should_prompt_inner(input).map_err(|e| JsError::new(&e))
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

static S_PARSE_VERSION_OUT: wire::Schema =
    wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Num));

/// `parseVersion` over the binary wire.
#[wasm_bindgen(js_name = "parseVersionWire")]
pub fn parse_version_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let raw: Option<String> = r.opt_js(|r| r.string16())?;
        let out = &port::parse_version(raw)?;
        wire::write_value(w, out, &S_PARSE_VERSION_OUT)?;
        Ok(())
    })
}

static S_SHOULD_CHECK_0: wire::Schema = wire::Schema::Dyn;

/// `shouldCheck` over the binary wire.
#[wasm_bindgen(js_name = "shouldCheckWire")]
pub fn should_check_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let input: serde_json::Value = wire::read_value(r, &S_SHOULD_CHECK_0)?;
        let out = &port::should_check(input)?;
        w.bool(*out);
        Ok(())
    })
}

static S_ROUTE_UPDATE_URL_OUT: wire::Schema = wire::Schema::OptJs(&wire::Schema::Str16);

/// `routeUpdateUrl` over the binary wire.
#[wasm_bindgen(js_name = "routeUpdateUrlWire")]
pub fn route_update_url_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let installer_package_name: Option<String> = r.opt_js(|r| r.string16())?;
        let github_url: String = r.string16()?;
        let out = &port::route_update_url(installer_package_name, github_url)?;
        wire::write_value(w, out, &S_ROUTE_UPDATE_URL_OUT)?;
        Ok(())
    })
}

static S_SHOULD_PROMPT_0: wire::Schema = wire::Schema::Dyn;

/// `shouldPrompt` over the binary wire.
#[wasm_bindgen(js_name = "shouldPromptWire")]
pub fn should_prompt_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let input: serde_json::Value = wire::read_value(r, &S_SHOULD_PROMPT_0)?;
        let out = &port::should_prompt(input)?;
        w.bool(*out);
        Ok(())
    })
}
