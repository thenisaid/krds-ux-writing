//! Temporary proof API delegates to the same native Rust workflow engine.
#![forbid(unsafe_code)]
pub async fn scenario(input: serde_json::Value) -> Result<serde_json::Value, String> {
    krds_ci_core::workflow::scenario(input)
}

#[cfg(test)]
mod tests {
    #[test]
    fn unknown_workflow_fails_before_running_a_process() {
        assert!(krds_ci_core::workflow::scenario(serde_json::json!({"tool":"unknown"})).is_err());
    }
}
