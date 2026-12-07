#![forbid(unsafe_code)]

/// Port of `characterize` (`index.ts:2`).
pub fn characterize(input: String) -> Result<String, String> {
    krds_desktop::characterize(&input)
}

#[cfg(test)]
mod tests {
    #[test]
    fn network_navigation_is_denied() {
        assert_eq!(super::characterize("{\"fn\":\"navigation\",\"url\":\"https://example.test/\",\"entry\":\"/index.html\"}".into()),Ok("false".into()));
    }
}
