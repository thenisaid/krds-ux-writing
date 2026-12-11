//! Read-only loopback fixture for checking the real MV3 extension with Rust UI.
//! This example is never packaged with the browser or desktop products.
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
    let read = stream.read(&mut request)?;
    let first = std::str::from_utf8(&request[..read])?
        .lines()
        .next()
        .unwrap_or_default();
    let mut parts = first.split_whitespace();
    let method = parts.next().unwrap_or_default();
    let path = parts
        .next()
        .unwrap_or_default()
        .split('?')
        .next()
        .unwrap_or_default();
    let found = if matches!(method, "GET" | "HEAD") {
        match path {
            "/lint.html" => {
                let original = fs::read_to_string(root.join("lint.html"))?;
                let scripts = regex::Regex::new(r"(?is)<script\b[^>]*>.*?</script\s*>")?;
                let script_policy = regex::Regex::new(r"script-src [^;]*;")?;
                let preconnect = regex::Regex::new(r#"(?is)<link\b[^>]*rel="preconnect"[^>]*>"#)?;
                let html = preconnect.replace_all(&original, "");
                let html =
                    script_policy.replace_all(&html, "script-src 'self' 'wasm-unsafe-eval';");
                let html = scripts.replace_all(&html, "").replace("</body>",
                    "<script src=\"/dist/krds_web_product.js\"></script>\n<script src=\"/dist/offline-wasm-bytes.js\"></script>\n<script src=\"/dist/offline-loader.js\"></script>\n</body>");
                Some(("text/html; charset=utf-8", html.into_bytes()))
            }
            "/shared/drawer.css" | "/shared/gnb-desktop.css" => Some((
                "text/css; charset=utf-8",
                fs::read(root.join(path.trim_start_matches('/')))?,
            )),
            "/dist/krds_web_product.js"
            | "/dist/offline-wasm-bytes.js"
            | "/dist/offline-loader.js" => Some((
                "text/javascript; charset=utf-8",
                fs::read(
                    root.join("rust/web-product/offline-dist")
                        .join(path.trim_start_matches('/')),
                )?,
            )),
            "/favicon.ico" => Some(("image/x-icon", Vec::new())),
            _ => None,
        }
    } else {
        None
    };
    let (status, mime, body) = found.map_or(
        ("404 Not Found", "text/plain", b"Not found".to_vec()),
        |(mime, bytes)| ("200 OK", mime, bytes),
    );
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
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let listener = TcpListener::bind("127.0.0.1:8300")?;
    println!("Rust product fixture: http://127.0.0.1:8300/lint.html");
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
