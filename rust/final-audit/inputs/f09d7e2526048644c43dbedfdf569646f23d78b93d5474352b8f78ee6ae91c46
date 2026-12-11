//! These immutable original records replay directly against the production
//! library, including values that ordinary serde_json cannot represent.
use krds_generation_core::port::{ApiEngine, Platform, native_scenario_at};
use serde_json::Value;

fn records(text: &str) -> Vec<Value> {
    // The record codec already encodes lone strings and non-finite numbers as
    // transport objects. Parse the codec without reinterpreting those objects.
    text.lines()
        .map(|line| serde_json::from_str(line).expect("record codec"))
        .collect()
}

async fn replay(text: &str, platform: Option<Platform>) {
    for (index, case) in records(text).into_iter().enumerate() {
        let input = case["args"][0].clone();
        let actual = match platform {
            None => {
                native_scenario_at(
                    input,
                    std::path::Path::new(
                        include_str!("../../characterization/source-root.txt").trim(),
                    ),
                )
                .await
            }
            Some(platform) => ApiEngine::scenario(platform, input).await,
        };
        if let Some(expected) = case.get("ok") {
            assert_eq!(
                domain_core::port::json_stringify(&actual.expect("original success"), false)
                    .expect("native JSON"),
                domain_core::port::json_stringify(expected, false).expect("original JSON"),
                "original record {index}"
            );
        } else {
            let error = actual.expect_err("original error");
            let expected = case["error"].as_str().expect("original error message");
            assert_eq!(
                error
                    .split_once(": ")
                    .map_or(error.as_str(), |(_, text)| text),
                expected,
                "original error record {index}"
            );
        }
    }
}

#[tokio::test]
async fn all_native_records_keep_utf16_numbers_order_and_errors() {
    replay(include_str!("../../server-rs/cases.jsonl"), None).await;
}
#[tokio::test]
async fn all_vercel_records_keep_utf16_numbers_order_and_errors() {
    replay(
        include_str!("../../api-rs/cases.jsonl"),
        Some(Platform::Vercel),
    )
    .await;
}
#[tokio::test]
async fn all_cloudflare_records_keep_utf16_numbers_order_and_errors() {
    replay(
        include_str!("../../functions-rs/cases.jsonl"),
        Some(Platform::Cloudflare),
    )
    .await;
}

#[test]
fn live_workerd_transport_consumes_exactly_one_bom() {
    use krds_generation_core::port::{Config, Prepared, RateLimiter, prepare};
    use serde_json::json;
    let mut config = Config::from_env(Platform::Cloudflare);
    config.api_key = "recording-only".into();
    let body =
        json!({"agencyName":"서울😀시","agencyType":"공공기관","samples":["안내"]}).to_string();
    let description = |body: String, count: u64| json!({"body":body,"bodyDecoded":true,"jsonBomCount":count,"headers":{"origin":"http://localhost:8300"}});
    let accepted = prepare(
        &config,
        &description(body.clone(), 1),
        &mut RateLimiter::default(),
        0.0,
        None,
    );
    assert!(
        matches!(accepted, Prepared::Generate(_)),
        "single BOM already consumed by workerd Request.text"
    );
    let rejected = prepare(
        &config,
        &description(format!("\u{feff}{body}"), 1),
        &mut RateLimiter::default(),
        0.0,
        None,
    );
    assert!(
        matches!(rejected,Prepared::Answer(answer) if answer.status==400 && answer.body=="{\"error\":\"요청 형식이 올바르지 않습니다.\"}"),
        "a second BOM remains invalid JSON in workerd"
    );
    let node = prepare(
        &config,
        &description(format!("\u{feff}{body}"), 2),
        &mut RateLimiter::default(),
        0.0,
        None,
    );
    assert!(
        matches!(node, Prepared::Generate(_)),
        "Node Request.json has a separate two-BOM contract"
    );
}
