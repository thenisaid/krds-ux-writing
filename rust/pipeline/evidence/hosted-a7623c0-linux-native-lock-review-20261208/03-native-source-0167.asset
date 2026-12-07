use domain_core::{js, port};
use serde_json::Value;

fn run_case(case: &Value) -> Result<Value, String> {
    let args = case["args"].as_array().cloned().unwrap_or_default();
    let arg = |index: usize| args.get(index).cloned().unwrap_or_else(js::undefined);
    match case["fn"].as_str() {
        Some("lint") => port::lint(arg(0), arg(1)),
        Some("formatCLI") => port::format_cli(arg(0)),
        Some("isSimpleReplacement") => port::is_simple_replacement(arg(0)),
        Some("lintWithDictionary") => port::lint_with_dictionary(arg(0), arg(1), arg(2)),
        Some("validateRulePack") => port::validate_rule_pack(arg(0)),
        Some("isPlainObject") => port::is_plain_object(arg(0)),
        Some("getJargonDictionary") => port::get_jargon_dictionary(),
        _ => Err("Unknown recorded export".to_owned()),
    }
}

#[test]
fn every_recorded_original_call_matches_with_order_and_error_message() {
    let mut failures = Vec::new();
    let mut count = 0;
    for (index, line) in include_str!("../cases.jsonl").lines().enumerate() {
        let case: Value = serde_json::from_str(line)
            .unwrap_or_else(|e| panic!("invalid untouched recording at {index}: {e}"));
        let start = std::time::Instant::now();
        let result = run_case(&case);
        if start.elapsed().as_secs() > 0 {
            eprintln!("case {index} {} took {:?}", case["fn"], start.elapsed());
        }
        count += 1;
        let matches = match (&result, case.get("ok"), case.get("error")) {
            (Ok(actual), Some(expected), _) => {
                // Value equality ignores key order, so compare the serialized objects.
                let actual_json = actual.to_string();
                let expected_json = expected.to_string();
                actual_json == expected_json
            }
            (Err(actual), _, Some(expected)) => {
                // The tool records the exception message; the port also retains its class.
                let message = actual.split_once(": ").map_or(actual.as_str(), |(_, m)| m);
                expected.as_str() == Some(message)
            }
            _ => false,
        };
        if !matches {
            failures.push(format!(
                "case {index} {}: expected {} got {:?}",
                case["fn"],
                case.get("ok")
                    .or_else(|| case.get("error"))
                    .unwrap_or(&Value::Null),
                result
            ));
        }
    }
    assert!(count > 1500, "recording must have real domain coverage");
    assert!(
        failures.is_empty(),
        "{} / {} mismatches:\n{}",
        failures.len(),
        count,
        failures
            .iter()
            .take(12)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}
