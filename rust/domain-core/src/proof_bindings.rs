//! JS bindings for `api.js`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

use crate::{port, wire};

#[allow(unused_imports)]
use serde_json::Value;

/// `lint`.
fn lint_inner(text: String, options: String) -> Result<String, String> {
    let text = crate::js::from_json(&text)?;
    let options = crate::js::from_json(&options)?;
    let out = port::lint(text, options)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "lint")]
pub fn lint(text: String, options: String) -> Result<String, JsError> {
    lint_inner(text, options).map_err(|e| JsError::new(&e))
}

/// `formatCLI`.
fn format_cli_inner(result: String) -> Result<String, String> {
    let result = crate::js::from_json(&result)?;
    let out = port::format_cli(result)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "formatCLI")]
pub fn format_cli(result: String) -> Result<String, JsError> {
    format_cli_inner(result).map_err(|e| JsError::new(&e))
}

/// `isSimpleReplacement`.
fn is_simple_replacement_inner(alt: String) -> Result<String, String> {
    let alt = crate::js::from_json(&alt)?;
    let out = port::is_simple_replacement(alt)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "isSimpleReplacement")]
pub fn is_simple_replacement(alt: String) -> Result<String, JsError> {
    is_simple_replacement_inner(alt).map_err(|e| JsError::new(&e))
}

/// `lintWithDictionary`.
fn lint_with_dictionary_inner(
    text: String,
    options: String,
    jargon_dict: String,
) -> Result<String, String> {
    let text = crate::js::from_json(&text)?;
    let options = crate::js::from_json(&options)?;
    let jargon_dict = crate::js::from_json(&jargon_dict)?;
    let out = port::lint_with_dictionary(text, options, jargon_dict)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "lintWithDictionary")]
pub fn lint_with_dictionary(
    text: String,
    options: String,
    jargon_dict: String,
) -> Result<String, JsError> {
    lint_with_dictionary_inner(text, options, jargon_dict).map_err(|e| JsError::new(&e))
}

/// `validateRulePack`.
fn validate_rule_pack_inner(json_string: String) -> Result<String, String> {
    let json_string = crate::js::from_json(&json_string)?;
    let out = port::validate_rule_pack(json_string)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "validateRulePack")]
pub fn validate_rule_pack(json_string: String) -> Result<String, JsError> {
    validate_rule_pack_inner(json_string).map_err(|e| JsError::new(&e))
}

/// `isPlainObject`.
fn is_plain_object_inner(value: String) -> Result<String, String> {
    let value = crate::js::from_json(&value)?;
    let out = port::is_plain_object(value)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "isPlainObject")]
pub fn is_plain_object(value: String) -> Result<String, JsError> {
    is_plain_object_inner(value).map_err(|e| JsError::new(&e))
}

/// `getJargonDictionary`.
fn get_jargon_dictionary_inner() -> Result<String, String> {
    let out = port::get_jargon_dictionary()?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "getJargonDictionary")]
pub fn get_jargon_dictionary() -> Result<String, JsError> {
    get_jargon_dictionary_inner().map_err(|e| JsError::new(&e))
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

static S_LINT_0: wire::Schema = wire::Schema::Dyn;
static S_LINT_1: wire::Schema = wire::Schema::Dyn;
static S_LINT_OUT: wire::Schema = wire::Schema::Dyn;

/// `lint` over the binary wire.
#[wasm_bindgen(js_name = "lintWire")]
pub fn lint_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let text: serde_json::Value = wire::read_value(r, &S_LINT_0)?;
        let options: serde_json::Value = wire::read_value(r, &S_LINT_1)?;
        let out = &port::lint(text, options)?;
        wire::write_value(w, out, &S_LINT_OUT)?;
        Ok(())
    })
}

static S_FORMAT_CLI_0: wire::Schema = wire::Schema::Dyn;
static S_FORMAT_CLI_OUT: wire::Schema = wire::Schema::Dyn;

/// `formatCLI` over the binary wire.
#[wasm_bindgen(js_name = "formatCLIWire")]
pub fn format_cli_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let result: serde_json::Value = wire::read_value(r, &S_FORMAT_CLI_0)?;
        let out = &port::format_cli(result)?;
        wire::write_value(w, out, &S_FORMAT_CLI_OUT)?;
        Ok(())
    })
}

static S_IS_SIMPLE_REPLACEMENT_0: wire::Schema = wire::Schema::Dyn;
static S_IS_SIMPLE_REPLACEMENT_OUT: wire::Schema = wire::Schema::Dyn;

/// `isSimpleReplacement` over the binary wire.
#[wasm_bindgen(js_name = "isSimpleReplacementWire")]
pub fn is_simple_replacement_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let alt: serde_json::Value = wire::read_value(r, &S_IS_SIMPLE_REPLACEMENT_0)?;
        let out = &port::is_simple_replacement(alt)?;
        wire::write_value(w, out, &S_IS_SIMPLE_REPLACEMENT_OUT)?;
        Ok(())
    })
}

static S_LINT_WITH_DICTIONARY_0: wire::Schema = wire::Schema::Dyn;
static S_LINT_WITH_DICTIONARY_1: wire::Schema = wire::Schema::Dyn;
static S_LINT_WITH_DICTIONARY_2: wire::Schema = wire::Schema::Dyn;
static S_LINT_WITH_DICTIONARY_OUT: wire::Schema = wire::Schema::Dyn;

/// `lintWithDictionary` over the binary wire.
#[wasm_bindgen(js_name = "lintWithDictionaryWire")]
pub fn lint_with_dictionary_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let text: serde_json::Value = wire::read_value(r, &S_LINT_WITH_DICTIONARY_0)?;
        let options: serde_json::Value = wire::read_value(r, &S_LINT_WITH_DICTIONARY_1)?;
        let jargon_dict: serde_json::Value = wire::read_value(r, &S_LINT_WITH_DICTIONARY_2)?;
        let out = &port::lint_with_dictionary(text, options, jargon_dict)?;
        wire::write_value(w, out, &S_LINT_WITH_DICTIONARY_OUT)?;
        Ok(())
    })
}

static S_VALIDATE_RULE_PACK_0: wire::Schema = wire::Schema::Dyn;
static S_VALIDATE_RULE_PACK_OUT: wire::Schema = wire::Schema::Dyn;

/// `validateRulePack` over the binary wire.
#[wasm_bindgen(js_name = "validateRulePackWire")]
pub fn validate_rule_pack_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let json_string: serde_json::Value = wire::read_value(r, &S_VALIDATE_RULE_PACK_0)?;
        let out = &port::validate_rule_pack(json_string)?;
        wire::write_value(w, out, &S_VALIDATE_RULE_PACK_OUT)?;
        Ok(())
    })
}

static S_IS_PLAIN_OBJECT_0: wire::Schema = wire::Schema::Dyn;
static S_IS_PLAIN_OBJECT_OUT: wire::Schema = wire::Schema::Dyn;

/// `isPlainObject` over the binary wire.
#[wasm_bindgen(js_name = "isPlainObjectWire")]
pub fn is_plain_object_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let value: serde_json::Value = wire::read_value(r, &S_IS_PLAIN_OBJECT_0)?;
        let out = &port::is_plain_object(value)?;
        wire::write_value(w, out, &S_IS_PLAIN_OBJECT_OUT)?;
        Ok(())
    })
}

static S_GET_JARGON_DICTIONARY_OUT: wire::Schema = wire::Schema::Dyn;

/// `getJargonDictionary` over the binary wire.
#[wasm_bindgen(js_name = "getJargonDictionaryWire")]
pub fn get_jargon_dictionary_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |_r, w| {
        let out = &port::get_jargon_dictionary()?;
        wire::write_value(w, out, &S_GET_JARGON_DICTIONARY_OUT)?;
        Ok(())
    })
}
