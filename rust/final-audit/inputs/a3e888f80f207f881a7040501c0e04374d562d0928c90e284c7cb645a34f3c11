//! Reproduce the original local-HTTP transport boundaries without external APIs.
use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::{HeaderValue, StatusCode};
use axum::response::Response;
use krds_generation_core::port::{Config, Platform, Runtime};
use serde_json::json;
use std::sync::{Arc, Mutex};

const STREAM: &str = "data: {\"type\":\"content_block_delta\",\"delta\":{\"type\":\"text_delta\",\"text\":\"한글 😀\"}}\n\ndata: {\"type\":\"message_stop\"}\n";
type Observed = Arc<Mutex<Vec<Vec<u8>>>>;

struct Sink {
    base: String,
    observed: Observed,
    task: tokio::task::JoinHandle<()>,
}

impl Drop for Sink {
    fn drop(&mut self) {
        self.task.abort();
    }
}

impl Sink {
    async fn start(status: StatusCode) -> Self {
        async fn receive(
            State((status, observed)): State<(StatusCode, Observed)>,
            req: Request,
        ) -> Response {
            observed.lock().expect("sink lock").push(
                req.headers()
                    .get("x-api-key")
                    .expect("upstream API header")
                    .as_bytes()
                    .to_vec(),
            );
            Response::builder()
                .status(status)
                .body(if status == StatusCode::OK {
                    Body::from(STREAM)
                } else {
                    Body::empty()
                })
                .expect("sink response")
        }
        let observed = Arc::new(Mutex::new(Vec::new()));
        let app = axum::Router::new()
            .fallback(receive)
            .with_state((status, observed.clone()));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("local-only sink");
        let base = format!("http://{}", listener.local_addr().expect("sink address"));
        let task = tokio::spawn(async move {
            axum::serve(listener, app).await.expect("local sink server");
        });
        Self {
            base,
            observed,
            task,
        }
    }

    fn runtime(&self, platform: Platform, key: &str) -> Runtime {
        let mut config = Config::from_env(platform);
        config.api_base = format!("{}/v1", self.base);
        config.endpoint = format!("{}/v1/messages", self.base);
        config.api_key = key.into();
        config.ollama_url.clear();
        config.kv_url.clear();
        config.kv_token.clear();
        Runtime::with_clock(config, Arc::new(|| 0.0)).expect("native runtime")
    }
}

async fn generate(runtime: &Runtime, forwarded: &[u8]) -> (StatusCode, String) {
    let body = json!({"agencyName":"서울😀시","agencyType":"공공기관","samples":["다음 행동"]});
    let req = Request::builder()
        .method("POST")
        .uri("/api/generate")
        .header("origin", "http://localhost:8300")
        .header(
            "x-forwarded-for",
            HeaderValue::from_bytes(forwarded).expect("Latin-1 input"),
        )
        .body(Body::from(body.to_string()))
        .expect("input request");
    let response = krds_http_host::handle(req, runtime).await;
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("SSE body");
    (
        status,
        String::from_utf8(bytes.to_vec()).expect("UTF-8 output"),
    )
}

fn error(message: &str) -> String {
    format!(
        "data: {{\"type\":\"error\",\"message\":{}}}\n\n",
        json!(message)
    )
}

#[tokio::test]
async fn latin1_api_keys_reach_upstream_as_original_bytes() {
    for platform in [Platform::Native, Platform::Vercel, Platform::Cloudflare] {
        let sink = Sink::start(StatusCode::OK).await;
        let runtime = sink.runtime(platform, "recording-é");
        let (status, body) = generate(&runtime, b"unknown").await;
        assert_eq!(status, StatusCode::OK, "{platform:?}");
        assert_eq!(
            body,
            "data: {\"type\":\"chunk\",\"text\":\"한글 😀\"}\n\ndata: {\"type\":\"done\"}\n\n",
            "{platform:?}"
        );
        assert_eq!(
            *sink.observed.lock().expect("sink lock"),
            [b"recording-\xe9".to_vec()],
            "{platform:?}"
        );
    }
}

#[tokio::test]
async fn fetch_null_bodies_use_outer_connect_error_and_native_http_keeps_empty_stream() {
    for status in [StatusCode::NO_CONTENT, StatusCode::RESET_CONTENT] {
        for platform in [Platform::Native, Platform::Vercel, Platform::Cloudflare] {
            let sink = Sink::start(status).await;
            let (actual_status, body) =
                generate(&sink.runtime(platform, "recording-only"), b"unknown").await;
            assert_eq!(actual_status, StatusCode::OK, "{platform:?} {status}");
            let message = if platform == Platform::Native {
                "AI 서비스 연결에 실패했습니다."
            } else {
                "AI 서비스에 연결할 수 없습니다. 잠시 후 다시 시도하거나 기본 양식을 사용해 주세요."
            };
            assert_eq!(body, error(message), "{platform:?} {status}");
            assert_eq!(sink.observed.lock().expect("sink lock").len(), 1);
        }
    }
}

#[tokio::test]
async fn latin1_forwarded_ips_remain_distinct_and_each_limit_stays_enforced() {
    // The original platform Fetch handlers trust their platform's forwarded IP.
    // The standalone native server intentionally uses only the TCP peer.
    for platform in [Platform::Vercel, Platform::Cloudflare] {
        let sink = Sink::start(StatusCode::OK).await;
        let runtime = sink.runtime(platform, "recording-only");
        for _ in 0..5 {
            for ip in [b"unknown".as_slice(), b"\xe9".as_slice()] {
                assert_eq!(
                    generate(&runtime, ip).await.0,
                    StatusCode::OK,
                    "{platform:?} {ip:?}"
                );
            }
        }
        for ip in [b"unknown".as_slice(), b"\xe9".as_slice()] {
            let (status, body) = generate(&runtime, ip).await;
            assert_eq!(status, StatusCode::TOO_MANY_REQUESTS, "{platform:?} {ip:?}");
            assert_eq!(
                body,
                "{\"error\":\"요청 한도를 초과했습니다. 1시간 후 다시 시도해 주세요.\"}"
            );
        }
        assert_eq!(sink.observed.lock().expect("sink lock").len(), 10);
    }
}

#[tokio::test]
async fn native_server_does_not_trust_any_forwarded_ip_to_bypass_its_limit() {
    let sink = Sink::start(StatusCode::OK).await;
    let runtime = sink.runtime(Platform::Native, "recording-only");
    for index in 0..8 {
        let forwarded = if index % 2 == 0 {
            b"unknown".as_slice()
        } else {
            b"\xe9".as_slice()
        };
        let (status, body) = generate(&runtime, forwarded).await;
        assert_eq!(
            status,
            if index < 5 {
                StatusCode::OK
            } else {
                StatusCode::TOO_MANY_REQUESTS
            }
        );
        if index >= 5 {
            assert_eq!(
                body,
                "{\"error\":\"요청 한도를 초과했습니다. 1시간 후 다시 시도해 주세요.\"}"
            );
        }
    }
    assert_eq!(sink.observed.lock().expect("sink lock").len(), 5);
}

#[tokio::test]
async fn invalid_outbound_header_does_not_contact_the_sink() {
    for key in [
        "recording-한글",
        "recording-😀",
        "recording-\0",
        "recording-\r\nkey",
    ] {
        let sink = Sink::start(StatusCode::OK).await;
        let (status, body) = generate(&sink.runtime(Platform::Vercel, key), b"unknown").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            body,
            error(
                "AI 서비스에 연결할 수 없습니다. 잠시 후 다시 시도하거나 기본 양식을 사용해 주세요."
            )
        );
        assert!(
            sink.observed.lock().expect("sink lock").is_empty(),
            "{key:?}"
        );
    }
}

#[tokio::test]
async fn after_headers_abort_preserves_platform_stream_and_native_timeout_errors() {
    use krds_generation_core::port::HttpOutput;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    for platform in [Platform::Native, Platform::Vercel, Platform::Cloudflare] {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("loopback sink");
        let address = listener.local_addr().expect("sink address");
        let server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.expect("local connection");
            let mut input = Vec::new();
            while !input.windows(4).any(|bytes| bytes == b"\r\n\r\n") {
                let mut bytes = [0; 4096];
                let count = socket.read(&mut bytes).await.expect("HTTP request");
                assert!(count > 0);
                input.extend_from_slice(&bytes[..count]);
            }
            let chunk = "data: {\"type\":\"content_block_delta\",\"delta\":{\"type\":\"text_delta\",\"text\":\"한글 😀\"}}\n";
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nTransfer-Encoding: chunked\r\n\r\n{:x}\r\n{chunk}\r\n",
                chunk.len()
            );
            socket
                .write_all(response.as_bytes())
                .await
                .expect("first SSE chunk");
            std::future::pending::<()>().await;
            drop(socket);
        });
        let mut config = Config::from_env(platform);
        config.api_base = format!("http://{address}/v1");
        config.endpoint = format!("http://{address}/v1/messages");
        config.api_key = "recording-only".into();
        config.ollama_url.clear();
        config.kv_url.clear();
        config.kv_token.clear();
        let runtime = Runtime::with_clock(config, Arc::new(|| 0.0)).expect("runtime");
        let output = runtime.handle(json!({"method":"POST","path":"/api/generate", "headers":{"origin":"http://localhost:8300"},"body":{"agencyName":"서울😀시","agencyType":"공공기관","samples":["다음 행동"]}})).await;
        let HttpOutput::Stream { mut receiver, .. } = output else {
            panic!("original streaming response");
        };
        assert_eq!(
            receiver
                .recv()
                .await
                .expect("first chunk")
                .expect("SSE bytes"),
            "data: {\"type\":\"chunk\",\"text\":\"한글 😀\"}\n\n".as_bytes()
        );
        // Pause only after real response headers and content reached the reader.
        // The production 30-second deadline stays unchanged.
        tokio::time::pause();
        tokio::time::advance(std::time::Duration::from_secs(30)).await;
        let actual = receiver
            .recv()
            .await
            .expect("timeout event")
            .expect("SSE bytes");
        let message = if platform == Platform::Native {
            "응답 시간이 초과되었습니다. 다시 시도하거나 기본 양식을 사용해 주세요."
        } else {
            "연결이 끊겼습니다. 다시 시도하거나 기본 양식을 사용해 주세요."
        };
        assert_eq!(actual, error(message).as_bytes(), "{platform:?}");
        assert!(receiver.recv().await.is_none(), "one terminal event");
        tokio::time::resume();
        server.abort();
    }
}
