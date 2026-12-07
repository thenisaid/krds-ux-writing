use krds_web_product::text;
use serde_json::Value;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

#[cfg(target_arch = "wasm32")]
wasm_bindgen_test_configure!(run_in_browser);

#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
#[cfg_attr(not(target_arch = "wasm32"), test)]
fn json_coercion_matches_native_ecmascript_and_propagates_nested_array_errors() {
    let fixture: Value = serde_json::from_str(include_str!(
        "../../verification/product-final/evidence/coercion-reference.json"
    ))
    .unwrap();
    for row in fixture["rows"].as_array().unwrap() {
        #[cfg(not(target_arch = "wasm32"))]
        let input = row["value"].clone();
        #[cfg(target_arch = "wasm32")]
        let input = row["raw"].as_str().map_or_else(
            || row["value"].clone(),
            |raw| krds_web_product::dom::parse_json(raw).unwrap(),
        );
        for hint in ["concat", "stringHint"] {
            match text::try_string(&input) {
                Ok(units) => assert_eq!(
                    serde_json::to_value(units).unwrap(),
                    row[hint]["units"],
                    "raw input {}, hint {hint}",
                    row["raw"]
                ),
                Err(error) => {
                    assert_eq!(error.name(), row[hint]["error"]["name"].as_str().unwrap());
                    assert_eq!(
                        error.to_string(),
                        row[hint]["error"]["message"].as_str().unwrap(),
                        "raw input {}, hint {hint}",
                        row["raw"]
                    );
                }
            }
        }
    }
}
