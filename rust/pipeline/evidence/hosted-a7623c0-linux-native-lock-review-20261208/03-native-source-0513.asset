#![forbid(unsafe_code)]

/// Port of `characterize` (`index.ts:3`).
pub fn characterize(input: String) -> Result<String, String> {
    krds_web_product::core::characterize_offline(&input)
}

#[cfg(test)]
mod tests {
    #[test]
    fn displays_no_issue_message() {
        let output = super::characterize(
            "{\"fn\":\"renderResult\",\"args\":[{\"score\":100,\"issues\":[]}]}".into(),
        );
        assert!(output.is_ok_and(|s| s.contains("발견된 이슈가 없습니다.")));
    }
}
