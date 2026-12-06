//! Temporary proof API delegates to actual native Rust computation.

#![forbid(unsafe_code)]

/// Port of `scenario` (`index.ts:2`).
pub async fn scenario(input: serde_json::Value) -> Result<serde_json::Value, String> {
    krds_ci_core::scenario(input)
}

#[cfg(test)]
mod tests {
    #[test]
    fn malformed_ci_inputs_return_original_errors() {
        assert!(krds_ci_core::scenario(serde_json::Value::Null).is_err());
    }
}
