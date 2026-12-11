//! Native local-listener checks; no product build or root-bound gate is run.
#![forbid(unsafe_code)]
use std::{
    fs,
    io::{Read, Write},
    net::{SocketAddr, TcpStream},
    path::{Path, PathBuf},
    time::Duration,
};

struct Response {
    wire: Vec<u8>,
    status: u16,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
    chunks: Vec<usize>,
}

fn chunked(bytes: &[u8]) -> Result<(Vec<u8>, Vec<usize>), String> {
    let mut offset = 0;
    let mut body = Vec::new();
    let mut sizes = Vec::new();
    loop {
        let end = bytes
            .get(offset..)
            .and_then(|b| b.windows(2).position(|s| s == b"\r\n"))
            .ok_or("Missing chunk header terminator")?
            + offset;
        let header =
            std::str::from_utf8(&bytes[offset..end]).map_err(|_| "Non-ASCII chunk header")?;
        let size = usize::from_str_radix(header.split(';').next().unwrap_or_default().trim(), 16)
            .map_err(|_| "Invalid chunk length")?;
        offset = end + 2;
        if size == 0 {
            return Ok((body, sizes));
        }
        let end = offset.checked_add(size).ok_or("Chunk size overflow")?;
        let data = bytes.get(offset..end).ok_or("Truncated chunk data")?;
        if bytes.get(end..end + 2) != Some(b"\r\n") {
            return Err("Missing chunk data terminator".into());
        }
        body.extend_from_slice(data);
        sizes.push(size);
        offset = end + 2;
    }
}

fn decode(wire: Vec<u8>) -> Result<Response, String> {
    let split = wire
        .windows(4)
        .position(|s| s == b"\r\n\r\n")
        .ok_or("Missing HTTP header terminator")?;
    let header = std::str::from_utf8(&wire[..split]).map_err(|_| "Invalid fixture header")?;
    let mut lines = header.split("\r\n");
    let status = lines
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .ok_or("Missing HTTP status")?
        .parse::<u16>()
        .map_err(|_| "Invalid HTTP status")?;
    let headers: Vec<(String, String)> = lines
        .filter_map(|l| {
            l.split_once(':')
                .map(|(k, v)| (k.to_lowercase(), v.trim().to_owned()))
        })
        .collect();
    let (body, chunks) = if headers
        .iter()
        .any(|(k, v)| k == "transfer-encoding" && v.eq_ignore_ascii_case("chunked"))
    {
        chunked(&wire[split + 4..])?
    } else {
        (wire[split + 4..].to_vec(), Vec::new())
    };
    Ok(Response {
        wire,
        status,
        headers,
        body,
        chunks,
    })
}

fn request(
    address: SocketAddr,
    method: &str,
    path: &str,
    original: bool,
) -> Result<Response, String> {
    if !address.ip().is_loopback() {
        return Err("Fixture address must be loopback".into());
    }
    let mut socket = TcpStream::connect(address).map_err(|e| e.to_string())?;
    socket
        .set_read_timeout(Some(Duration::from_secs(20)))
        .map_err(|e| e.to_string())?;
    write!(socket,"{method} {path} HTTP/1.1\r\nHost: {address}\r\nx-product-final-variant: {}\r\nConnection: close\r\n\r\n",if original{"original"}else{"rust"}).map_err(|e|e.to_string())?;
    let mut bytes = Vec::new();
    socket.read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    decode(bytes)
}

struct Check<'a> {
    name: &'a str,
    method: &'a str,
    path: &'a str,
    original: bool,
    expected_status: u16,
    expected_body: &'a [u8],
    expected_chunk_max: Option<usize>,
}

fn check(evidence: &Path, address: SocketAddr, case: Check<'_>) -> Result<String, String> {
    let Check {
        name,
        method,
        path,
        original,
        expected_status,
        expected_body,
        expected_chunk_max,
    } = case;
    let response = request(address, method, path, original)?;
    fs::write(evidence.join(format!("{name}.http")), &response.wire).map_err(|e| e.to_string())?;
    if response.status != expected_status || response.body != expected_body {
        return Err(format!(
            "{name}: status {} expected {expected_status}, body equality {}, actual bytes {} expected {}",
            response.status,
            response.body == expected_body,
            response.body.len(),
            expected_body.len()
        ));
    }
    if let Some(max) = expected_chunk_max
        && (response.chunks.is_empty()
            || response.chunks.iter().any(|s| *s > max)
            || (max == 1 && response.chunks.iter().any(|s| *s != 1)))
    {
        return Err(format!("{name}: unexpected native HTTP chunk sizes"));
    }
    let mime = response
        .headers
        .iter()
        .find(|(k, _)| k == "content-type")
        .map(|(_, v)| v.as_str())
        .unwrap_or_default();
    Ok(format!(
        "{{\"name\":{name:?},\"status\":{},\"bodyBytes\":{},\"wireBytes\":{},\"exactBodyMatch\":true,\"mime\":{mime:?},\"chunkCount\":{},\"chunkMin\":{},\"chunkMax\":{}}}",
        response.status,
        response.body.len(),
        response.wire.len(),
        response.chunks.len(),
        response.chunks.iter().min().unwrap_or(&0),
        response.chunks.iter().max().unwrap_or(&0)
    ))
}

fn run() -> Result<(), String> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if !matches!(args.len(), 2 | 5) {
        return Err("Usage: fixture-check <workspace> <owned evidence root> [<release package> <fixture URL> <evidence name>]".into());
    }
    let root = PathBuf::from(&args[0])
        .canonicalize()
        .map_err(|e| e.to_string())?;
    let owner = PathBuf::from(&args[1])
        .canonicalize()
        .map_err(|e| e.to_string())?;
    if !owner.starts_with(root.join("rust/verification/product-final")) {
        return Err("Evidence must remain in the owned directory".into());
    }
    let package = if args.len() == 5 {
        let path = PathBuf::from(&args[2])
            .canonicalize()
            .map_err(|e| e.to_string())?;
        if !path.starts_with(root.join("rust/dist")) {
            return Err("Release package must remain in rust/dist".into());
        }
        Some(path)
    } else {
        None
    };
    let url = if args.len() == 5 {
        args[3]
            .to_str()
            .ok_or("Fixture URL must be UTF-8")?
            .to_owned()
    } else {
        fs::read_to_string(owner.join("live/fixture-url.txt")).map_err(|e| e.to_string())?
    };
    let address = url
        .trim()
        .strip_prefix("http://")
        .ok_or("Invalid fixture URL")?
        .parse::<SocketAddr>()
        .map_err(|e| e.to_string())?;
    let name = if args.len() == 5 {
        args[4].to_str().ok_or("Evidence name must be UTF-8")?
    } else {
        "native-listener"
    };
    if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
        return Err("Evidence name must contain only letters, digits or hyphens".into());
    }
    let evidence = owner.join("evidence").join(name);
    fs::create_dir_all(&evidence).map_err(|e| e.to_string())?;
    let mut results = Vec::new();
    for (name, method, path, original, status, body) in [
        (
            "health",
            "GET",
            "/__fixture/health",
            false,
            200,
            b"Local product fixture listener".as_slice(),
        ),
        (
            "api-denied",
            "POST",
            "/api/generate",
            false,
            503,
            b"Unconfigured API request denied by private fixture listener".as_slice(),
        ),
        (
            "traversal-denied",
            "GET",
            "/../outside-test.html",
            true,
            404,
            b"Not found".as_slice(),
        ),
        (
            "rust-reference-denied",
            "GET",
            "/rust/RULES.md",
            true,
            404,
            b"Not found".as_slice(),
        ),
    ] {
        results.push(check(
            &evidence,
            address,
            Check {
                name,
                method,
                path,
                original,
                expected_status: status,
                expected_body: body,
                expected_chunk_max: None,
            },
        )?);
    }
    let site = package.as_ref().map_or_else(
        || root.join("rust/dist/browser-final-compiled"),
        |p| p.join("site"),
    );
    let offline = package.as_ref().map_or_else(
        || root.join("rust/web-product/offline-dist"),
        |p| p.join("offline"),
    );
    for (name, path, original, file) in [
        (
            "compiled-loader",
            "/wasm/boot.js",
            false,
            site.join("wasm/boot.js"),
        ),
        (
            "compiled-generator",
            "/generator/",
            false,
            site.join("generator/index.html"),
        ),
        (
            "original-generator",
            "/generator/",
            true,
            root.join("generator/index.html"),
        ),
        (
            "packaged-offline",
            "/offline/",
            false,
            offline.join("index.html"),
        ),
    ] {
        let body = fs::read(file).map_err(|e| e.to_string())?;
        results.push(check(
            &evidence,
            address,
            Check {
                name,
                method: "GET",
                path,
                original,
                expected_status: 200,
                expected_body: &body,
                expected_chunk_max: None,
            },
        )?);
    }
    for (name, size) in [
        ("generator-native-sse-onebyte", 1),
        ("generator-native-sse-final-buffer", 13),
        ("lint-native-sse-onebyte", 1),
    ] {
        let body = fs::read(
            owner
                .join("inputs/responses")
                .join(name)
                .join("response.sse"),
        )
        .map_err(|e| e.to_string())?;
        results.push(check(
            &evidence,
            address,
            Check {
                name,
                method: "GET",
                path: &format!("/__fixture/stream/{name}"),
                original: false,
                expected_status: 200,
                expected_body: &body,
                expected_chunk_max: Some(size),
            },
        )?);
    }
    let report = format!(
        "{{\"schema\":\"krds/product-final-native-listener@1\",\"checks\":{},\"passed\":true,\"results\":[{}]}}\n",
        results.len(),
        results.join(",")
    );
    fs::write(evidence.join("summary.json"), &report).map_err(|e| e.to_string())?;
    print!("{report}");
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
    fn chunk_boundaries_preserve_actual_utf8_bytes() {
        let expected = "한국😀".as_bytes();
        let mut wire = Vec::new();
        for byte in expected {
            wire.extend_from_slice(b"1\r\n");
            wire.push(*byte);
            wire.extend_from_slice(b"\r\n");
        }
        wire.extend_from_slice(b"0\r\n\r\n");
        let (body, sizes) = chunked(&wire).unwrap();
        assert_eq!(body, expected);
        assert_eq!(sizes, vec![1; expected.len()]);
    }
    #[test]
    fn truncated_and_malformed_chunks_return_errors() {
        assert!(chunked(b"x\r\nabc\r\n0\r\n\r\n").is_err());
        assert!(chunked(b"4\r\nabc\r\n").is_err());
        assert!(chunked(b"1\r\naXX").is_err());
    }
    #[test]
    fn http_body_bytes_do_not_require_unicode_decoding() {
        let parsed=decode(b"HTTP/1.1 200 OK\r\nContent-Type: application/wasm\r\nContent-Length: 3\r\n\r\n\xff\x00\xfe".to_vec()).unwrap();
        assert_eq!(parsed.body, vec![255, 0, 254]);
        assert_eq!(parsed.status, 200);
    }
}
