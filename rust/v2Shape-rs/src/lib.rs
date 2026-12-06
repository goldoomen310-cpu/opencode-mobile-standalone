//! JS bindings for `v2-shape.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;

/// `toSessionValue`.
fn to_session_value_inner(info: String) -> Result<String, String> {
    let info = crate::js::from_json(&info)?;
    let out = port::to_session_value(info)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "toSessionValue")]
pub fn to_session_value(info: String) -> Result<String, JsError> {
    to_session_value_inner(info).map_err(|e| JsError::new(&e))
}

/// `toMessageWithPartsValue`.
fn to_message_with_parts_value_inner(messages: String) -> Result<String, String> {
    let messages = crate::js::from_json(&messages)?;
    let out = port::to_message_with_parts_value(messages)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "toMessageWithPartsValue")]
pub fn to_message_with_parts_value(messages: String) -> Result<String, JsError> {
    to_message_with_parts_value_inner(messages).map_err(|e| JsError::new(&e))
}

/// `toPermissionRequestValue`.
fn to_permission_request_value_inner(req: String) -> Result<String, String> {
    let req = crate::js::from_json(&req)?;
    let out = port::to_permission_request_value(req)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "toPermissionRequestValue")]
pub fn to_permission_request_value(req: String) -> Result<String, JsError> {
    to_permission_request_value_inner(req).map_err(|e| JsError::new(&e))
}

/// `toQuestionRequestValue`.
fn to_question_request_value_inner(form: String) -> Result<String, String> {
    let form = crate::js::from_json(&form)?;
    let out = port::to_question_request_value(form)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "toQuestionRequestValue")]
pub fn to_question_request_value(form: String) -> Result<String, JsError> {
    to_question_request_value_inner(form).map_err(|e| JsError::new(&e))
}

/// `formAnswerFromFieldsValue`.
fn form_answer_from_fields_value_inner(fields: String, answers: String) -> Result<String, String> {
    let fields = crate::js::from_json(&fields)?;
    let answers = crate::js::from_json(&answers)?;
    let out = port::form_answer_from_fields_value(fields, answers)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "formAnswerFromFieldsValue")]
pub fn form_answer_from_fields_value(fields: String, answers: String) -> Result<String, JsError> {
    form_answer_from_fields_value_inner(fields, answers).map_err(|e| JsError::new(&e))
}

/// `toAgentValue`.
fn to_agent_value_inner(a: String) -> Result<String, String> {
    let a = crate::js::from_json(&a)?;
    let out = port::to_agent_value(a)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "toAgentValue")]
pub fn to_agent_value(a: String) -> Result<String, JsError> {
    to_agent_value_inner(a).map_err(|e| JsError::new(&e))
}

/// `toCommandValue`.
fn to_command_value_inner(c: String) -> Result<String, String> {
    let c = crate::js::from_json(&c)?;
    let out = port::to_command_value(c)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "toCommandValue")]
pub fn to_command_value(c: String) -> Result<String, JsError> {
    to_command_value_inner(c).map_err(|e| JsError::new(&e))
}

/// `toProjectValue`.
fn to_project_value_inner(p: String) -> Result<String, String> {
    let p = crate::js::from_json(&p)?;
    let out = port::to_project_value(p)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "toProjectValue")]
pub fn to_project_value(p: String) -> Result<String, JsError> {
    to_project_value_inner(p).map_err(|e| JsError::new(&e))
}

/// `toFileEntriesValue`.
fn to_file_entries_value_inner(location: String, entries: String) -> Result<String, String> {
    let location = crate::js::from_json(&location)?;
    let entries = crate::js::from_json(&entries)?;
    let out = port::to_file_entries_value(location, entries)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "toFileEntriesValue")]
pub fn to_file_entries_value(location: String, entries: String) -> Result<String, JsError> {
    to_file_entries_value_inner(location, entries).map_err(|e| JsError::new(&e))
}

/// `toProviderCatalogValue`.
fn to_provider_catalog_value_inner(
    providers: String,
    models: String,
    default_model: String,
) -> Result<String, String> {
    let providers = crate::js::from_json(&providers)?;
    let models = crate::js::from_json(&models)?;
    let default_model = crate::js::from_json(&default_model)?;
    let out = port::to_provider_catalog_value(providers, models, default_model)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "toProviderCatalogValue")]
pub fn to_provider_catalog_value(
    providers: String,
    models: String,
    default_model: String,
) -> Result<String, JsError> {
    to_provider_catalog_value_inner(providers, models, default_model).map_err(|e| JsError::new(&e))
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

static S_TO_SESSION_VALUE_0: wire::Schema = wire::Schema::Dyn;
static S_TO_SESSION_VALUE_OUT: wire::Schema = wire::Schema::Dyn;

/// `toSessionValue` over the binary wire.
#[wasm_bindgen(js_name = "toSessionValueWire")]
pub fn to_session_value_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let info: serde_json::Value = wire::read_value(r, &S_TO_SESSION_VALUE_0)?;
        let out = &port::to_session_value(info)?;
        wire::write_value(w, out, &S_TO_SESSION_VALUE_OUT)?;
        Ok(())
    })
}

static S_TO_MESSAGE_WITH_PARTS_VALUE_0: wire::Schema = wire::Schema::Dyn;
static S_TO_MESSAGE_WITH_PARTS_VALUE_OUT: wire::Schema = wire::Schema::Dyn;

/// `toMessageWithPartsValue` over the binary wire.
#[wasm_bindgen(js_name = "toMessageWithPartsValueWire")]
pub fn to_message_with_parts_value_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let messages: serde_json::Value = wire::read_value(r, &S_TO_MESSAGE_WITH_PARTS_VALUE_0)?;
        let out = &port::to_message_with_parts_value(messages)?;
        wire::write_value(w, out, &S_TO_MESSAGE_WITH_PARTS_VALUE_OUT)?;
        Ok(())
    })
}

static S_TO_PERMISSION_REQUEST_VALUE_0: wire::Schema = wire::Schema::Dyn;
static S_TO_PERMISSION_REQUEST_VALUE_OUT: wire::Schema = wire::Schema::Dyn;

/// `toPermissionRequestValue` over the binary wire.
#[wasm_bindgen(js_name = "toPermissionRequestValueWire")]
pub fn to_permission_request_value_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let req: serde_json::Value = wire::read_value(r, &S_TO_PERMISSION_REQUEST_VALUE_0)?;
        let out = &port::to_permission_request_value(req)?;
        wire::write_value(w, out, &S_TO_PERMISSION_REQUEST_VALUE_OUT)?;
        Ok(())
    })
}

static S_TO_QUESTION_REQUEST_VALUE_0: wire::Schema = wire::Schema::Dyn;
static S_TO_QUESTION_REQUEST_VALUE_OUT: wire::Schema = wire::Schema::Dyn;

/// `toQuestionRequestValue` over the binary wire.
#[wasm_bindgen(js_name = "toQuestionRequestValueWire")]
pub fn to_question_request_value_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let form: serde_json::Value = wire::read_value(r, &S_TO_QUESTION_REQUEST_VALUE_0)?;
        let out = &port::to_question_request_value(form)?;
        wire::write_value(w, out, &S_TO_QUESTION_REQUEST_VALUE_OUT)?;
        Ok(())
    })
}

static S_FORM_ANSWER_FROM_FIELDS_VALUE_0: wire::Schema = wire::Schema::Dyn;
static S_FORM_ANSWER_FROM_FIELDS_VALUE_1: wire::Schema = wire::Schema::Dyn;
static S_FORM_ANSWER_FROM_FIELDS_VALUE_OUT: wire::Schema = wire::Schema::Dyn;

/// `formAnswerFromFieldsValue` over the binary wire.
#[wasm_bindgen(js_name = "formAnswerFromFieldsValueWire")]
pub fn form_answer_from_fields_value_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let fields: serde_json::Value = wire::read_value(r, &S_FORM_ANSWER_FROM_FIELDS_VALUE_0)?;
        let answers: serde_json::Value = wire::read_value(r, &S_FORM_ANSWER_FROM_FIELDS_VALUE_1)?;
        let out = &port::form_answer_from_fields_value(fields, answers)?;
        wire::write_value(w, out, &S_FORM_ANSWER_FROM_FIELDS_VALUE_OUT)?;
        Ok(())
    })
}

static S_TO_AGENT_VALUE_0: wire::Schema = wire::Schema::Dyn;
static S_TO_AGENT_VALUE_OUT: wire::Schema = wire::Schema::Dyn;

/// `toAgentValue` over the binary wire.
#[wasm_bindgen(js_name = "toAgentValueWire")]
pub fn to_agent_value_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let a: serde_json::Value = wire::read_value(r, &S_TO_AGENT_VALUE_0)?;
        let out = &port::to_agent_value(a)?;
        wire::write_value(w, out, &S_TO_AGENT_VALUE_OUT)?;
        Ok(())
    })
}

static S_TO_COMMAND_VALUE_0: wire::Schema = wire::Schema::Dyn;
static S_TO_COMMAND_VALUE_OUT: wire::Schema = wire::Schema::Dyn;

/// `toCommandValue` over the binary wire.
#[wasm_bindgen(js_name = "toCommandValueWire")]
pub fn to_command_value_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let c: serde_json::Value = wire::read_value(r, &S_TO_COMMAND_VALUE_0)?;
        let out = &port::to_command_value(c)?;
        wire::write_value(w, out, &S_TO_COMMAND_VALUE_OUT)?;
        Ok(())
    })
}

static S_TO_PROJECT_VALUE_0: wire::Schema = wire::Schema::Dyn;
static S_TO_PROJECT_VALUE_OUT: wire::Schema = wire::Schema::Dyn;

/// `toProjectValue` over the binary wire.
#[wasm_bindgen(js_name = "toProjectValueWire")]
pub fn to_project_value_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let p: serde_json::Value = wire::read_value(r, &S_TO_PROJECT_VALUE_0)?;
        let out = &port::to_project_value(p)?;
        wire::write_value(w, out, &S_TO_PROJECT_VALUE_OUT)?;
        Ok(())
    })
}

static S_TO_FILE_ENTRIES_VALUE_0: wire::Schema = wire::Schema::Dyn;
static S_TO_FILE_ENTRIES_VALUE_1: wire::Schema = wire::Schema::Dyn;
static S_TO_FILE_ENTRIES_VALUE_OUT: wire::Schema = wire::Schema::Dyn;

/// `toFileEntriesValue` over the binary wire.
#[wasm_bindgen(js_name = "toFileEntriesValueWire")]
pub fn to_file_entries_value_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let location: serde_json::Value = wire::read_value(r, &S_TO_FILE_ENTRIES_VALUE_0)?;
        let entries: serde_json::Value = wire::read_value(r, &S_TO_FILE_ENTRIES_VALUE_1)?;
        let out = &port::to_file_entries_value(location, entries)?;
        wire::write_value(w, out, &S_TO_FILE_ENTRIES_VALUE_OUT)?;
        Ok(())
    })
}

static S_TO_PROVIDER_CATALOG_VALUE_0: wire::Schema = wire::Schema::Dyn;
static S_TO_PROVIDER_CATALOG_VALUE_1: wire::Schema = wire::Schema::Dyn;
static S_TO_PROVIDER_CATALOG_VALUE_2: wire::Schema = wire::Schema::Dyn;
static S_TO_PROVIDER_CATALOG_VALUE_OUT: wire::Schema = wire::Schema::Dyn;

/// `toProviderCatalogValue` over the binary wire.
#[wasm_bindgen(js_name = "toProviderCatalogValueWire")]
pub fn to_provider_catalog_value_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let providers: serde_json::Value = wire::read_value(r, &S_TO_PROVIDER_CATALOG_VALUE_0)?;
        let models: serde_json::Value = wire::read_value(r, &S_TO_PROVIDER_CATALOG_VALUE_1)?;
        let default_model: serde_json::Value = wire::read_value(r, &S_TO_PROVIDER_CATALOG_VALUE_2)?;
        let out = &port::to_provider_catalog_value(providers, models, default_model)?;
        wire::write_value(w, out, &S_TO_PROVIDER_CATALOG_VALUE_OUT)?;
        Ok(())
    })
}
