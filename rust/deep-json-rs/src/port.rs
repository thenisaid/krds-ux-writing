//! Verification facade for deep request bodies through each production Rust engine.
#![forbid(unsafe_code)]

use krds_generation_core::port::{ApiEngine, Platform, native_scenario};
use serde_json::Value;

pub async fn deep_scenario(value: Value) -> Result<Value, String> {
    if !value.is_object() || crate::js::is_undefined(&value) {
        return Err("TypeError: deep scenario must be an object".into());
    }
    let input = value
        .get("input")
        .cloned()
        .unwrap_or_else(crate::js::undefined);
    match value.get("platform").and_then(Value::as_str) {
        Some("native") => native_scenario(input).await,
        Some("vercel") => ApiEngine::scenario(Platform::Vercel, input).await,
        Some("cloudflare") => ApiEngine::scenario(Platform::Cloudflare, input).await,
        _ => Err("TypeError: unknown deep scenario platform".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn wrapper_errors_keep_the_original_messages() {
        assert_eq!(
            deep_scenario(Value::Null).await.unwrap_err(),
            "TypeError: deep scenario must be an object"
        );
        assert_eq!(
            deep_scenario(serde_json::json!({"platform":"unknown"}))
                .await
                .unwrap_err(),
            "TypeError: unknown deep scenario platform"
        );
    }
}
