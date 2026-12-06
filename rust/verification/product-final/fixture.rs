//! Local verification listener only. The primary preview is read-only.
#![forbid(unsafe_code)]
use std::{
    fs,
    io::{Read, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    path::{Path, PathBuf},
    thread,
    time::Duration,
};

struct Request {
    method: String,
    path: String,
    original: bool,
}

#[derive(Clone)]
struct Config {
    root: PathBuf,
    owner: PathBuf,
    package: Option<PathBuf>,
    preview: SocketAddr,
}

impl Config {
    fn offline(&self, original: bool) -> PathBuf {
        if original {
            self.root.join("offline-app")
        } else if let Some(package) = &self.package {
            package.join("offline")
        } else {
            self.root.join("rust/web-product/offline-dist")
        }
    }
}

fn preview_address(text: &str) -> Result<SocketAddr, String> {
    let address: SocketAddr = text.parse().map_err(|e| format!("Invalid preview: {e}"))?;
    if !address.ip().is_loopback() || address.port() == 0 {
        return Err("Preview must be an explicit loopback address and nonzero port".into());
    }
    Ok(address)
}

fn request(stream: &mut TcpStream) -> Result<Request, String> {
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    let mut chunk = [0_u8; 2048];
    loop {
        let count = stream.read(&mut chunk).map_err(|e| e.to_string())?;
        if count == 0 {
            return Err("Empty HTTP request".into());
        }
        bytes.extend_from_slice(&chunk[..count]);
        if bytes.windows(4).any(|b| b == b"\r\n\r\n") {
            break;
        }
        if bytes.len() > 65536 {
            return Err("Fixture headers too large".into());
        }
    }
    let text = String::from_utf8_lossy(&bytes);
    let mut lines = text.split("\r\n");
    let mut first = lines.next().unwrap_or_default().split_whitespace();
    let method = first.next().unwrap_or_default().to_owned();
    let path = first.next().unwrap_or_default().to_owned();
    if !path.starts_with('/') || path.bytes().any(|b| b < 32 || b == 127) {
        return Err("Invalid fixture target".into());
    }
    let original = lines.any(|line| {
        line.split_once(':').is_some_and(|(name, value)| {
            name.eq_ignore_ascii_case("x-product-final-variant") && value.trim() == "original"
        })
    });
    Ok(Request {
        method,
        path,
        original,
    })
}

fn response(
    stream: &mut TcpStream,
    status: u16,
    mime: &str,
    bytes: &[u8],
    head: bool,
) -> Result<(), String> {
    write!(stream, "HTTP/1.1 {status} Fixture\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n", bytes.len()).map_err(|e| e.to_string())?;
    if !head {
        stream.write_all(bytes).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn mime(path: &Path) -> &'static str {
    match path.extension().and_then(|s| s.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("js" | "mjs") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("wasm") => "application/wasm",
        Some("json") => "application/json",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("woff2") => "font/woff2",
        _ => "application/octet-stream",
    }
}

fn local_proxy(stream: &mut TcpStream, req: &Request, address: SocketAddr) -> Result<(), String> {
    let mut preview = TcpStream::connect(address).map_err(|e| e.to_string())?;
    preview
        .set_read_timeout(Some(Duration::from_secs(15)))
        .map_err(|e| e.to_string())?;
    write!(
        preview,
        "{} {} HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\n\r\n",
        req.method, req.path
    )
    .map_err(|e| e.to_string())?;
    std::io::copy(&mut preview, stream).map_err(|e| e.to_string())?;
    Ok(())
}

fn handle(mut stream: TcpStream, config: &Config) -> Result<(), String> {
    let root = &config.root;
    let owner = &config.owner;
    let req = request(&mut stream)?;
    let path = req.path.split('?').next().unwrap_or_default();
    let head = req.method == "HEAD";
    if let Some(id) = path.strip_prefix("/__fixture/stream/") {
        if !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
            return response(
                &mut stream,
                400,
                "text/plain",
                b"Invalid stream fixture",
                head,
            );
        }
        let directory = owner.join("inputs/responses").join(id);
        let bytes = fs::read(directory.join("response.sse")).map_err(|e| e.to_string())?;
        let size = fs::read_to_string(directory.join("chunk-size.txt"))
            .ok()
            .and_then(|s| s.trim().parse::<usize>().ok())
            .unwrap_or(1)
            .max(1);
        stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nTransfer-Encoding: chunked\r\nAccess-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n").map_err(|e| e.to_string())?;
        for chunk in bytes.chunks(size) {
            write!(stream, "{:x}\r\n", chunk.len()).map_err(|e| e.to_string())?;
            stream.write_all(chunk).map_err(|e| e.to_string())?;
            stream.write_all(b"\r\n").map_err(|e| e.to_string())?;
            stream.flush().map_err(|e| e.to_string())?;
            thread::sleep(Duration::from_millis(2));
        }
        return stream.write_all(b"0\r\n\r\n").map_err(|e| e.to_string());
    }
    if !matches!(req.method.as_str(), "GET" | "HEAD") {
        return response(
            &mut stream,
            503,
            "text/plain",
            b"Unconfigured API request denied by private fixture listener",
            head,
        );
    }
    if path == "/__fixture/health" {
        return response(
            &mut stream,
            200,
            "text/plain",
            b"Local product fixture listener",
            head,
        );
    }
    if path.contains("..")
        || path.contains('\\')
        || path.starts_with("/.git")
        || path.starts_with("/.env")
    {
        return response(&mut stream, 404, "text/plain", b"Not found", head);
    }
    let file = if path == "/extension-demo.html" {
        owner.join("inputs/extension-demo.html")
    } else if let Some(relative) = path.strip_prefix("/offline/") {
        let base = config.offline(req.original);
        base.join(if relative.is_empty() {
            "index.html"
        } else {
            relative
        })
    } else if req.original {
        let relative = path.trim_start_matches('/');
        if relative.starts_with("rust/") || relative.starts_with("node_modules/") {
            return response(&mut stream, 404, "text/plain", b"Not found", head);
        }
        let mut file = root.join(relative);
        if path.ends_with('/') {
            file = file.join("index.html");
        }
        file
    } else {
        return local_proxy(&mut stream, &req, config.preview);
    };
    match fs::read(&file) {
        Ok(bytes) => response(&mut stream, 200, mime(&file), &bytes, head),
        Err(_) => response(
            &mut stream,
            404,
            "text/plain",
            b"Fixture file not found",
            head,
        ),
    }
}

fn run() -> Result<(), String> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if !matches!(args.len(), 2 | 4) {
        return Err("Usage: fixture-server <workspace root> <owned evidence root> [<release package> <loopback preview address>]".into());
    }
    let root = PathBuf::from(&args[0])
        .canonicalize()
        .map_err(|e| e.to_string())?;
    let owner = PathBuf::from(&args[1])
        .canonicalize()
        .map_err(|e| e.to_string())?;
    if !owner.starts_with(root.join("rust/verification/product-final")) {
        return Err("Evidence must be inside the owned directory".into());
    }
    let package = if args.len() == 4 {
        let path = PathBuf::from(&args[2])
            .canonicalize()
            .map_err(|e| e.to_string())?;
        if !path.starts_with(root.join("rust/dist")) || !path.join("offline/index.html").is_file() {
            return Err("Release package must be inside rust/dist with an offline product".into());
        }
        Some(path)
    } else {
        None
    };
    let preview = preview_address(if args.len() == 4 {
        args[3].to_str().ok_or("Preview address must be UTF-8")?
    } else {
        "127.0.0.1:41835"
    })?;
    let config = Config {
        root,
        owner: owner.clone(),
        package,
        preview,
    };
    let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    let url = format!(
        "http://{}",
        listener.local_addr().map_err(|e| e.to_string())?
    );
    fs::create_dir_all(owner.join("live")).map_err(|e| e.to_string())?;
    let url_file = if config.package.is_some() {
        "live/fixture-url-final.txt"
    } else {
        "live/fixture-url.txt"
    };
    fs::write(owner.join(url_file), &url).map_err(|e| e.to_string())?;
    println!("FIXTURE_URL={url}");
    println!("PREVIEW_ADDRESS={preview}");
    for stream in listener.incoming() {
        let stream = stream.map_err(|e| e.to_string())?;
        let config = config.clone();
        thread::spawn(move || {
            if let Err(error) = handle(stream, &config) {
                eprintln!("Fixture request: {error}");
            }
        });
    }
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_never_resolves_or_connects_to_external_hosts() {
        assert!(preview_address("127.0.0.1:41839").is_ok());
        assert!(preview_address("[::1]:41839").is_ok());
        for text in ["example.com:41839", "192.0.2.1:41839", "127.0.0.1:0"] {
            assert!(preview_address(text).is_err(), "{text}");
        }
    }

    #[test]
    fn packaged_offline_keeps_the_original_reference_disjoint() {
        let config = Config {
            root: PathBuf::from("/workspace"),
            owner: PathBuf::from("/workspace/rust/verification/product-final"),
            package: Some(PathBuf::from("/workspace/rust/dist/final-internal")),
            preview: preview_address("127.0.0.1:41839").unwrap(),
        };
        assert_eq!(
            config.offline(true),
            PathBuf::from("/workspace/offline-app")
        );
        assert_eq!(
            config.offline(false),
            PathBuf::from("/workspace/rust/dist/final-internal/offline")
        );
    }
}
