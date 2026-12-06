use native_support::port::chrome::Cdp;
use serde_json::{Value, json};
use std::{
    net::TcpListener,
    thread,
    time::{Duration, Instant},
};
use tungstenite::Message;

fn mock(
    handler: impl FnOnce(tungstenite::WebSocket<std::net::TcpStream>) + Send + 'static,
) -> (String, thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let endpoint = format!(
        "ws://127.0.0.1:{}/devtools/page/native-fixture",
        listener.local_addr().unwrap().port()
    );
    let thread = thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        handler(tungstenite::accept(stream).unwrap());
    });
    (endpoint, thread)
}

#[test]
fn protocol_events_do_not_replace_matching_response() {
    let (endpoint, server) = mock(|mut socket| {
        let request: Value =
            serde_json::from_str(socket.read().unwrap().to_text().unwrap()).unwrap();
        assert_eq!(request["method"], "Runtime.evaluate");
        socket
            .send(Message::Text(
                json!({"method":"Runtime.consoleAPICalled","params":{"type":"log"}})
                    .to_string()
                    .into(),
            ))
            .unwrap();
        socket
            .send(Message::Text(
                json!({"id":request["id"],"result":{"result":{"value":"검증😀"}}})
                    .to_string()
                    .into(),
            ))
            .unwrap();
    });
    let mut client = Cdp::connect(&endpoint, Duration::from_secs(1)).unwrap();
    assert_eq!(
        client
            .call("Runtime.evaluate", json!({"expression":"'검증😀'"}))
            .unwrap()["result"]["value"],
        "검증😀"
    );
    server.join().unwrap();
}

#[test]
fn protocol_error_is_failure() {
    let (endpoint, server) = mock(|mut socket| {
        let request: Value =
            serde_json::from_str(socket.read().unwrap().to_text().unwrap()).unwrap();
        socket
            .send(Message::Text(
                json!({"id":request["id"],"error":{"code":-32000,"message":"Node detached"}})
                    .to_string()
                    .into(),
            ))
            .unwrap();
    });
    let mut client = Cdp::connect(&endpoint, Duration::from_secs(1)).unwrap();
    let error = client
        .call("DOM.getContentQuads", json!({"objectId":"fixture"}))
        .unwrap_err();
    assert!(error.contains("Node detached"));
    server.join().unwrap();
}

#[test]
fn incomplete_result_is_failure() {
    let (endpoint, server) = mock(|mut socket| {
        let request: Value =
            serde_json::from_str(socket.read().unwrap().to_text().unwrap()).unwrap();
        socket
            .send(Message::Text(
                json!({"id":request["id"]}).to_string().into(),
            ))
            .unwrap();
    });
    let mut client = Cdp::connect(&endpoint, Duration::from_secs(1)).unwrap();
    assert!(
        client
            .call(
                "Page.navigate",
                json!({"url":"http://127.0.0.1:8300/lint.html"})
            )
            .unwrap_err()
            .contains("no result")
    );
    server.join().unwrap();
}

#[test]
fn invalid_json_is_failure() {
    let (endpoint, server) = mock(|mut socket| {
        socket.read().unwrap();
        socket.send(Message::Text("{invalid".into())).unwrap();
    });
    let mut client = Cdp::connect(&endpoint, Duration::from_secs(1)).unwrap();
    assert!(
        client
            .call("Page.enable", json!({}))
            .unwrap_err()
            .contains("invalid JSON")
    );
    server.join().unwrap();
}

#[test]
fn absent_response_times_out_instead_of_passing() {
    let (endpoint, server) = mock(|mut socket| {
        socket.read().unwrap();
        thread::sleep(Duration::from_millis(500));
    });
    let mut client = Cdp::connect(&endpoint, Duration::from_millis(150)).unwrap();
    let start = Instant::now();
    assert!(
        client
            .call("Page.navigate", json!({}))
            .unwrap_err()
            .contains("timed out")
    );
    assert!(start.elapsed() < Duration::from_secs(1));
    server.join().unwrap();
}

#[test]
fn closed_connection_is_failure() {
    let (endpoint, server) = mock(|mut socket| {
        socket.read().unwrap();
        socket.close(None).unwrap();
    });
    let mut client = Cdp::connect(&endpoint, Duration::from_secs(1)).unwrap();
    assert!(
        client
            .call("Page.enable", json!({}))
            .unwrap_err()
            .contains("closed")
    );
    server.join().unwrap();
}

#[test]
fn remote_endpoint_is_rejected_before_connecting() {
    assert!(
        Cdp::connect("ws://production.invalid:9222", Duration::from_millis(1))
            .err()
            .unwrap()
            .contains("local")
    );
}

#[test]
fn handshake_timeout_is_bounded() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = thread::spawn(move || {
        let (_stream, _) = listener.accept().unwrap();
        thread::sleep(Duration::from_millis(500));
    });
    let start = Instant::now();
    assert!(
        Cdp::connect(
            &format!("ws://127.0.0.1:{port}"),
            Duration::from_millis(150)
        )
        .is_err()
    );
    assert!(start.elapsed() < Duration::from_secs(1));
    server.join().unwrap();
}
