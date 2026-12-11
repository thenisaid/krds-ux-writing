//! Original release manifest verification through the characterization facade.
#![forbid(unsafe_code)]
pub fn characterize(input: String) -> Result<String, String> {
    krds_product_tooling::core::characterize("release", &input)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ordered_forbidden_rules_and_path_boundary() {
        assert_eq!(
            characterize(
                r#"{"fn":"matchesForbidden","args":["기관😀/a",["기관😀/","기관"]]}"#.into()
            )
            .unwrap(),
            "\"기관😀/\""
        );
        assert_eq!(
            characterize(r#"{"fn":"matchesNpmAllowlist","args":["LICENSE.md",[]]}"#.into())
                .unwrap(),
            "false"
        );
    }
}
