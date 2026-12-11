//! Temporary proof bindings; production callers use native_support directly.

#![forbid(unsafe_code)]

/// Port of `exportOwl` (`api-owl.js:2`).
pub fn export_owl(input: serde_json::Value) -> Result<serde_json::Value, String> {
    Ok(native_support::port::export_owl(&input))
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_original_record_matches_xml_json_error_text_and_order() {
        let records = include_str!("../cases.jsonl");
        assert!(!records.is_empty());
        for (index, line) in records.lines().enumerate() {
            let record: serde_json::Value = serde_json::from_str(line).unwrap();
            let actual = super::export_owl(record["args"][0].clone()).unwrap();
            assert_eq!(actual.to_string(), record["ok"].to_string(), "case {index}");
        }
    }
}
