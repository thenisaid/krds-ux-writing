#![forbid(unsafe_code)]

/// Port of `characterize` (`index.ts:3`).
pub fn characterize(input: String) -> Result<String, String> {
    krds_extension::core::characterize_popup(&input)
}

#[cfg(test)]
mod tests {
    #[test]
    fn escapes_before_marking() {
        assert_eq!(
            super::characterize("{\"fn\":\"highlight\",\"args\":[\"<😀>\",\"😀\"]}".into()),
            Ok("\"&lt;<mark>😀</mark>&gt;\"".into())
        );
    }
}
