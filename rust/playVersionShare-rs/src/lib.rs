//! JS bindings for `play-version-share.mjs`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `isPreApiSignupTag`.
fn is_pre_api_signup_tag_inner(tag: String) -> Result<String, String> {
    let tag = crate::js::from_json(&tag)?;
    let out = port::is_pre_api_signup_tag(tag)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "isPreApiSignupTag")]
pub fn is_pre_api_signup_tag(tag: String) -> Result<String, JsError> {
    is_pre_api_signup_tag_inner(tag).map_err(|e| JsError::new(&e))
}

/// `latestDailyDate`.
fn latest_daily_date_inner(metric_set: String) -> Result<String, String> {
    let metric_set = crate::js::from_json(&metric_set)?;
    let out = port::latest_daily_date(metric_set)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "latestDailyDate")]
pub fn latest_daily_date(metric_set: String) -> Result<String, JsError> {
    latest_daily_date_inner(metric_set).map_err(|e| JsError::new(&e))
}

/// `addDays`.
fn add_days_inner(arg0: String, delta: String) -> Result<String, String> {
    let arg0 = crate::js::from_json(&arg0)?;
    let delta = crate::js::from_json(&delta)?;
    let out = port::add_days(arg0, delta)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "addDays")]
pub fn add_days(arg0: String, delta: String) -> Result<String, JsError> {
    add_days_inner(arg0, delta).map_err(|e| JsError::new(&e))
}

/// `fmtDate`.
fn fmt_date_inner(d: String) -> Result<String, String> {
    let d = crate::js::from_json(&d)?;
    let out = port::fmt_date(d)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "fmtDate")]
pub fn fmt_date(d: String) -> Result<String, JsError> {
    fmt_date_inner(d).map_err(|e| JsError::new(&e))
}

/// `summarizeVersions`.
fn summarize_versions_inner(
    rows: String,
    first_api_signup_version_code: String,
) -> Result<String, String> {
    let rows = crate::js::from_json(&rows)?;
    let first_api_signup_version_code = crate::js::from_json(&first_api_signup_version_code)?;
    let out = port::summarize_versions(rows, first_api_signup_version_code)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "summarizeVersions")]
pub fn summarize_versions(
    rows: String,
    first_api_signup_version_code: String,
) -> Result<String, JsError> {
    summarize_versions_inner(rows, first_api_signup_version_code).map_err(|e| JsError::new(&e))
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

static S_IS_PRE_API_SIGNUP_TAG_0: wire::Schema = wire::Schema::Dyn;
static S_IS_PRE_API_SIGNUP_TAG_OUT: wire::Schema = wire::Schema::Dyn;

/// `isPreApiSignupTag` over the binary wire.
#[wasm_bindgen(js_name = "isPreApiSignupTagWire")]
pub fn is_pre_api_signup_tag_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let tag: serde_json::Value = wire::read_value(r, &S_IS_PRE_API_SIGNUP_TAG_0)?;
        let out = &port::is_pre_api_signup_tag(tag)?;
        wire::write_value(w, out, &S_IS_PRE_API_SIGNUP_TAG_OUT)?;
        Ok(())
    })
}

static S_LATEST_DAILY_DATE_0: wire::Schema = wire::Schema::Dyn;
static S_LATEST_DAILY_DATE_OUT: wire::Schema = wire::Schema::Dyn;

/// `latestDailyDate` over the binary wire.
#[wasm_bindgen(js_name = "latestDailyDateWire")]
pub fn latest_daily_date_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let metric_set: serde_json::Value = wire::read_value(r, &S_LATEST_DAILY_DATE_0)?;
        let out = &port::latest_daily_date(metric_set)?;
        wire::write_value(w, out, &S_LATEST_DAILY_DATE_OUT)?;
        Ok(())
    })
}

static S_ADD_DAYS_0: wire::Schema = wire::Schema::Dyn;
static S_ADD_DAYS_1: wire::Schema = wire::Schema::Dyn;
static S_ADD_DAYS_OUT: wire::Schema = wire::Schema::Dyn;

/// `addDays` over the binary wire.
#[wasm_bindgen(js_name = "addDaysWire")]
pub fn add_days_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let arg0: serde_json::Value = wire::read_value(r, &S_ADD_DAYS_0)?;
        let delta: serde_json::Value = wire::read_value(r, &S_ADD_DAYS_1)?;
        let out = &port::add_days(arg0, delta)?;
        wire::write_value(w, out, &S_ADD_DAYS_OUT)?;
        Ok(())
    })
}

static S_FMT_DATE_0: wire::Schema = wire::Schema::Dyn;
static S_FMT_DATE_OUT: wire::Schema = wire::Schema::Dyn;

/// `fmtDate` over the binary wire.
#[wasm_bindgen(js_name = "fmtDateWire")]
pub fn fmt_date_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let d: serde_json::Value = wire::read_value(r, &S_FMT_DATE_0)?;
        let out = &port::fmt_date(d)?;
        wire::write_value(w, out, &S_FMT_DATE_OUT)?;
        Ok(())
    })
}

static S_SUMMARIZE_VERSIONS_0: wire::Schema = wire::Schema::Dyn;
static S_SUMMARIZE_VERSIONS_OUT: wire::Schema = wire::Schema::Dyn;

/// `summarizeVersions` over the binary wire.
#[wasm_bindgen(js_name = "summarizeVersionsWire")]
pub fn summarize_versions_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let rows: serde_json::Value = wire::read_value(r, &S_SUMMARIZE_VERSIONS_0)?;
        let first_api_signup_version_code: Option<serde_json::Value> = wire::read_dyn_opt(r)?;
        let out = &port::summarize_versions(rows, first_api_signup_version_code)?;
        wire::write_value(w, out, &S_SUMMARIZE_VERSIONS_OUT)?;
        Ok(())
    })
}
