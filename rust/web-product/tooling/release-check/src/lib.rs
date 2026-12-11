//! JS bindings for `index.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod port;

/// `characterize`.
fn characterize_inner(input: String) -> Result<String, String> {
    let out = port::characterize(input)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "characterize")]
pub fn characterize(input: String) -> Result<String, JsError> {
    characterize_inner(input).map_err(|e| JsError::new(&e))
}
