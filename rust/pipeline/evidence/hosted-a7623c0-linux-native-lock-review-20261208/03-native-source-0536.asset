//! Original offline bundle verification through the characterization facade.
#![forbid(unsafe_code)]
pub fn characterize(input: String) -> Result<String, String> {
    krds_product_tooling::core::characterize("offline", &input)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn korean_classification_and_duplicate_missing_files() {
        let result = characterize(
            r#"{"fn":"computeBundleClassificationViolations","args":[[],["기관😀","기관😀"],[]]}"#
                .into(),
        )
        .unwrap();
        let value: serde_json::Value = serde_json::from_str(&result).unwrap();
        assert_eq!(value.as_array().unwrap().len(), 2);
        assert_eq!(
            value[0],
            "배포 산출물 분류: releaseFiles에 선언된 파일이 실제로 없음 — \"기관😀\""
        );
    }
}
