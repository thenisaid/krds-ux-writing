//! JS bindings for `utf16.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod port;

/// `utf16Api`.
fn utf16_api_inner(input: String) -> Result<String, String> {
    let out = port::utf16_api(input)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "utf16Api")]
pub fn utf16_api(input: String) -> Result<String, JsError> {
    utf16_api_inner(input).map_err(|e| JsError::new(&e))
}
