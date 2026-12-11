//! Cloudflare handler port, using the shared Rust API engine.
#![forbid(unsafe_code)]
pub async fn scenario(input: serde_json::Value) -> Result<serde_json::Value, String> {
    krds_generation_core::port::ApiEngine::scenario(
        krds_generation_core::port::Platform::Cloudflare,
        input,
    )
    .await
}
#[cfg(test)]
mod tests {
    #[tokio::test]
    async fn errors_are_returned() {
        assert!(super::scenario(serde_json::Value::Null).await.is_err());
    }
}
