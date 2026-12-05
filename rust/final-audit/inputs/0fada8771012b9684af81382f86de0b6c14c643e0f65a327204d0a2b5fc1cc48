#![forbid(unsafe_code)]

pub fn characterize(input: String) -> Result<String, String> {
    krds_web_product::core::characterize_generator(&input)
}

#[cfg(test)]
mod tests {
    #[test]
    fn extracts_korean_review() {
        assert_eq!(
            super::characterize(
                "{\"fn\":\"extractReviewText\",\"args\":[\"🚫 귀하\\n✅ 개선: 신청자😀\"]}".into()
            ),
            Ok("\"신청자😀\"".into())
        );
    }
}
