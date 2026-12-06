//! JS bindings for `functional.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod port;

/// `normalizePath`.
fn normalize_path_inner(input: String) -> Result<String, String> {
    let out = port::normalize_path(input)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "normalizePath")]
pub fn normalize_path(input: String) -> Result<String, JsError> {
    normalize_path_inner(input).map_err(|e| JsError::new(&e))
}

/// `pathForFile`.
fn path_for_file_inner(input: String) -> Result<String, String> {
    let out = port::path_for_file(input)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "pathForFile")]
pub fn path_for_file(input: String) -> Result<String, JsError> {
    path_for_file_inner(input).map_err(|e| JsError::new(&e))
}

/// `labelProblems`.
fn label_problems_inner(input: String) -> Result<String, String> {
    let out = port::label_problems(input)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "labelProblems")]
pub fn label_problems(input: String) -> Result<String, JsError> {
    label_problems_inner(input).map_err(|e| JsError::new(&e))
}

/// `activeTabFor`.
fn active_tab_for_inner(input: String) -> Result<String, String> {
    let out = port::active_tab_for(input)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "activeTabFor")]
pub fn active_tab_for(input: String) -> Result<String, JsError> {
    active_tab_for_inner(input).map_err(|e| JsError::new(&e))
}

/// `activeSubFor`.
fn active_sub_for_inner(input: String) -> Result<String, String> {
    let out = port::active_sub_for(input)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "activeSubFor")]
pub fn active_sub_for(input: String) -> Result<String, JsError> {
    active_sub_for_inner(input).map_err(|e| JsError::new(&e))
}

/// `ariaCurrentFor`.
fn aria_current_for_inner(input: String) -> Result<String, String> {
    let out = port::aria_current_for(input)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "ariaCurrentFor")]
pub fn aria_current_for(input: String) -> Result<String, JsError> {
    aria_current_for_inner(input).map_err(|e| JsError::new(&e))
}

/// `basePaths`.
fn base_paths_inner(context: String, input: String) -> Result<String, String> {
    let out = port::base_paths(context, input)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "basePaths")]
pub fn base_paths(context: String, input: String) -> Result<String, JsError> {
    base_paths_inner(context, input).map_err(|e| JsError::new(&e))
}

/// `parseDerivedGuide`.
fn parse_derived_guide_inner(input: String) -> Result<String, String> {
    let out = port::parse_derived_guide(input)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "parseDerivedGuide")]
pub fn parse_derived_guide(input: String) -> Result<String, JsError> {
    parse_derived_guide_inner(input).map_err(|e| JsError::new(&e))
}

/// `renderArchive`.
fn render_archive_inner(input: String) -> Result<String, String> {
    let out = port::render_archive(input)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "renderArchive")]
pub fn render_archive(input: String) -> Result<String, JsError> {
    render_archive_inner(input).map_err(|e| JsError::new(&e))
}

/// `buildFullEntries`.
fn build_full_entries_inner(input: String) -> Result<String, String> {
    let out = port::build_full_entries(input)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "buildFullEntries")]
pub fn build_full_entries(input: String) -> Result<String, JsError> {
    build_full_entries_inner(input).map_err(|e| JsError::new(&e))
}

/// `renderFullRows`.
fn render_full_rows_inner(input: String) -> Result<String, String> {
    let out = port::render_full_rows(input)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "renderFullRows")]
pub fn render_full_rows(input: String) -> Result<String, JsError> {
    render_full_rows_inner(input).map_err(|e| JsError::new(&e))
}

/// `normalizeDictionary`.
fn normalize_dictionary_inner(input: String) -> Result<String, String> {
    let out = port::normalize_dictionary(input)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "normalizeDictionary")]
pub fn normalize_dictionary(input: String) -> Result<String, JsError> {
    normalize_dictionary_inner(input).map_err(|e| JsError::new(&e))
}

/// `buildVisNode`.
fn build_vis_node_inner(input: String) -> Result<String, String> {
    let out = port::build_vis_node(input)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "buildVisNode")]
pub fn build_vis_node(input: String) -> Result<String, JsError> {
    build_vis_node_inner(input).map_err(|e| JsError::new(&e))
}

/// `buildVisEdge`.
fn build_vis_edge_inner(input: String, index: f64) -> Result<String, String> {
    let out = port::build_vis_edge(input, index)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "buildVisEdge")]
pub fn build_vis_edge(input: String, index: f64) -> Result<String, JsError> {
    build_vis_edge_inner(input, index).map_err(|e| JsError::new(&e))
}
