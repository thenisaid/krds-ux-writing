use crate::{Result, process::Bytes};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    io::{Read, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::Duration,
};

const MAX_BYTES: usize = 32 * 1024 * 1024;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Request {
    pub method: String,
    pub path: String,
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
    #[serde(default)]
    pub body: String,
}
#[derive(Debug, Serialize)]
pub struct Response {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub raw_headers: Bytes,
    pub body: Bytes,
    pub framing: String,
}
impl Response {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|p| p.0.eq_ignore_ascii_case(name))
            .map(|p| p.1.as_str())
    }
}

fn header_end(bytes: &[u8]) -> Option<usize> {
    bytes
        .windows(4)
        .position(|p| p == b"\r\n\r\n")
        .map(|n| n + 4)
}
fn headers(head: &[u8]) -> Result<(String, Vec<(String, String)>)> {
    let text = std::str::from_utf8(head).map_err(|e| e.to_string())?;
    let mut lines = text.split("\r\n");
    let first = lines.next().ok_or("empty HTTP response")?.to_owned();
    let mut result = Vec::new();
    for line in lines.filter(|line| !line.is_empty()) {
        let (name, value) = line.split_once(':').ok_or("invalid HTTP header")?;
        result.push((name.into(), value.trim_matches([' ', '\t']).into()));
    }
    Ok((first, result))
}

pub fn decode_chunked(bytes: &[u8]) -> Result<Vec<u8>> {
    let mut output = Vec::new();
    let mut position = 0;
    loop {
        let relative = bytes
            .get(position..)
            .ok_or("truncated HTTP chunk")?
            .windows(2)
            .position(|p| p == b"\r\n")
            .ok_or("truncated chunk size")?;
        let line = std::str::from_utf8(&bytes[position..position + relative])
            .map_err(|e| e.to_string())?;
        let size = usize::from_str_radix(
            line.split(';').next().ok_or("missing chunk size")?.trim(),
            16,
        )
        .map_err(|e| e.to_string())?;
        position += relative + 2;
        if size == 0 {
            if bytes.get(position..position + 2) != Some(b"\r\n")
                && !bytes
                    .get(position..)
                    .is_some_and(|p| p.windows(4).any(|w| w == b"\r\n\r\n"))
            {
                return Err("missing chunk terminator/trailers".into());
            }
            return Ok(output);
        }
        let end = position
            .checked_add(size)
            .filter(|n| *n <= bytes.len())
            .ok_or("chunk length exceeds response")?;
        if end + 2 > bytes.len() || &bytes[end..end + 2] != b"\r\n" {
            return Err("chunk data missing CRLF".into());
        }
        output.extend_from_slice(&bytes[position..end]);
        if output.len() > MAX_BYTES {
            return Err("HTTP response is too large".into());
        }
        position = end + 2;
    }
}

fn chunked_end(bytes: &[u8]) -> Result<Option<usize>> {
    let mut position = 0;
    loop {
        let Some(relative) = bytes[position..].windows(2).position(|p| p == b"\r\n") else {
            return Ok(None);
        };
        let line = std::str::from_utf8(&bytes[position..position + relative])
            .map_err(|e| e.to_string())?;
        let size = usize::from_str_radix(
            line.split(';').next().ok_or("missing chunk size")?.trim(),
            16,
        )
        .map_err(|e| e.to_string())?;
        position += relative + 2;
        if size == 0 {
            if bytes.get(position..position + 2) == Some(b"\r\n") {
                return Ok(Some(position + 2));
            }
            return Ok(bytes[position..]
                .windows(4)
                .position(|p| p == b"\r\n\r\n")
                .map(|n| position + n + 4));
        }
        let end = position.checked_add(size).ok_or("chunk length overflow")?;
        if end.checked_add(2).is_none_or(|n| n > bytes.len()) {
            return Ok(None);
        }
        if &bytes[end..end + 2] != b"\r\n" {
            return Err("chunk data missing CRLF".into());
        }
        position = end + 2;
    }
}

fn message_end(bytes: &[u8], method: &str) -> Result<Option<usize>> {
    let Some(end) = header_end(bytes) else {
        return Ok(None);
    };
    let (first, fields) = headers(&bytes[..end])?;
    let status = first
        .split_whitespace()
        .nth(1)
        .ok_or("HTTP response has no status")?
        .parse::<u16>()
        .map_err(|e| e.to_string())?;
    if method == "HEAD" || status == 204 || status == 304 {
        return Ok(Some(end));
    }
    if fields.iter().any(|p| {
        p.0.eq_ignore_ascii_case("transfer-encoding") && p.1.eq_ignore_ascii_case("chunked")
    }) {
        return Ok(chunked_end(&bytes[end..])?.map(|n| n + end));
    }
    if let Some((_, length)) = fields
        .iter()
        .find(|p| p.0.eq_ignore_ascii_case("content-length"))
    {
        let length = length.parse::<usize>().map_err(|e| e.to_string())?;
        let full = end
            .checked_add(length)
            .filter(|n| *n <= MAX_BYTES)
            .ok_or("HTTP Content-Length exceeds verification limit")?;
        return Ok((bytes.len() >= full).then_some(full));
    }
    Ok(None)
}

pub fn request(address: SocketAddr, description: &Request) -> Result<Response> {
    if !address.ip().is_loopback() {
        return Err("verification HTTP address must be owned loopback".into());
    }
    if description.method.contains(['\r', '\n', ' '])
        || description.path.contains(['\r', '\n', ' '])
    {
        return Err("invalid raw request method/target".into());
    }
    let mut stream = TcpStream::connect_timeout(&address, Duration::from_secs(3))
        .map_err(|e| format!("connect {address}: {e}"))?;
    stream
        .set_read_timeout(Some(Duration::from_secs(15)))
        .map_err(|e| e.to_string())?;
    stream
        .set_write_timeout(Some(Duration::from_secs(3)))
        .map_err(|e| e.to_string())?;
    let mut head = format!(
        "{} {} HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\n",
        description.method, description.path
    );
    for (name, value) in &description.headers {
        if name.contains(['\r', '\n', ':'])
            || value.contains(['\r', '\n'])
            || ["host", "connection", "content-length", "transfer-encoding"]
                .iter()
                .any(|n| name.eq_ignore_ascii_case(n))
        {
            return Err("invalid/conflicting verification request header".into());
        }
        head.push_str(&format!("{name}: {value}\r\n"));
    }
    if !description.body.is_empty() || description.method == "POST" {
        head.push_str(&format!("Content-Length: {}\r\n", description.body.len()));
    }
    head.push_str("\r\n");
    stream
        .write_all(head.as_bytes())
        .and_then(|_| stream.write_all(description.body.as_bytes()))
        .map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    loop {
        if let Some(end) = message_end(&bytes, &description.method)? {
            if bytes.len() != end {
                return Err("unexpected bytes after the complete HTTP message".into());
            }
            break;
        }
        let mut buffer = [0u8; 8192];
        let count = stream
            .read(&mut buffer)
            .map_err(|e| format!("HTTP read before complete message: {e}"))?;
        if count == 0 {
            break;
        }
        bytes.extend_from_slice(&buffer[..count]);
        if bytes.len() > MAX_BYTES {
            return Err("HTTP response exceeded limit".into());
        }
    }
    let end = header_end(&bytes).ok_or("HTTP response has no header terminator")?;
    let (first, headers) = headers(&bytes[..end])?;
    let status = first
        .split_whitespace()
        .nth(1)
        .ok_or("HTTP response has no status")?
        .parse::<u16>()
        .map_err(|e| e.to_string())?;
    let data = &bytes[end..];
    let chunked = headers.iter().any(|p| {
        p.0.eq_ignore_ascii_case("transfer-encoding") && p.1.eq_ignore_ascii_case("chunked")
    });
    let content_length = headers
        .iter()
        .find(|p| p.0.eq_ignore_ascii_case("content-length"));
    let body = if chunked {
        decode_chunked(data)?
    } else if let Some((_, length)) = content_length {
        let length = length.parse::<usize>().map_err(|e| e.to_string())?;
        if data.len() != length {
            return Err(format!(
                "HTTP Content-Length {length} differs from {} body bytes",
                data.len()
            ));
        }
        data.to_owned()
    } else {
        data.to_owned()
    };
    let framing = if chunked {
        "chunked"
    } else if content_length.is_some() {
        "content-length"
    } else if description.method == "HEAD" || status == 204 || status == 304 {
        "status/method has no body"
    } else {
        "connection close"
    }
    .into();
    Ok(Response {
        status,
        headers,
        raw_headers: Bytes::new(&bytes[..end]),
        body: Bytes::new(&body),
        framing,
    })
}

#[derive(Debug, Clone, Serialize)]
pub struct Effect {
    pub method: String,
    pub url: String,
    pub path: String,
    pub headers: Vec<(String, String)>,
    pub raw_headers: Bytes,
    pub body: Bytes,
}

pub struct Sink {
    pub address: SocketAddr,
    pub effects: Arc<Mutex<Vec<Effect>>>,
    errors: Arc<Mutex<Vec<String>>>,
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}
impl Sink {
    pub fn start(status: u16, content_type: String, body: Vec<u8>) -> Result<Self> {
        let listener =
            TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).map_err(|e| e.to_string())?;
        let address = listener.local_addr().map_err(|e| e.to_string())?;
        listener.set_nonblocking(true).map_err(|e| e.to_string())?;
        let effects = Arc::new(Mutex::new(Vec::new()));
        let errors = Arc::new(Mutex::new(Vec::new()));
        let stop = Arc::new(AtomicBool::new(false));
        let thread_effects = effects.clone();
        let thread_errors = errors.clone();
        let thread_stop = stop.clone();
        let handle = thread::spawn(move || {
            while !thread_stop.load(Ordering::Acquire) {
                match listener.accept() {
                    Ok((stream, _)) => match respond(stream, address, status, &content_type, &body)
                    {
                        Ok(effect) => {
                            if let Ok(mut values) = thread_effects.lock() {
                                values.push(effect);
                            }
                        }
                        Err(error) => {
                            if let Ok(mut values) = thread_errors.lock() {
                                values.push(error);
                            }
                        }
                    },
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(5))
                    }
                    Err(error) => {
                        if let Ok(mut values) = thread_errors.lock() {
                            values.push(error.to_string());
                        }
                        break;
                    }
                }
            }
        });
        Ok(Self {
            address,
            effects,
            errors,
            stop,
            handle: Some(handle),
        })
    }
    pub fn observed(&self) -> Result<Vec<Effect>> {
        self.effects
            .lock()
            .map(|p| p.clone())
            .map_err(|_| "sink effect lock poisoned".into())
    }
    pub fn errors(&self) -> Result<Vec<String>> {
        self.errors
            .lock()
            .map(|p| p.clone())
            .map_err(|_| "sink error lock poisoned".into())
    }
}
impl Drop for Sink {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

fn respond(
    mut stream: TcpStream,
    address: SocketAddr,
    status: u16,
    content_type: &str,
    response_body: &[u8],
) -> Result<Effect> {
    stream
        .set_read_timeout(Some(Duration::from_secs(3)))
        .map_err(|e| e.to_string())?;
    stream
        .set_write_timeout(Some(Duration::from_secs(3)))
        .map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    let end = loop {
        if let Some(end) = header_end(&bytes) {
            break end;
        }
        let mut buffer = [0u8; 4096];
        let count = stream.read(&mut buffer).map_err(|e| e.to_string())?;
        if count == 0 {
            return Err("upstream request closed before headers".into());
        }
        bytes.extend_from_slice(&buffer[..count]);
        if bytes.len() > MAX_BYTES {
            return Err("upstream request too large".into());
        }
    };
    let (first, headers) = headers(&bytes[..end])?;
    let mut parts = first.split_whitespace();
    let method = parts.next().ok_or("upstream method missing")?.to_owned();
    let path = parts.next().ok_or("upstream target missing")?.to_owned();
    let length = headers
        .iter()
        .find(|p| p.0.eq_ignore_ascii_case("content-length"))
        .map(|p| p.1.parse::<usize>())
        .transpose()
        .map_err(|e| e.to_string())?
        .unwrap_or(0);
    if length > MAX_BYTES {
        return Err("upstream body too large".into());
    }
    while bytes.len() < end + length {
        let mut buffer = [0u8; 4096];
        let count = stream.read(&mut buffer).map_err(|e| e.to_string())?;
        if count == 0 {
            return Err("upstream body truncated".into());
        }
        bytes.extend_from_slice(&buffer[..count]);
    }
    if headers
        .iter()
        .any(|p| p.0.eq_ignore_ascii_case("transfer-encoding"))
    {
        return Err("unexpected chunked upstream request; no silent body normalization".into());
    }
    let body = Bytes::new(&bytes[end..end + length]);
    let response = format!(
        "HTTP/1.1 {status} Recorded\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        response_body.len()
    );
    stream
        .write_all(response.as_bytes())
        .and_then(|_| stream.write_all(response_body))
        .map_err(|e| e.to_string())?;
    Ok(Effect {
        method,
        url: format!("http://{address}{path}"),
        path,
        headers,
        raw_headers: Bytes::new(&bytes[..end]),
        body,
    })
}

/// The original recorder gives its owned sink the literal alias `http://sink`
/// and records only content-type. Keep the full real request beside this exact
/// tool-format projection; never rewrite the saved expectation.
pub fn tool_effects(effects: &[Effect]) -> Result<Vec<u8>> {
    let mut output = Vec::new();
    for effect in effects {
        output.extend_from_slice(
            format!("http {} http://sink{}\n", effect.method, effect.path).as_bytes(),
        );
        for (name, value) in &effect.headers {
            if name.eq_ignore_ascii_case("content-type") {
                output.extend_from_slice(format!("content-type: {value}\n").as_bytes());
            }
        }
        output.push(b'\n');
        output.extend_from_slice(&effect.body.decode()?);
        output.push(b'\n');
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunk_transport_preserves_korean_and_split_emoji_bytes() {
        let input = "한글 😀\n다음 행동".as_bytes();
        let mut encoded = Vec::new();
        for chunk in input.chunks(2) {
            encoded
                .extend_from_slice(format!("{:x};extension=recorded\r\n", chunk.len()).as_bytes());
            encoded.extend_from_slice(chunk);
            encoded.extend_from_slice(b"\r\n");
        }
        encoded.extend_from_slice(b"0\r\nX-Recorded: yes\r\n\r\n");
        assert_eq!(decode_chunked(&encoded).unwrap(), input);
        assert!(decode_chunked(b"3\r\nab\r\n0\r\n\r\n").is_err());
        assert!(decode_chunked(b"ffffffffffffffffffffffff\r\n").is_err());
    }

    #[test]
    fn native_client_records_all_real_local_effect_bytes_and_exact_tool_projection() {
        let sink = Sink::start(
            503,
            "text/plain; charset=utf-8".into(),
            "실패 😀".as_bytes().to_vec(),
        )
        .unwrap();
        let description = Request {
            method: "POST".into(),
            path: "/v1/messages".into(),
            headers: BTreeMap::from([
                ("content-type".into(), "application/json".into()),
                ("x-recorded".into(), "local-only".into()),
            ]),
            body: "{\"기관\":\"서울 😀\"}".into(),
        };
        let response = request(sink.address, &description).unwrap();
        assert_eq!(response.status, 503);
        assert_eq!(response.body.decode().unwrap(), "실패 😀".as_bytes());
        let deadline = std::time::Instant::now() + Duration::from_secs(1);
        while sink.observed().unwrap().is_empty() && std::time::Instant::now() < deadline {
            thread::sleep(Duration::from_millis(1));
        }
        let effects = sink.observed().unwrap();
        assert_eq!(effects.len(), 1);
        assert_eq!(
            effects[0].url,
            format!("http://{}/v1/messages", sink.address)
        );
        assert_eq!(
            effects[0].body.decode().unwrap(),
            description.body.as_bytes()
        );
        assert!(
            effects[0]
                .headers
                .iter()
                .any(|p| p.0 == "x-recorded" && p.1 == "local-only")
        );
        assert_eq!(
            tool_effects(&effects).unwrap(),
            format!(
                "http POST http://sink/v1/messages\ncontent-type: application/json\n\n{}\n",
                description.body
            )
            .as_bytes()
        );
        assert!(sink.errors().unwrap().is_empty());
    }

    #[test]
    fn external_or_header_injected_requests_are_rejected_before_connect() {
        let request_data = Request {
            method: "GET".into(),
            path: "/".into(),
            headers: BTreeMap::new(),
            body: String::new(),
        };
        assert!(
            request("192.0.2.1:1".parse().unwrap(), &request_data)
                .unwrap_err()
                .contains("loopback")
        );
        let altered = Request {
            path: "/\r\nInjected: yes".into(),
            ..request_data
        };
        assert!(
            request("127.0.0.1:1".parse().unwrap(), &altered)
                .unwrap_err()
                .contains("request method/target")
        );
    }

    #[test]
    fn a_complete_http_message_does_not_wait_for_socket_eof() {
        let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).unwrap();
        let address = listener.local_addr().unwrap();
        let (done, release) = std::sync::mpsc::channel();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buffer = [0u8; 4096];
            let received = stream.read(&mut buffer).unwrap();
            assert!(received > 0, "native client sent a request");
            let body = "거부 😀";
            stream.write_all(format!("HTTP/1.1 403 Forbidden\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).as_bytes()).unwrap();
            // A rejected unread request can keep or reset its TCP connection.
            // Its complete HTTP message is already a complete response.
            let _ = release.recv_timeout(Duration::from_secs(2));
        });
        let start = std::time::Instant::now();
        let response = request(
            address,
            &Request {
                method: "GET".into(),
                path: "/".into(),
                headers: BTreeMap::new(),
                body: String::new(),
            },
        )
        .unwrap();
        let elapsed = start.elapsed();
        let _ = done.send(());
        server.join().unwrap();
        assert!(elapsed < Duration::from_secs(1));
        assert_eq!(response.status, 403);
        assert_eq!(response.body.decode().unwrap(), "거부 😀".as_bytes());
        assert_eq!(response.framing, "content-length");
        assert_eq!(
            message_end(b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\n\r\nab", "GET").unwrap(),
            None
        );
        assert_eq!(chunked_end(b"2\r\na").unwrap(), None);
        assert!(chunked_end(b"xyz\r\n").is_err());
    }
}
