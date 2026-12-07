//! JS bindings for `graph-boundary.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod port;

/// `graphBoundary`.
fn graph_boundary_inner(input: String) -> Result<String, String> {
    let out = port::graph_boundary(input)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "graphBoundary")]
pub fn graph_boundary(input: String) -> Result<String, JsError> {
    graph_boundary_inner(input).map_err(|e| JsError::new(&e))
}
