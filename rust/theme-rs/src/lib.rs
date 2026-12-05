//! JS bindings for `theme.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `isPresetId`.
fn is_preset_id_inner(value: String) -> Result<bool, String> {
    let value = crate::js::from_json(&value)?;
    let out = port::is_preset_id(value)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "isPresetId")]
pub fn is_preset_id(value: String) -> Result<bool, JsError> {
    is_preset_id_inner(value).map_err(|e| JsError::new(&e))
}

/// `getTheme`.
fn get_theme_inner(is_dark: bool, preset_id: Option<String>) -> Result<String, String> {
    let out = port::get_theme(is_dark, preset_id)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "getTheme")]
pub fn get_theme(is_dark: bool, preset_id: Option<String>) -> Result<String, JsError> {
    get_theme_inner(is_dark, preset_id).map_err(|e| JsError::new(&e))
}

/// `avatarColorFor`.
fn avatar_color_for_inner(seed: String) -> Result<String, String> {
    let out = port::avatar_color_for(seed)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "avatarColorFor")]
pub fn avatar_color_for(seed: String) -> Result<String, JsError> {
    avatar_color_for_inner(seed).map_err(|e| JsError::new(&e))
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

static S_IS_PRESET_ID_0: wire::Schema = wire::Schema::Dyn;

/// `isPresetId` over the binary wire.
#[wasm_bindgen(js_name = "isPresetIdWire")]
pub fn is_preset_id_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let value: serde_json::Value = wire::read_value(r, &S_IS_PRESET_ID_0)?;
        let out = &port::is_preset_id(value)?;
        wire::write_dyn(w, &serde_json::to_value(out).map_err(|e| e.to_string())?);
        Ok(())
    })
}

static S_GET_THEME_OUT: wire::Schema = wire::Schema::Obj(&[
    ("background", wire::Schema::Str16),
    ("surface", wire::Schema::Str16),
    ("surfaceRaised", wire::Schema::Str16),
    ("surfaceInteractiveWeak", wire::Schema::Str16),
    ("surfaceSuccess", wire::Schema::Str16),
    ("surfaceCritical", wire::Schema::Str16),
    ("textStrong", wire::Schema::Str16),
    ("textBase", wire::Schema::Str16),
    ("textWeak", wire::Schema::Str16),
    ("textWeaker", wire::Schema::Str16),
    ("textInteractive", wire::Schema::Str16),
    ("iconInvert", wire::Schema::Str16),
    ("borderWeak", wire::Schema::Str16),
    ("borderWeaker", wire::Schema::Str16),
    ("iconBase", wire::Schema::Str16),
    ("iconStrong", wire::Schema::Str16),
    ("buttonPrimary", wire::Schema::Str16),
    ("buttonPrimaryText", wire::Schema::Str16),
    ("interactive", wire::Schema::Str16),
    ("success", wire::Schema::Str16),
    ("warning", wire::Schema::Str16),
    ("error", wire::Schema::Str16),
    ("info", wire::Schema::Str16),
    ("diffAdd", wire::Schema::Str16),
    ("diffDelete", wire::Schema::Str16),
    ("markdownCodeBg", wire::Schema::Str16),
    ("markdownH2", wire::Schema::Str16),
    ("markdownLinkText", wire::Schema::Str16),
    ("markdownListMarker", wire::Schema::Str16),
    (
        "syntax",
        wire::Schema::Obj(&[
            ("comment", wire::Schema::Str16),
            ("keyword", wire::Schema::Str16),
            ("string", wire::Schema::Str16),
            ("property", wire::Schema::Str16),
            ("type", wire::Schema::Str16),
            ("constant", wire::Schema::Str16),
            ("variable", wire::Schema::Str16),
            ("operator", wire::Schema::Str16),
            ("punctuation", wire::Schema::Str16),
            ("number", wire::Schema::Str16),
            ("function", wire::Schema::Str16),
            ("attribute", wire::Schema::Str16),
        ]),
    ),
]);

/// `getTheme` over the binary wire.
#[wasm_bindgen(js_name = "getThemeWire")]
pub fn get_theme_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let is_dark: bool = r.bool()?;
        let preset_id: Option<String> = r.opt_js(|r| r.string16())?;
        let out = &port::get_theme(is_dark, preset_id)?;
        wire::write_value(w, out, &S_GET_THEME_OUT)?;
        Ok(())
    })
}
