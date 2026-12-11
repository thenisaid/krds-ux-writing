#[test]
fn binding_free_native_library_replays_every_immutable_original_case() {
    let mut count = 0;
    for (index, line) in include_str!("../../quality-rs/cases.jsonl")
        .lines()
        .enumerate()
    {
        let record: serde_json::Value =
            serde_json::from_str(line).expect("immutable original record");
        let actual = krds_quality_core::scenario(record["args"][0].clone())
            .unwrap_or_else(|error| panic!("case {index}: {error}"));
        assert_eq!(
            serde_json::to_string(&actual).unwrap(),
            serde_json::to_string(&record["ok"]).unwrap(),
            "case {index}"
        );
        count += 1;
    }
    assert_eq!(count, 286);
}
