use serde_json::Value;

// The recorder escapes literal objects with reserved transport keys. This
// reverses that transport operation without changing any product value.
fn recorded_value(value: Value) -> Value {
    match value {
        Value::Object(mut fields) if fields.len() == 1 && fields.contains_key("$object") => {
            recorded_value(fields.remove("$object").unwrap_or(Value::Null))
        }
        Value::Object(fields) => Value::Object(
            fields
                .into_iter()
                .map(|(key, value)| (key, recorded_value(value)))
                .collect(),
        ),
        Value::Array(items) => Value::Array(items.into_iter().map(recorded_value).collect()),
        other => other,
    }
}

fn assert_value(actual: &Value, expected: &Value, context: &str) {
    match (actual, expected) {
        (Value::Object(actual), Value::Object(expected)) => {
            assert_eq!(
                actual.keys().collect::<Vec<_>>(),
                expected.keys().collect::<Vec<_>>(),
                "{context}: object key order"
            );
            for (key, expected) in expected {
                assert_value(&actual[key], expected, &format!("{context}.{key}"));
            }
        }
        (Value::Array(actual), Value::Array(expected)) => {
            assert_eq!(actual.len(), expected.len(), "{context}: array length");
            for (index, (actual, expected)) in actual.iter().zip(expected).enumerate() {
                assert_value(actual, expected, &format!("{context}[{index}]"));
            }
        }
        (Value::Number(actual), Value::Number(expected)) => {
            assert_eq!(
                actual.as_f64().map(domain_core::js::number_to_string),
                expected.as_f64().map(domain_core::js::number_to_string),
                "{context}: ECMAScript number value"
            );
        }
        _ => assert_eq!(actual, expected, "{context}"),
    }
}

#[test]
fn replay_original_tools_in_native_rust_including_exact_errors_and_order() {
    let mut count = 0;
    for (index, line) in include_str!("../../tools-rs/cases.jsonl")
        .lines()
        .enumerate()
    {
        let case: Value = serde_json::from_str(line).expect("valid committed recording");
        let input = recorded_value(case["args"][0].clone());
        let actual = krds_tools_core::scenario(input.clone());
        if let Some(message) = case.get("error").and_then(Value::as_str) {
            let class =
                if input.get("fn").and_then(Value::as_str) == Some("findCategory3TableRange") {
                    "Error"
                } else {
                    "TypeError"
                };
            assert_eq!(actual, Err(format!("{class}: {message}")), "case {index}");
        } else {
            let actual = actual.unwrap_or_else(|error| panic!("case {index}: {error}"));
            assert_value(
                &actual,
                &recorded_value(case["ok"].clone()),
                &format!("case {index}"),
            );
        }
        count += 1;
    }
    assert_eq!(count, 114);
}
