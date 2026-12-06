use domain::tool::utc_date_from_millis;
use serde_json::Value;

#[test]
fn utc_prefixes_match_original_date_expression_at_boundaries() {
    let cases: Value = serde_json::from_str(include_str!(
        "../../domain-reference/extract/date-fixtures.json"
    ))
    .expect("original date expression fixtures");
    for case in cases.as_array().expect("date cases") {
        let ms = domain_core::js::as_number(&case["ms"]).expect("recorded number");
        let actual = utc_date_from_millis(ms);
        if let Some(expected) = case.get("ok") {
            assert_eq!(
                actual,
                Ok(expected.as_str().expect("original UTC prefix").to_owned()),
                "{ms}"
            );
        } else {
            assert_eq!(
                actual,
                Err(case["error"]
                    .as_str()
                    .expect("original date error")
                    .to_owned()),
                "{ms}"
            );
        }
    }
}
