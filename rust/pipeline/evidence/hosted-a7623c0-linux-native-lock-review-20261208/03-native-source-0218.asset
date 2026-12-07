//! Immutable original bodies exercise JSON parsing, ignored-field disposal,
//! duplicate replacement and every consumed validation field on a small stack.
use krds_generation_core::port::{
    ApiEngine, Config, Platform, Prepared, RateLimiter, native_scenario,
};
use serde_json::{Value, json};

#[test]
fn deep_ignored_and_malformed_json_uses_a_bounded_worker_stack() {
    std::thread::Builder::new()
        .stack_size(256 * 1024)
        .spawn(|| {
            let nested = format!("{}null{}", "[".repeat(32_768), "]".repeat(32_768));
            for platform in [Platform::Native, Platform::Vercel, Platform::Cloudflare] {
                let mut config = Config::from_env(platform);
                config.api_key = "recording-only".into();
                for body in [format!("{{\"padding\":{nested}}}"), format!("{{\"padding\":{nested},\"padding\":2}}"), format!("{{\"padding\":{nested},}}"), format!("{{\"padding\":{nested}")] {
                    let result = krds_generation_core::port::prepare(
                        &config, &json!({"method":"POST", "path":"/api/generate", "headers":{"origin":"http://localhost:8300"}, "body":body}),
                        &mut RateLimiter::default(), 0.0, None,
                    );
                    let Prepared::Answer(answer) = result else { panic!("original rejects this input before generation") };
                    assert_eq!(answer.status, 400);
                }
            }
        })
        .expect("test worker")
        .join()
        .expect("deep JSON must not overflow or panic");
}

#[tokio::test]
async fn all_original_deep_json_responses_and_effects_match() {
    let records = include_str!("../../deep-json-rs/cases.jsonl");
    let mut compared = 0;
    for (index, line) in records.lines().enumerate() {
        let record: Value = serde_json::from_str(line).expect("original record codec");
        let Some(expected) = record.get("ok") else {
            continue;
        };
        let wrapper = &record["args"][0];
        let input = wrapper["input"].clone();
        let result = match wrapper["platform"].as_str().expect("original platform") {
            "native" => native_scenario(input).await,
            "vercel" => ApiEngine::scenario(Platform::Vercel, input).await,
            "cloudflare" => ApiEngine::scenario(Platform::Cloudflare, input).await,
            _ => panic!("recorded platform"),
        };
        let actual = result.expect("original success");
        assert_eq!(
            domain_core::port::json_stringify(&actual, false).expect("Rust JSON"),
            domain_core::port::json_stringify(expected, false).expect("original JSON"),
            "original deep JSON case {index}"
        );
        compared += 1;
    }
    assert_eq!(compared, 78, "all three platform recordings must run");
}
