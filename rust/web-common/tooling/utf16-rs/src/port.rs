//! Lossless UTF16 characterization delegates to the production common library.

#![forbid(unsafe_code)]

/// Port of `utf16Api` (`utf16.ts:3`).
pub fn utf16_api(input: String) -> Result<String, String> {
    krds_web_common::functional::utf16_api(input).map_err(|value| {
        let name = js_sys::Reflect::get(&value, &"name".into())
            .ok()
            .and_then(|value| value.as_string())
            .unwrap_or_else(|| "Error".into());
        let message = js_sys::Reflect::get(&value, &"message".into())
            .ok()
            .and_then(|value| value.as_string())
            .unwrap_or_default();
        format!("{name}: {message}")
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn host_prefix_keeps_emoji_and_suffix_boundaries() {
        let base = krds_web_common::functional::BasePath {
            root: "/한국😀".into(),
        };
        assert_eq!(base.relative("/한국😀/a?q=한#😀"), "/a?q=한#😀");
        assert_eq!(base.relative("/한국😀-other/a"), "/한국😀-other/a");
    }
}
