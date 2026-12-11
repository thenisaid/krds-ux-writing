//! One in-memory authorized HTTP request on a normal 2 MiB worker stack.
use axum::body::Body;
use axum::extract::Request;
use krds_generation_core::port::{Config, Platform, Runtime};
use std::io::Read;

fn main() {
    let mut body = Vec::new();
    std::io::stdin().read_to_end(&mut body).expect("owned stdin");
    std::thread::Builder::new()
        .name("audit-http-worker".into())
        .stack_size(2 * 1024 * 1024)
        .spawn(move || {
            let executor = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("in-memory executor");
            executor.block_on(async move {
                let runtime = Runtime::new(Config {
                    platform: Platform::Native,
                    api_base: "http://127.0.0.1:9/v1".into(),
                    api_key: String::new(),
                    endpoint: "http://127.0.0.1:9/v1/messages".into(),
                    ollama_url: String::new(),
                    ollama_model: "audit-unused".into(),
                    kv_url: String::new(),
                    kv_token: String::new(),
                    insecure_tls: false,
                    lan_origin: None,
                    assets: std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                        .join("empty-assets"),
                })
                .expect("explicit credential-free test configuration");
                let request = Request::builder()
                    .method("POST")
                    .uri("/api/generate")
                    .header("Origin", "http://localhost:8300")
                    .body(Body::from(body))
                    .expect("in-memory request");
                let response = krds_http_host::handle(request, &runtime).await;
                let status = response.status().as_u16();
                let body = axum::body::to_bytes(response.into_body(), 100_000)
                    .await
                    .expect("small application answer");
                println!("{}", serde_json::json!({"status":status,"body":String::from_utf8_lossy(&body)}));
            });
        })
        .expect("audit worker")
        .join()
        .expect("audit worker completed");
}
