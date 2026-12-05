//! In-memory transport probes only: no listener, credentials, or outbound API.
use axum::body::{Body, Bytes};
use axum::extract::Request;
use futures_util::stream;
use krds_generation_core::port::{Config, Platform, Runtime};
use serde_json::json;
use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};
use std::task::Poll;
use std::time::Duration;

fn runtime() -> Runtime {
    Runtime::new(Config {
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
        assets: std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("empty-assets"),
    }).expect("explicit credential-free test configuration")
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let runtime = runtime();
    let mut observations = Vec::new();
    for (method, path) in [("OPTIONS", "/api/generate"), ("POST", "/api/generate"), ("GET", "/.env")] {
        let polls = Arc::new(AtomicUsize::new(0));
        let observed = polls.clone();
        let stream = stream::poll_fn(move |_| {
            observed.fetch_add(1, Ordering::Relaxed);
            Poll::<Option<Result<Bytes, std::io::Error>>>::Pending
        });
        let request = Request::builder()
            .method(method).uri(path).header("Origin", "https://untrusted.invalid")
            .body(Body::from_stream(stream)).expect("test request");
        let outcome = tokio::time::timeout(Duration::from_millis(50), krds_http_host::handle(request, &runtime)).await;
        observations.push(json!({"method":method,"path":path,"body":"never finishes","status":outcome.as_ref().ok().map(|response|response.status().as_u16()),"deadline_elapsed":outcome.is_err(),"body_polls":polls.load(Ordering::Relaxed)}));
        let error_body = Body::from_stream(stream::once(async {
            Err::<Bytes, _>(std::io::Error::other("audit injected body read error"))
        }));
        let request = Request::builder()
            .method(method).uri(path).header("Origin", "https://untrusted.invalid")
            .body(error_body).expect("test request");
        let response = krds_http_host::handle(request, &runtime).await;
        let status = response.status().as_u16();
        let headers = format!("{:?}", response.headers());
        let body = axum::body::to_bytes(response.into_body(), 100_000).await.expect("response bytes");
        observations.push(json!({"method":method,"path":path,"body":"read error","status":status,"headers":headers,"response_body":String::from_utf8_lossy(&body)}));
    }
    println!("{}", serde_json::to_string_pretty(&observations).expect("JSON observations"));
}
