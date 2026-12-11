//! Temporary proof adapter; runtime callers use the binding-free CI library.
#![forbid(unsafe_code)]
pub async fn scenario(input: serde_json::Value) -> Result<serde_json::Value, String> {
    krds_ci_core::ops::scenario(input)
}
#[cfg(test)]
mod tests {
    #[test]
    fn malformed_operation_preserves_the_error() {
        assert_eq!(
            krds_ci_core::ops::scenario(serde_json::Value::Null).err(),
            Some("TypeError: workflow operation input must be an object".into())
        );
    }
}
