//! Scaffold proof adapter; production calls the binding-free quality library.
#![forbid(unsafe_code)]

pub fn scenario(input: serde_json::Value) -> Result<serde_json::Value, String> {
    krds_quality_core::scenario(input)
}

#[cfg(test)]
mod tests {
    #[test]
    fn successful_korean_content_and_missing_file_are_distinct() {
        assert_eq!(
            super::scenario(serde_json::json!({"content":"# 한국어😀\n"})).unwrap()["code"],
            0
        );
        assert_eq!(
            super::scenario(serde_json::json!({"kind":"missing"})).unwrap()["code"],
            1
        );
    }
}
