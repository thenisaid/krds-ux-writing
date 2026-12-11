//! Read-only loopback server for the packaged Rust UI, never shipped as a tool.
use std::{
    error::Error,
    fs,
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    path::{Path, PathBuf},
    thread,
};

fn respond(mut stream: TcpStream, root: &Path) -> Result<(), Box<dyn Error>> {
    let mut request = [0; 8192];
    let n = stream.read(&mut request)?;
    let mut parts = std::str::from_utf8(&request[..n])?.split_whitespace();
    let method = parts.next().unwrap_or_default();
    let target = parts
        .next()
        .unwrap_or("/")
        .split('?')
        .next()
        .unwrap_or("/")
        .trim_start_matches('/');
    let safe = matches!(method, "GET" | "HEAD")
        && !target
            .split('/')
            .any(|part| part.starts_with('.') || part.contains('\\'));
    let file = root.join(if target.is_empty() {
        "index.html"
    } else {
        target
    });
    let data = if safe && file.canonicalize().is_ok_and(|path| path.starts_with(root)) {
        fs::read(&file).ok()
    } else {
        None
    };
    let mime = match file.extension().and_then(|s| s.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("js" | "mjs") => "application/javascript",
        Some("wasm") => "application/wasm",
        Some("json") => "application/json",
        Some("css") => "text/css; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("ico") => "image/x-icon",
        _ => "application/octet-stream",
    };
    let (status, body) = data.map_or(("404 Not Found", Vec::new()), |body| ("200 OK", body));
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    )?;
    if method != "HEAD" {
        stream.write_all(&body)?;
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let root = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../dist/site"))
        .canonicalize()?;
    let listener = TcpListener::bind("127.0.0.1:8300")?;
    println!(
        "Rust fixture: http://127.0.0.1:8300/lint.html ({})",
        root.display()
    );
    for stream in listener.incoming() {
        let stream = stream?;
        let root = root.clone();
        thread::spawn(move || {
            if let Err(error) = respond(stream, &root) {
                eprintln!("Fixture request: {error}");
            }
        });
    }
    Ok(())
}
