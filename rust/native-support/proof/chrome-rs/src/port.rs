//! Temporary proof bindings; real headed Chrome is verified separately.

#![forbid(unsafe_code)]

/// Port of `validateChrome` (`api-chrome.js:2`).
pub fn validate_chrome(input: serde_json::Value) -> Result<serde_json::Value, String> {
    Ok(native_support::port::validate_chrome(&input))
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_original_check_and_failure_order_matches() {
        let records = include_str!("../cases.jsonl");
        assert!(!records.is_empty());
        for (index, line) in records.lines().enumerate() {
            let record: serde_json::Value = serde_json::from_str(line).unwrap();
            let actual = super::validate_chrome(record["args"][0].clone()).unwrap();
            assert_eq!(actual.to_string(), record["ok"].to_string(), "case {index}");
        }
    }
}
