//! Original early responses must not subscribe to an untrusted/infinite body.
use axum::{
    body::{Body, Bytes},
    extract::Request,
};
use krds_generation_core::port::{Config, Platform, Runtime};
use serde_json::Value;
use std::{
    pin::Pin,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    task::{Context, Poll},
    time::Duration,
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

fn config(platform: Platform) -> Config {
    Config {
        platform,
        api_base: "http://127.0.0.1:9/v1".into(),
        api_key: String::new(),
        endpoint: "http://127.0.0.1:9/v1/messages".into(),
        ollama_url: String::new(),
        ollama_model: "unused".into(),
        kv_url: String::new(),
        kv_token: String::new(),
        insecure_tls: false,
        lan_origin: None,
        assets: std::env::temp_dir().join("krds-body-order-no-public-assets"),
    }
}
fn runtime(platform: Platform) -> Runtime {
    Runtime::with_clock(config(platform), Arc::new(|| 0.0))
        .expect("credential-free fixture runtime")
}

struct NeverEnding(Arc<AtomicUsize>);
impl tokio_stream::Stream for NeverEnding {
    type Item = Result<Bytes, std::io::Error>;
    fn poll_next(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        self.0.fetch_add(1, Ordering::Relaxed);
        Poll::Pending
    }
}
fn pending_body() -> (Body, Arc<AtomicUsize>) {
    let polls = Arc::new(AtomicUsize::new(0));
    (Body::from_stream(NeverEnding(polls.clone())), polls)
}

#[tokio::test]
async fn original_early_response_records_never_poll_a_body() {
    let records: Value = serde_json::from_str(include_str!(
        "../../characterization/body-order-original.json"
    ))
    .expect("unchanged original handler observations");
    let runtime = runtime(Platform::Native);
    let mut count = 0;
    for original in records["observations"]
        .as_array()
        .expect("original observations")
    {
        let (body, polls) = if original["body"] == "never finishes" {
            pending_body()
        } else {
            (
                Body::from_stream(tokio_stream::once(Err::<Bytes, _>(std::io::Error::other(
                    "injected unread body error",
                )))),
                Arc::new(AtomicUsize::new(0)),
            )
        };
        let request = Request::builder()
            .method(original["method"].as_str().expect("method"))
            .uri(original["path"].as_str().expect("path"))
            .header("Origin", "https://untrusted.invalid")
            .body(body)
            .expect("original request");
        let response = tokio::time::timeout(
            Duration::from_secs(1),
            krds_http_host::handle(request, &runtime),
        )
        .await
        .expect("early response without waiting for body");
        assert_eq!(
            response.status().as_u16() as u64,
            original["status"].as_u64().expect("original status")
        );
        let expected_headers = original["headers"].as_object().expect("original headers");
        assert_eq!(response.headers().len(), expected_headers.len());
        for (name, value) in expected_headers {
            assert_eq!(
                response
                    .headers()
                    .get(name)
                    .expect("original response header")
                    .to_str()
                    .expect("ASCII header"),
                value.as_str().expect("original header bytes")
            );
        }
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("early response bytes");
        assert_eq!(
            bytes.as_ref(),
            original["response_body"]
                .as_str()
                .expect("original body")
                .as_bytes()
        );
        assert_eq!(
            polls.load(Ordering::Relaxed),
            0,
            "an early response must not read a body"
        );
        count += 1;
    }
    assert_eq!(count, 6);
}

#[tokio::test]
async fn original_native_rate_limit_precedes_body_subscription_and_counts_once() {
    let runtime = runtime(Platform::Native);
    for _ in 0..5 {
        let request = Request::builder()
            .method("POST")
            .uri("/api/generate")
            .header("Origin", "http://localhost:8300")
            .body(Body::from("{}"))
            .expect("accepted headers with invalid JSON payload fields");
        assert_eq!(
            krds_http_host::handle(request, &runtime).await.status(),
            400
        );
    }
    let (body, polls) = pending_body();
    let request = Request::builder()
        .method("POST")
        .uri("/api/generate")
        .header("Origin", "http://localhost:8300")
        .body(body)
        .expect("over-limit pending request");
    let response = tokio::time::timeout(
        Duration::from_secs(1),
        krds_http_host::handle(request, &runtime),
    )
    .await
    .expect("rate rejection before reading");
    assert_eq!(response.status(), 429);
    assert_eq!(polls.load(Ordering::Relaxed), 0);
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("rate error body");
    assert_eq!(
        bytes.as_ref(),
        "{\"error\":\"요청 한도를 초과했습니다. 1시간 후 다시 시도해 주세요.\"}".as_bytes()
    );
}

#[tokio::test]
async fn malformed_complete_json_and_fetch_read_failure_keep_app_error_headers() {
    for (platform, body) in [
        (Platform::Native, Body::from("{\"agencyName\":")),
        (
            Platform::Vercel,
            Body::from_stream(tokio_stream::once(Err::<Bytes, _>(std::io::Error::other(
                "injected Fetch body error",
            )))),
        ),
    ] {
        let runtime = runtime(platform);
        let request = Request::builder()
            .method("POST")
            .uri("/api/generate")
            .header("Origin", "http://localhost:8300")
            .body(body)
            .expect("malformed input");
        let response = krds_http_host::handle(request, &runtime).await;
        assert_eq!(response.status(), 400);
        assert_eq!(
            response.headers()["Access-Control-Allow-Origin"],
            "http://localhost:8300"
        );
        assert!(
            response.headers()["Content-Type"]
                .to_str()
                .expect("MIME")
                .starts_with("application/json")
        );
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("application error bytes");
        assert_eq!(
            bytes.as_ref(),
            "{\"error\":\"요청 형식이 올바르지 않습니다.\"}".as_bytes()
        );
    }
}

#[tokio::test]
async fn actual_native_http_flushes_original_early_answers_with_an_incomplete_content_length() {
    let router = krds_http_host::router(config(Platform::Native)).expect("native router");
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("owned loopback listener");
    let address = listener.local_addr().expect("injected port");
    let server =
        tokio::spawn(async move { axum::serve(listener, router).await.expect("owned server") });
    for (method, path, status, expected_body) in [
        ("OPTIONS", "/api/generate", 204, ""),
        (
            "POST",
            "/api/generate",
            403,
            "{\"error\":\"허용되지 않은 출처입니다.\"}",
        ),
        ("GET", "/.env", 404, "Not Found"),
    ] {
        let mut socket = tokio::net::TcpStream::connect(address)
            .await
            .expect("local connection");
        socket.write_all(format!("{method} {path} HTTP/1.1\r\nHost: localhost\r\nOrigin: https://untrusted.invalid\r\nContent-Length: 100000\r\n\r\n").as_bytes())
            .await.expect("headers only; body intentionally unfinished");
        let mut received = Vec::new();
        tokio::time::timeout(Duration::from_secs(1), async {
            loop {
                let mut buffer = [0; 2048];
                let count = socket.read(&mut buffer).await.expect("early wire response");
                assert_ne!(count, 0, "response must arrive before body completion");
                received.extend_from_slice(&buffer[..count]);
                if let Some(end) = received.windows(4).position(|part| part == b"\r\n\r\n")
                    && received.len() >= end + 4 + expected_body.len()
                {
                    break;
                }
            }
        })
        .await
        .expect("real early HTTP answer");
        let end = received
            .windows(4)
            .position(|part| part == b"\r\n\r\n")
            .expect("response header boundary");
        let headers = std::str::from_utf8(&received[..end]).expect("ASCII wire headers");
        assert!(headers.starts_with(&format!("HTTP/1.1 {status} ")));
        assert!(headers.to_ascii_lowercase().contains("vary: origin"));
        assert_eq!(&received[end + 4..], expected_body.as_bytes());
    }
    server.abort();
}
