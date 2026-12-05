//! JS bindings (JSON strings in/out) over the pure live-dump core in
//! `port.rs`, following the repo's rust-anything crate conventions.
//! The same `port` module is the canonical logic for the Android adapters
//! in `modules/virtual-runtime` / `SandboxControl` (shadow pair) and is
//! ready to be bridged to JNI from the cdylib without API changes.

use wasm_bindgen::prelude::*;

pub mod port;

fn from_json<T: serde::de::DeserializeOwned>(text: &str) -> Result<T, JsError> {
    serde_json::from_str(text).map_err(|e| JsError::new(&e.to_string()))
}

fn to_json<T: serde::Serialize>(value: &T) -> Result<String, JsError> {
    serde_json::to_string(value).map_err(|e| JsError::new(&e.to_string()))
}

/// Fingerprints APK zip entries: `[{name,size}]` -> Fingerprint JSON.
#[wasm_bindgen(js_name = "fingerprintEntries")]
pub fn fingerprint_entries(entries_json: &str) -> Result<String, JsError> {
    let entries: Vec<port::ZipEntryInput> = from_json(entries_json)?;
    to_json(&port::fingerprint_entries(&entries))
}

/// Selects native dump ranges from /proc maps text.
/// Input JSON: `{text, libNames, maxBytes}`.
#[wasm_bindgen(js_name = "parseMaps")]
pub fn parse_maps(maps_json: &str) -> Result<String, JsError> {
    let input: port::ParseMapsInput = from_json(maps_json)?;
    to_json(&port::parse_maps(&input))
}

/// Resolves a subpath inside a sandbox root (traversal-guarded).
/// Input JSON: `{root, subpath}` -> `{ok, path, error}`.
#[wasm_bindgen(js_name = "resolveInside")]
pub fn resolve_inside(input_json: &str) -> Result<String, JsError> {
    let input: port::ResolveInput = from_json(input_json)?;
    to_json(&port::resolve_inside_wrapped(&input))
}

/// Parses SHA256SUMS text into `[{sha, path}]`.
#[wasm_bindgen(js_name = "parseSha256sums")]
pub fn parse_sha256sums(text: &str) -> Result<String, JsError> {
    to_json(&port::parse_sha256sums(text))
}
