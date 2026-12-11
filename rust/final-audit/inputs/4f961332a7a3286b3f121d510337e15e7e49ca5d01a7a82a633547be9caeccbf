//! Replays actual unchanged Python process recordings through the native executable.
#[path = "../reference/native-owl-json.rs"]
mod process;

#[test]
fn python_json_acceptance_unicode_numbers_deep_values_errors_and_partial_writes() {
    let records = include_str!("../reference/owl-json-processes.jsonl");
    assert_eq!(records.lines().count(), 350);
    for (index, line) in records.lines().enumerate() {
        let record: serde_json::Value = serde_json::from_str(line).unwrap();
        let actual = process::execute_with_binary(
            &record["args"][0],
            std::path::Path::new(env!("CARGO_BIN_EXE_krds-native-support")),
        )
        .unwrap();
        assert_eq!(
            actual.to_string(),
            record["ok"].to_string(),
            "case {index}: {}",
            record["args"][0]["id"]
        );
    }
}
