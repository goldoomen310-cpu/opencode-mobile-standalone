//! JS bindings for `check-agent-text.mjs`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;

/// `isAgentMd`.
fn is_agent_md_inner(file: String) -> Result<String, String> {
    let file = crate::js::from_json(&file)?;
    let out = port::is_agent_md(file)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "isAgentMd")]
pub fn is_agent_md(file: String) -> Result<String, JsError> {
    is_agent_md_inner(file).map_err(|e| JsError::new(&e))
}

/// `checkGradleInvariants`.
fn check_gradle_invariants_inner(arg0: String) -> Result<String, String> {
    let arg0 = crate::js::from_json(&arg0)?;
    let out = port::check_gradle_invariants(arg0)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "checkGradleInvariants")]
pub fn check_gradle_invariants(arg0: String) -> Result<String, JsError> {
    check_gradle_invariants_inner(arg0).map_err(|e| JsError::new(&e))
}

/// `checkCrossPorts`.
fn check_cross_ports_inner(arg0: String) -> Result<String, String> {
    let arg0 = crate::js::from_json(&arg0)?;
    let out = port::check_cross_ports(arg0)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "checkCrossPorts")]
pub fn check_cross_ports(arg0: String) -> Result<String, JsError> {
    check_cross_ports_inner(arg0).map_err(|e| JsError::new(&e))
}

/// `checkPackageParity`.
fn check_package_parity_inner(arg0: String) -> Result<String, String> {
    let arg0 = crate::js::from_json(&arg0)?;
    let out = port::check_package_parity(arg0)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "checkPackageParity")]
pub fn check_package_parity(arg0: String) -> Result<String, JsError> {
    check_package_parity_inner(arg0).map_err(|e| JsError::new(&e))
}

/// `checkSetupNotRouted`.
fn check_setup_not_routed_inner(arg0: String) -> Result<String, String> {
    let arg0 = crate::js::from_json(&arg0)?;
    let out = port::check_setup_not_routed(arg0)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "checkSetupNotRouted")]
pub fn check_setup_not_routed(arg0: String) -> Result<String, JsError> {
    check_setup_not_routed_inner(arg0).map_err(|e| JsError::new(&e))
}

/// `checkCuaScript`.
fn check_cua_script_inner(text: String) -> Result<String, String> {
    let text = crate::js::from_json(&text)?;
    let out = port::check_cua_script(text)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "checkCuaScript")]
pub fn check_cua_script(text: String) -> Result<String, JsError> {
    check_cua_script_inner(text).map_err(|e| JsError::new(&e))
}

/// `checkFastlaneLimits`.
fn check_fastlane_limits_inner(arg0: String) -> Result<String, String> {
    let arg0 = crate::js::from_json(&arg0)?;
    let out = port::check_fastlane_limits(arg0)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "checkFastlaneLimits")]
pub fn check_fastlane_limits(arg0: String) -> Result<String, JsError> {
    check_fastlane_limits_inner(arg0).map_err(|e| JsError::new(&e))
}

/// `countAny`.
fn count_any_inner(text: String) -> Result<String, String> {
    let text = crate::js::from_json(&text)?;
    let out = port::count_any(text)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "countAny")]
pub fn count_any(text: String) -> Result<String, JsError> {
    count_any_inner(text).map_err(|e| JsError::new(&e))
}

/// `checkTrackedFiles`.
fn check_tracked_files_inner(files: String) -> Result<String, String> {
    let files = crate::js::from_json(&files)?;
    let out = port::check_tracked_files(files)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "checkTrackedFiles")]
pub fn check_tracked_files(files: String) -> Result<String, JsError> {
    check_tracked_files_inner(files).map_err(|e| JsError::new(&e))
}

/// `checkAgentBudgets`.
fn check_agent_budgets_inner(arg0: String) -> Result<String, String> {
    let arg0 = crate::js::from_json(&arg0)?;
    let out = port::check_agent_budgets(arg0)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "checkAgentBudgets")]
pub fn check_agent_budgets(arg0: String) -> Result<String, JsError> {
    check_agent_budgets_inner(arg0).map_err(|e| JsError::new(&e))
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

static S_IS_AGENT_MD_0: wire::Schema = wire::Schema::Dyn;
static S_IS_AGENT_MD_OUT: wire::Schema = wire::Schema::Dyn;

/// `isAgentMd` over the binary wire.
#[wasm_bindgen(js_name = "isAgentMdWire")]
pub fn is_agent_md_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let file: serde_json::Value = wire::read_value(r, &S_IS_AGENT_MD_0)?;
        let out = &port::is_agent_md(file)?;
        wire::write_value(w, out, &S_IS_AGENT_MD_OUT)?;
        Ok(())
    })
}

static S_CHECK_GRADLE_INVARIANTS_0: wire::Schema = wire::Schema::Dyn;
static S_CHECK_GRADLE_INVARIANTS_OUT: wire::Schema = wire::Schema::Dyn;

/// `checkGradleInvariants` over the binary wire.
#[wasm_bindgen(js_name = "checkGradleInvariantsWire")]
pub fn check_gradle_invariants_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let arg0: serde_json::Value = wire::read_value(r, &S_CHECK_GRADLE_INVARIANTS_0)?;
        let out = &port::check_gradle_invariants(arg0)?;
        wire::write_value(w, out, &S_CHECK_GRADLE_INVARIANTS_OUT)?;
        Ok(())
    })
}

static S_CHECK_CROSS_PORTS_0: wire::Schema = wire::Schema::Dyn;
static S_CHECK_CROSS_PORTS_OUT: wire::Schema = wire::Schema::Dyn;

/// `checkCrossPorts` over the binary wire.
#[wasm_bindgen(js_name = "checkCrossPortsWire")]
pub fn check_cross_ports_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let arg0: serde_json::Value = wire::read_value(r, &S_CHECK_CROSS_PORTS_0)?;
        let out = &port::check_cross_ports(arg0)?;
        wire::write_value(w, out, &S_CHECK_CROSS_PORTS_OUT)?;
        Ok(())
    })
}

static S_CHECK_PACKAGE_PARITY_0: wire::Schema = wire::Schema::Dyn;
static S_CHECK_PACKAGE_PARITY_OUT: wire::Schema = wire::Schema::Dyn;

/// `checkPackageParity` over the binary wire.
#[wasm_bindgen(js_name = "checkPackageParityWire")]
pub fn check_package_parity_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let arg0: serde_json::Value = wire::read_value(r, &S_CHECK_PACKAGE_PARITY_0)?;
        let out = &port::check_package_parity(arg0)?;
        wire::write_value(w, out, &S_CHECK_PACKAGE_PARITY_OUT)?;
        Ok(())
    })
}

static S_CHECK_SETUP_NOT_ROUTED_0: wire::Schema = wire::Schema::Dyn;
static S_CHECK_SETUP_NOT_ROUTED_OUT: wire::Schema = wire::Schema::Dyn;

/// `checkSetupNotRouted` over the binary wire.
#[wasm_bindgen(js_name = "checkSetupNotRoutedWire")]
pub fn check_setup_not_routed_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let arg0: serde_json::Value = wire::read_value(r, &S_CHECK_SETUP_NOT_ROUTED_0)?;
        let out = &port::check_setup_not_routed(arg0)?;
        wire::write_value(w, out, &S_CHECK_SETUP_NOT_ROUTED_OUT)?;
        Ok(())
    })
}

static S_CHECK_CUA_SCRIPT_0: wire::Schema = wire::Schema::Dyn;
static S_CHECK_CUA_SCRIPT_OUT: wire::Schema = wire::Schema::Dyn;

/// `checkCuaScript` over the binary wire.
#[wasm_bindgen(js_name = "checkCuaScriptWire")]
pub fn check_cua_script_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let text: serde_json::Value = wire::read_value(r, &S_CHECK_CUA_SCRIPT_0)?;
        let out = &port::check_cua_script(text)?;
        wire::write_value(w, out, &S_CHECK_CUA_SCRIPT_OUT)?;
        Ok(())
    })
}

static S_CHECK_FASTLANE_LIMITS_0: wire::Schema = wire::Schema::Dyn;
static S_CHECK_FASTLANE_LIMITS_OUT: wire::Schema = wire::Schema::Dyn;

/// `checkFastlaneLimits` over the binary wire.
#[wasm_bindgen(js_name = "checkFastlaneLimitsWire")]
pub fn check_fastlane_limits_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let arg0: serde_json::Value = wire::read_value(r, &S_CHECK_FASTLANE_LIMITS_0)?;
        let out = &port::check_fastlane_limits(arg0)?;
        wire::write_value(w, out, &S_CHECK_FASTLANE_LIMITS_OUT)?;
        Ok(())
    })
}

static S_COUNT_ANY_0: wire::Schema = wire::Schema::Dyn;
static S_COUNT_ANY_OUT: wire::Schema = wire::Schema::Dyn;

/// `countAny` over the binary wire.
#[wasm_bindgen(js_name = "countAnyWire")]
pub fn count_any_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let text: serde_json::Value = wire::read_value(r, &S_COUNT_ANY_0)?;
        let out = &port::count_any(text)?;
        wire::write_value(w, out, &S_COUNT_ANY_OUT)?;
        Ok(())
    })
}

static S_CHECK_TRACKED_FILES_0: wire::Schema = wire::Schema::Dyn;
static S_CHECK_TRACKED_FILES_OUT: wire::Schema = wire::Schema::Dyn;

/// `checkTrackedFiles` over the binary wire.
#[wasm_bindgen(js_name = "checkTrackedFilesWire")]
pub fn check_tracked_files_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let files: serde_json::Value = wire::read_value(r, &S_CHECK_TRACKED_FILES_0)?;
        let out = &port::check_tracked_files(files)?;
        wire::write_value(w, out, &S_CHECK_TRACKED_FILES_OUT)?;
        Ok(())
    })
}

static S_CHECK_AGENT_BUDGETS_0: wire::Schema = wire::Schema::Dyn;
static S_CHECK_AGENT_BUDGETS_OUT: wire::Schema = wire::Schema::Dyn;

/// `checkAgentBudgets` over the binary wire.
#[wasm_bindgen(js_name = "checkAgentBudgetsWire")]
pub fn check_agent_budgets_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let arg0: serde_json::Value = wire::read_value(r, &S_CHECK_AGENT_BUDGETS_0)?;
        let out = &port::check_agent_budgets(arg0)?;
        wire::write_value(w, out, &S_CHECK_AGENT_BUDGETS_OUT)?;
        Ok(())
    })
}
