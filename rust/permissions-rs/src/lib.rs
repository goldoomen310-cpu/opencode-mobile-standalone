//! JS bindings for `permissions.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;

/// `normalizePermissionEvent`.
fn normalize_permission_event_inner(event: String) -> Result<String, String> {
    let event = crate::js::from_json(&event)?;
    let out = port::normalize_permission_event(event)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "normalizePermissionEvent")]
pub fn normalize_permission_event(event: String) -> Result<String, JsError> {
    normalize_permission_event_inner(event).map_err(|e| JsError::new(&e))
}

/// `normalizePendingPermission`.
fn normalize_pending_permission_inner(value: String) -> Result<String, String> {
    let value = crate::js::from_json(&value)?;
    let out = port::normalize_pending_permission(value)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "normalizePendingPermission")]
pub fn normalize_pending_permission(value: String) -> Result<String, JsError> {
    normalize_pending_permission_inner(value).map_err(|e| JsError::new(&e))
}

/// `mergePendingPermissions`.
fn merge_pending_permissions_inner(current: String, incoming: String) -> Result<String, String> {
    let current = crate::js::from_json(&current)?;
    let incoming = crate::js::from_json(&incoming)?;
    let out = port::merge_pending_permissions(current, incoming)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "mergePendingPermissions")]
pub fn merge_pending_permissions(current: String, incoming: String) -> Result<String, JsError> {
    merge_pending_permissions_inner(current, incoming).map_err(|e| JsError::new(&e))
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

static S_NORMALIZE_PERMISSION_EVENT_0: wire::Schema = wire::Schema::Dyn;
static S_NORMALIZE_PERMISSION_EVENT_OUT: wire::Schema = wire::Schema::Dyn;

/// `normalizePermissionEvent` over the binary wire.
#[wasm_bindgen(js_name = "normalizePermissionEventWire")]
pub fn normalize_permission_event_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let event: serde_json::Value = wire::read_value(r, &S_NORMALIZE_PERMISSION_EVENT_0)?;
        let out = &port::normalize_permission_event(event)?;
        wire::write_value(w, out, &S_NORMALIZE_PERMISSION_EVENT_OUT)?;
        Ok(())
    })
}

static S_NORMALIZE_PENDING_PERMISSION_0: wire::Schema = wire::Schema::Dyn;
static S_NORMALIZE_PENDING_PERMISSION_OUT: wire::Schema = wire::Schema::Dyn;

/// `normalizePendingPermission` over the binary wire.
#[wasm_bindgen(js_name = "normalizePendingPermissionWire")]
pub fn normalize_pending_permission_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let value: serde_json::Value = wire::read_value(r, &S_NORMALIZE_PENDING_PERMISSION_0)?;
        let out = &port::normalize_pending_permission(value)?;
        wire::write_value(w, out, &S_NORMALIZE_PENDING_PERMISSION_OUT)?;
        Ok(())
    })
}

static S_MERGE_PENDING_PERMISSIONS_0: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("sessionID", wire::Schema::Str16),
    ("permission", wire::Schema::Str16),
    ("patterns", wire::Schema::List(&wire::Schema::Str16)),
    ("metadata", wire::Schema::Map16(&wire::Schema::Dyn)),
    (
        "tool",
        wire::Schema::OptJs(&wire::Schema::Obj(&[
            ("messageID", wire::Schema::Str16),
            ("callID", wire::Schema::Str16),
        ])),
    ),
    ("action", wire::Schema::OptJs(&wire::Schema::Str16)),
    (
        "resources",
        wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Str16)),
    ),
    (
        "save",
        wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Str16)),
    ),
    (
        "source",
        wire::Schema::OptJs(&wire::Schema::Map16(&wire::Schema::Dyn)),
    ),
]));
static S_MERGE_PENDING_PERMISSIONS_1: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("sessionID", wire::Schema::Str16),
    ("permission", wire::Schema::Str16),
    ("patterns", wire::Schema::List(&wire::Schema::Str16)),
    ("metadata", wire::Schema::Map16(&wire::Schema::Dyn)),
    (
        "tool",
        wire::Schema::OptJs(&wire::Schema::Obj(&[
            ("messageID", wire::Schema::Str16),
            ("callID", wire::Schema::Str16),
        ])),
    ),
    ("action", wire::Schema::OptJs(&wire::Schema::Str16)),
    (
        "resources",
        wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Str16)),
    ),
    (
        "save",
        wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Str16)),
    ),
    (
        "source",
        wire::Schema::OptJs(&wire::Schema::Map16(&wire::Schema::Dyn)),
    ),
]));

/// `mergePendingPermissions` over the binary wire.
#[wasm_bindgen(js_name = "mergePendingPermissionsWire")]
pub fn merge_pending_permissions_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let current: Vec<serde_json::Value> =
            r.list(|r| wire::read_value(r, S_MERGE_PENDING_PERMISSIONS_0.inner()))?;
        let incoming: Vec<serde_json::Value> =
            r.list(|r| wire::read_value(r, S_MERGE_PENDING_PERMISSIONS_1.inner()))?;
        let out = &port::merge_pending_permissions(current, incoming)?;
        wire::write_dyn(w, &serde_json::to_value(out).map_err(|e| e.to_string())?);
        Ok(())
    })
}
