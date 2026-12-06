use serde_json::Value;

pub fn lint_units(input: &[u16], options: Option<&Value>) -> Result<Value, String> {
    domain::port::lint(
        crate::text::value(input),
        options
            .cloned()
            .unwrap_or_else(|| serde_json::json!({"$undefined":true})),
    )
}
pub fn format_units(result: &Value) -> Result<Vec<u16>, String> {
    let value = domain::port::format_cli_value(result)?;
    crate::text::from_value(&value).ok_or_else(|| "Error: formatter returned a non-string".into())
}
pub fn validate_units(input: &[u16]) -> Value {
    domain::port::validate_rulepack_value(&crate::text::value(input))
        .unwrap_or_else(|error| serde_json::json!({"$error":error}))
}
