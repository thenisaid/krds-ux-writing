//! Authored CI behavior without a source-language interpreter.
#![deny(unsafe_code)]
mod comment;
mod manual;
pub mod native;
pub mod ops;
mod ops_bytes;
mod run;
mod shell_bytes;
pub mod workflow;

use base64::Engine;
use domain_core::port::values::{is_nullish, property, string_units, truthy};
use serde_json::{Value, json};

fn text(value: &Value) -> String {
    String::from_utf16_lossy(&string_units(value).unwrap_or_default())
}
fn get(value: &Value, name: &str) -> Value {
    property(value, name)
}
fn or(value: Value, fallback: Value) -> Value {
    if truthy(&value) { value } else { fallback }
}
fn trim_units(value: &Value) -> Result<Vec<u16>, String> {
    let units = string_units(value)?;
    let first = units
        .iter()
        .position(|u| !domain_core::port::values::is_js_space(*u))
        .unwrap_or(units.len());
    let last = units
        .iter()
        .rposition(|u| !domain_core::port::values::is_js_space(*u))
        .map_or(first, |i| i + 1);
    Ok(units[first..last].to_vec())
}
fn trim(value: &Value) -> Result<String, String> {
    Ok(String::from_utf16_lossy(&trim_units(value)?))
}
fn read(value: &Value) -> Result<String, String> {
    if let Some(units) = domain_core::js::string_units(value) {
        return Ok(String::from_utf16_lossy(&units));
    }
    let encoded = get(value, "$bytes");
    let encoded = encoded
        .as_str()
        .ok_or("TypeError: fixture bytes must be a string")?;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .map_err(|e| e.to_string())?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}
fn checked_get(value: &Value, name: &str) -> Result<Value, String> {
    if is_nullish(value) {
        return Err(format!(
            "TypeError: Cannot read properties of {} (reading '{name}')",
            if value.is_null() { "null" } else { "undefined" }
        ));
    }
    Ok(get(value, name))
}
fn output(stdout: String, stderr: String, code: i32, writes: Value, effects: Value) -> Value {
    json!({"stdout":stdout,"stderr":stderr,"code":code,"writes":writes,"effects":effects})
}

pub fn scenario(input: Value) -> Result<Value, String> {
    if !input.is_object() || domain_core::port::values::is_wire_primitive(&input) {
        return Err("TypeError: CI scenario input must be an object".into());
    }
    match get(&input, "tool").as_str() {
        Some("comment") => comment::scenario(&input),
        Some("manual") => manual::scenario(&input),
        Some("run") => run::scenario(&input),
        _ => Err("TypeError: unknown CI tool".into()),
    }
}

pub use native::{run_tool, run_tool_bytes};
