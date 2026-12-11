use domain::tool;
use domain_core::js;
use serde_json::Value;

#[test]
fn recorded_pure_extractor_calls_match_with_order_and_exact_errors() {
    let pinned: Value = serde_json::from_str(include_str!("../tooling/extract-rs/pinned.json"))
        .expect("pinned clock fixture");
    let date = tool::utc_date_from_millis(pinned["now_ms"].as_f64().expect("recorded clock"))
        .expect("valid UTC date");
    let mut count = 0;
    for (index, line) in include_str!("../tooling/extract-rs/cases.jsonl")
        .lines()
        .enumerate()
    {
        let case: Value = serde_json::from_str(line).expect("untouched original recording");
        let arg = case["args"]
            .as_array()
            .and_then(|a| a.first())
            .cloned()
            .unwrap_or_else(js::undefined);
        let actual = match case["fn"].as_str() {
            Some("parse") => tool::parse(arg),
            Some("mergeEntries") => tool::merge_entries(arg),
            Some("buildOutput") => tool::build_output(arg, &date),
            Some("buildBrowserBundle") => tool::build_browser_bundle(arg),
            Some("runExtractCase") => continue,
            _ => panic!("unexpected source export"),
        };
        match actual {
            Ok(actual) => assert_eq!(
                actual.to_string(),
                case["ok"].to_string(),
                "case {index} {}",
                case["fn"]
            ),
            Err(error) => assert_eq!(
                error.split_once(": ").map_or(error.as_str(), |(_, m)| m),
                case["error"].as_str().expect("original exception"),
                "case {index} {}",
                case["fn"]
            ),
        }
        count += 1;
    }
    assert!(
        count > 150,
        "proof must contain real non-empty original behavior"
    );
    eprintln!("{count} pure extractor original calls match");
}
