//! Original copy script; final packaging uses the native WASM assembler.
#![forbid(unsafe_code)]
pub fn characterize(input: String) -> Result<String, String> {
    krds_product_tooling::core::characterize("build", &input)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_source_keeps_prior_copies_and_exact_error() {
        let result =
            characterize(r#"{"root":"/기관😀","missing":["jargon-dictionary.js"]}"#.into())
                .unwrap();
        let value: serde_json::Value = serde_json::from_str(&result).unwrap();
        assert_eq!(value["operations"].as_array().unwrap().len(), 2);
        assert_eq!(
            value["stdout"],
            "copied krds-lint.js -> offline-app/dist/krds-lint.js\n"
        );
        assert_eq!(
            value["error"],
            "Error: ENOENT: no such file or directory, copyfile '/기관😀/jargon-dictionary.js' -> '/기관😀/offline-app/dist/jargon-dictionary.js'"
        );
    }
}
