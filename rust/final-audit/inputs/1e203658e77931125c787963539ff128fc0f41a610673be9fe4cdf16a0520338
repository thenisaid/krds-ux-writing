//! Original ElementTree serializer exception contexts, including non-scalar Unicode.
#[path = "../reference/native-owl-json.rs"]
mod process;
#[test]
fn serializer_container_errors_match_full_original_process_and_unwritten_files() {
    let records = include_str!("../reference/owl-error-processes.jsonl");
    assert_eq!(records.lines().count(), 8);
    for line in records.lines() {
        let record: serde_json::Value = serde_json::from_str(line).unwrap();
        let actual = process::execute_with_binary(
            &record["args"][0],
            std::path::Path::new(env!("CARGO_BIN_EXE_krds-native-support")),
        )
        .unwrap();
        assert_eq!(
            actual.to_string(),
            record["ok"].to_string(),
            "{}",
            record["args"][0]["id"]
        );
    }
}
