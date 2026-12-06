use serde_json::json;

#[test]
fn original_ci_replays_in_native_rust_as_exact_ordered_json_and_errors() {
    let records = include_str!("../../ci-reference/original-cases.jsonl");
    let mut count = 0;
    for (index, line) in records.lines().enumerate() {
        let case = krds_tools_core::json::parse(&json!(line)).expect("original JSON fixture");
        let actual = krds_ci_core::scenario(case["input"].clone());
        if case["ok"] == true {
            let actual = actual.unwrap_or_else(|error| panic!("case {index}: {error}"));
            let expected =
                domain::port::json_stringify(&case["value"], false).expect("recorded JSON value");
            let actual = domain::port::json_stringify(&actual, false).expect("native JSON value");
            assert_eq!(actual, expected, "case {index}");
        } else {
            assert_eq!(
                actual.err(),
                Some(format!(
                    "{}: {}",
                    case["name"].as_str().unwrap_or("Error"),
                    case["message"].as_str().unwrap_or("")
                )),
                "case {index}"
            );
        }
        count += 1;
    }
    assert_eq!(count, 67);
}
