pub use domain_core::port::{
    MAX_ENTRIES, MAX_FILE_SIZE_BYTES, VERSION, compound_term_exceptions, get_browser_dictionary,
    get_jargon_dictionary, is_plain_object, is_simple_replacement, is_valid_date, json_stringify,
    lint, lint_with_dictionary, pattern_rules, rulepack_schema, simple_replacement,
    validate_rule_pack,
};
use serde_json::{Value, json};

#[cfg(not(target_arch = "wasm32"))]
pub use crate::tool::native::run_tool;

/// Integration entrypoint for ordinary text and lint options. Dynamic JS error paths
/// are also available through `try_lint_text` or the lossless `lint` adapter.
pub fn lint_text(text: &str, options: Option<&Value>) -> Value {
    try_lint_text(text, options).unwrap_or_else(|error| json!({"$error":error}))
}
pub fn try_lint_text(text: &str, options: Option<&Value>) -> Result<Value, String> {
    domain_core::port::lint_text(text, options)
}

/// UTF-8 CLI/clipboard formatting. UTF-16 strings that cannot be represented by a
/// Rust String use the same replacement encoding as Node's stdout. `format_cli_value`
/// retains the original UTF-16 string for browser bindings, lone units included.
pub fn format_cli(result: &Value) -> String {
    try_format_cli(result).unwrap_or_else(|error| error)
}
pub fn try_format_cli(result: &Value) -> Result<String, String> {
    let value = format_cli_value(result)?;
    let text =
        domain_core::js::string_units(&value).ok_or("Error: formatter returned a non-string")?;
    Ok(String::from_utf16_lossy(&text))
}
pub fn format_cli_value(result: &Value) -> Result<Value, String> {
    domain_core::port::format_cli(result.clone())
}

/// Public rulepack validator; preserves structured validation errors and data.
pub fn validate_rulepack(input: &str) -> Value {
    validate_rule_pack(Value::String(input.to_owned()))
        .unwrap_or_else(|error| json!({"$error":error}))
}
pub fn validate_rulepack_value(input: &Value) -> Result<Value, String> {
    validate_rule_pack(input.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stable_adapters_are_native_and_preserve_result_shape() {
        let result = lint_text("😀귀하", None);
        assert_eq!(result["issues"][0]["col"], 3);
        assert_eq!(
            result
                .as_object()
                .map(|o| o.keys().map(String::as_str).collect::<Vec<_>>()),
            Some(vec!["issues", "summary", "score"])
        );
        assert!(format_cli(&result).contains("❌ [1:3]"));
        assert_eq!(
            validate_rulepack(r#"{"agencyName":"기관","version":1,"entries":[]}"#)["valid"],
            true
        );
    }
}
