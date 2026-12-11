//! Temporary proof bindings call the native Rust implementations directly.
#![forbid(unsafe_code)]
pub async fn scenario(input: serde_json::Value) -> Result<serde_json::Value, String> {
    krds_tools_core::scenario(input)
}
#[cfg(test)]
mod tests {
    #[test]
    fn original_errors_are_returned() {
        assert!(krds_tools_core::scenario(serde_json::Value::Null).is_err());
    }
}
