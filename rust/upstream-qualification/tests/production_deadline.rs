use krds_generation_core::port::{Config, HttpOutput, Platform, Runtime, RuntimeObserver};
use serde_json::{Value, json};
use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

async fn actual_deadline(platform: Platform, send_headers: bool) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let request_wire = Arc::new(Mutex::new(Vec::<u8>::new()));
    let retained_wire = Arc::clone(&request_wire);
    let server = tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let mut input = Vec::new();
        let mut header_end = None;
        loop {
            let mut bytes = [0; 4096];
            let count = socket.read(&mut bytes).await.unwrap();
            assert!(count > 0);
            input.extend_from_slice(&bytes[..count]);
            if header_end.is_none() {
                header_end = input
                    .windows(4)
                    .position(|bytes| bytes == b"\r\n\r\n")
                    .map(|offset| offset + 4);
            }
            if let Some(end) = header_end {
                let head = String::from_utf8(input[..end].to_vec()).unwrap();
                let length = head
                    .lines()
                    .find_map(|line| {
                        let (name, value) = line.split_once(':')?;
                        name.eq_ignore_ascii_case("content-length")
                            .then(|| value.trim().parse::<usize>().unwrap())
                    })
                    .unwrap();
                if input.len() >= end + length {
                    break;
                }
            }
            assert!(input.len() < 65536);
        }
        *retained_wire.lock().unwrap() = input;
        if send_headers {
            // Five seconds of header latency must consume the same Edge budget
            // as the later body read. A renewed 30-second body timer would fail.
            tokio::time::sleep(Duration::from_secs(5)).await;
            let chunk = "data: {\"type\":\"content_block_delta\",\"delta\":{\"type\":\"text_delta\",\"text\":\"한글 😀\"}}\n";
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nTransfer-Encoding: chunked\r\n\r\n{:x}\r\n{chunk}\r\n",
                chunk.len()
            );
            socket.write_all(response.as_bytes()).await.unwrap();
        }
        std::future::pending::<()>().await;
        drop(socket);
    });
    let events = Arc::new(Mutex::new(Vec::<Value>::new()));
    let retained_events = Arc::clone(&events);
    let observer: RuntimeObserver =
        Arc::new(move |event| retained_events.lock().unwrap().push(event));
    let mut config = Config::from_env(platform);
    config.api_base = format!("http://{address}/v1");
    config.endpoint = format!("http://{address}/v1/messages");
    config.api_key = "recording-only".into();
    config.ollama_url.clear();
    config.kv_url.clear();
    config.kv_token.clear();
    let runtime = Runtime::with_clock(config, Arc::new(|| 0.0))
        .unwrap()
        .with_observer(observer);
    let started = Instant::now();
    let output = runtime
        .handle(json!({"method":"POST","path":"/api/generate",
        "headers":{"origin":"http://localhost:8300"},
        "body":{"agencyName":"서울😀시","agencyType":"공공기관","samples":["다음 행동"]}}))
        .await;
    let HttpOutput::Stream { mut receiver, .. } = output else {
        panic!("actual production streaming output required")
    };
    let chunks = tokio::time::timeout(Duration::from_secs(40), async {
        let mut chunks = Vec::new();
        while let Some(chunk) = receiver.recv().await {
            chunks.push(chunk.unwrap());
        }
        chunks
    })
    .await
    .unwrap();
    let elapsed = started.elapsed();
    server.abort();
    assert!(
        elapsed >= Duration::from_secs(29) && elapsed < Duration::from_millis(34500),
        "actual unchanged Edge deadline: {elapsed:?}"
    );
    let message = if send_headers {
        "연결이 끊겼습니다. 다시 시도하거나 기본 양식을 사용해 주세요."
    } else {
        "AI 서비스에 연결할 수 없습니다. 잠시 후 다시 시도하거나 기본 양식을 사용해 주세요."
    };
    let terminal = format!("data: {}\n\n", json!({"type":"error","message":message}));
    assert_eq!(chunks.last().unwrap(), terminal.as_bytes());
    assert_eq!(chunks.len(), if send_headers { 2 } else { 1 });
    if send_headers {
        assert_eq!(
            chunks[0],
            "data: {\"type\":\"chunk\",\"text\":\"한글 😀\"}\n\n".as_bytes()
        );
    }
    let events = events.lock().unwrap();
    let created = events
        .iter()
        .filter(|event| event["kind"] == "api-deadline-created")
        .collect::<Vec<_>>();
    assert_eq!(created.len(), 1);
    assert_eq!(created[0]["milliseconds"], 30000);
    assert_eq!(created[0]["actual_tokio_sleep"], true);
    let expired = events
        .iter()
        .filter(|event| event["kind"] == "api-deadline-expired")
        .collect::<Vec<_>>();
    assert_eq!(expired.len(), 1);
    assert_eq!(
        expired[0]["phase"],
        if send_headers { "body-read" } else { "headers" }
    );
    assert!(
        events
            .iter()
            .any(|event| event["kind"] == "api-deadline-polled" && event["elapsed"] == true)
    );
    assert!(
        events
            .iter()
            .any(|event| event["kind"] == "api-deadline-released" && event["expired"] == true)
    );
    let wire = request_wire.lock().unwrap();
    assert!(wire.starts_with(b"POST /v1/messages HTTP/1.1\r\n"));
    assert!(
        wire.windows(b"recording-only".len())
            .any(|bytes| bytes == b"recording-only")
    );
    println!(
        "{}",
        json!({"schema":"krds/actual-production-deadline-control@1","platform":format!("{platform:?}"),
        "source":"actual Runtime::handle -> stream_request -> ApiDeadline",
        "clock_paused_or_advanced":false,"configured_deadline_ms":30000,
        "headers_received":send_headers,"elapsed_milliseconds":elapsed.as_millis(),
        "retained_request_wire":wire.as_slice(),"events":events.as_slice(),"terminal_body":terminal,"passed":true})
    );
}

#[tokio::test]
async fn actual_thirty_second_header_and_body_deadlines_share_the_production_path() {
    tokio::join!(
        actual_deadline(Platform::Vercel, false),
        actual_deadline(Platform::Vercel, true),
        actual_deadline(Platform::Cloudflare, false),
        actual_deadline(Platform::Cloudflare, true)
    );
}
