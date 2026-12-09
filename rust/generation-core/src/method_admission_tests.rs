//! Supplemental method controls are separate from the immutable replay targets.
use crate::port::{ApiEngine, Platform};
use serde_json::{Value, json};

fn method_input(method: &str) -> Value {
    json!({"env":{"KV_REST_API_URL":"https://kv.mock.invalid",
                  "KV_REST_API_TOKEN":"recording-only"},
           "request":{"method":method,"body":"{}"}})
}

#[tokio::test]
async fn facade_get_head_body_admission_matches_node_construction() {
    for platform in [Platform::Vercel, Platform::Cloudflare] {
        for method in ["get", "gEt", "head", "HeAd"] {
            for body in [json!("{}"), json!(""), json!({}), Value::Null] {
                let mut input = method_input(method);
                input["request"]["body"] = body;
                assert_eq!(
                    ApiEngine::scenario(platform, input).await,
                    Err("TypeError: Request with GET/HEAD method cannot have body.".into()),
                    "Node rejects the attached body before dispatch: {method}"
                );
            }
        }
    }
}

#[tokio::test]
async fn facade_exact_uppercase_get_head_still_omit_the_body() {
    for platform in [Platform::Vercel, Platform::Cloudflare] {
        for method in ["GET", "HEAD"] {
            let actual = ApiEngine::scenario(platform, method_input(method))
                .await
                .expect("The original facade omits exact GET/HEAD bodies");
            let (status, body) = if platform == Platform::Vercel {
                (405, "{\"error\":\"허용되지 않는 메서드입니다.\"}")
            } else {
                (400, "{\"error\":\"요청 형식이 올바르지 않습니다.\"}")
            };
            assert_eq!(actual["responses"][0]["status"], status);
            assert_eq!(actual["responses"][0]["body"], body);
            assert_eq!(actual["effects"], json!([]));
        }
    }
}

#[tokio::test]
async fn vercel_dispatch_and_kv_effects_use_the_constructed_request_method() {
    for (canonical, spellings) in [
        ("POST", ["post", "PoST"]),
        ("OPTIONS", ["options", "oPtIoNs"]),
    ] {
        let expected = ApiEngine::scenario(Platform::Vercel, method_input(canonical))
            .await
            .expect("The canonical original request is accepted");
        assert_eq!(
            expected["responses"][0]["status"],
            if canonical == "POST" { 400 } else { 204 }
        );
        for method in spellings {
            let actual = ApiEngine::scenario(Platform::Vercel, method_input(method))
                .await
                .expect("Node canonicalizes the standard method");
            assert_eq!(actual, expected, "Identical constructed method: {method}");
        }
    }
}

#[tokio::test]
async fn cloudflare_facade_callback_selection_keeps_the_raw_options_spelling() {
    let uppercase = ApiEngine::scenario(Platform::Cloudflare, method_input("OPTIONS"))
        .await
        .expect("The original facade chooses the OPTIONS callback");
    assert_eq!(uppercase["responses"][0]["status"], 204);
    for method in ["options", "oPtIoNs"] {
        let actual = ApiEngine::scenario(Platform::Cloudflare, method_input(method))
            .await
            .expect("The original facade chooses the POST callback for this spelling");
        assert_eq!(actual["responses"][0]["status"], 400);
        assert_eq!(
            actual["responses"][0]["body"],
            "{\"error\":\"기관명은 1~50자 사이여야 합니다.\"}"
        );
        assert_eq!(actual["effects"], json!([]));
    }
}

#[tokio::test]
async fn non_string_methods_keep_strict_raw_body_and_callback_decisions() {
    for platform in [Platform::Vercel, Platform::Cloudflare] {
        for method in ["GET", "HEAD", "get"] {
            let mut input = method_input(method);
            input["request"]["method"] = json!([method]);
            assert_eq!(
                ApiEngine::scenario(platform, input).await,
                Err("TypeError: Request with GET/HEAD method cannot have body.".into()),
                "The array attaches a body before Request coerces it: {method}"
            );
        }
        for method in ["POST", "OPTIONS", "options"] {
            let mut input = method_input(method);
            input["request"]["method"] = json!([method]);
            let actual = ApiEngine::scenario(platform, input)
                .await
                .expect("Node accepts the coerced standard method");
            let canonical = if platform == Platform::Cloudflare || method == "POST" {
                "POST"
            } else {
                "OPTIONS"
            };
            let expected = ApiEngine::scenario(platform, method_input(canonical))
                .await
                .expect("The original callback reference is accepted");
            assert_eq!(actual, expected, "Raw callback decision: {method}");
        }
    }
}
