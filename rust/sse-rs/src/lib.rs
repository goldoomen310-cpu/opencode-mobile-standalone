//! JS bindings for `sse.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod utf16;

fn sse_parser_new_inner() -> Result<port::SSEParser, String> {
    let out = port::SSEParser::new()?;
    Ok(out)
}

fn sse_parser_push_inner(
    inner: &mut port::SSEParser,
    chunk: String,
) -> Result<Vec<String>, String> {
    let out = inner.push(chunk)?;
    Ok(out)
}

/// Class `SSEParser`.
#[wasm_bindgen(js_name = "SSEParser")]
pub struct SSEParser {
    inner: port::SSEParser,
}

#[wasm_bindgen(js_class = "SSEParser")]
impl SSEParser {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Result<SSEParser, JsError> {
        let inner = sse_parser_new_inner().map_err(|e| JsError::new(&e))?;
        Ok(Self { inner })
    }

    #[wasm_bindgen(js_name = "push")]
    pub fn push(&mut self, chunk: String) -> Result<Vec<String>, JsError> {
        sse_parser_push_inner(&mut self.inner, chunk).map_err(|e| JsError::new(&e))
    }
}
