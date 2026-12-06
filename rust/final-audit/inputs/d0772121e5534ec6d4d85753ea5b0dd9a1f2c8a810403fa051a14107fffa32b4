//! Temporary proof of complete native serializer-error processes.
#![forbid(unsafe_code)]
#[path = "../../../reference/native-owl-json.rs"]
mod process;

pub fn export_owl_errors(input: serde_json::Value) -> Result<serde_json::Value, String> {
    let support = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    process::execute_with_binary(&input, &support.join("target/release/krds-native-support"))
}

#[cfg(test)]
mod tests {
    #[test]
    fn source_serializer_error_contexts_and_files_match_exactly() {
        let records = include_str!("../cases.jsonl");
        assert_eq!(records.lines().count(), 8);
        for line in records.lines() {
            let record: serde_json::Value = serde_json::from_str(line).unwrap();
            let actual = super::export_owl_errors(record["args"][0].clone()).unwrap();
            assert_eq!(
                actual.to_string(),
                record["ok"].to_string(),
                "{}",
                record["args"][0]["id"]
            );
        }
    }
}
