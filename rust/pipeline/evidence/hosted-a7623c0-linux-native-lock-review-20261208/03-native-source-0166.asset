use domain_core::port;
use serde_json::{Value, json};
#[test]
fn original_json_output_keeps_surrogate_keys_values_number_and_reserved_data() {
    let cases: Vec<Value> = serde_json::from_str(include_str!("../fixtures/json-boundaries.json"))
        .unwrap_or_else(|e| panic!("original JSON fixtures: {e}"));
    assert_eq!(cases.len(), 12);
    for case in cases {
        let input = case["input"].as_str().unwrap_or_default();
        let result = port::validate_rule_pack(json!(input));
        assert!(result.is_ok(), "input {input}: {result:?}");
        if let Ok(result) = result {
            assert_eq!(
                port::json_stringify(&result, false),
                Ok(case["outputJson"].as_str().unwrap_or_default().into()),
                "input {input}"
            );
        }
    }
}
