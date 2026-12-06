#![forbid(unsafe_code)]

/// Port of `characterize` (`index.ts:3`).
pub fn characterize(input: String) -> Result<String, String> {
    krds_web_product::core::characterize_lint(&input)
}

#[cfg(test)]
mod tests {
    #[test]
    fn primary_suggestion_keeps_nested_commas() {
        assert_eq!(
            super::characterize(
                "{\"fn\":\"pickPrimarySuggestion\",\"args\":[\"→ 신청자(시민, 신청) / 담당자\"]}"
                    .into()
            ),
            Ok("\"신청자(시민, 신청)\"".into())
        );
    }
}
