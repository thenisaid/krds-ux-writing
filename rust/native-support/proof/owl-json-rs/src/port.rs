//! Temporary process proof; production dispatch executes native Rust computations.
#![forbid(unsafe_code)]
#[path = "../../../reference/native-owl-json.rs"]
mod process;

pub fn export_owl_json(input: serde_json::Value) -> Result<serde_json::Value, String> {
    let support = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    process::execute_with_binary(&input, &support.join("target/release/krds-native-support"))
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_unchanged_original_process_matches_all_bytes_and_files() {
        let records = include_str!("../cases.jsonl");
        assert_eq!(records.lines().count(), 350);
        for (index, line) in records.lines().enumerate() {
            let record: serde_json::Value = serde_json::from_str(line).unwrap();
            let actual = super::export_owl_json(record["args"][0].clone()).unwrap();
            assert_eq!(
                actual.to_string(),
                record["ok"].to_string(),
                "case {index}: {}",
                record["args"][0]["id"]
            );
        }
    }
}
