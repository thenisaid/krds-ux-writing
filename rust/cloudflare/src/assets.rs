//! Static routing stays in Rust; the official ASSETS binding serves bytes/MIME.
use worker::{Env, Headers, Request, RequestInit, Response, Result};

pub(crate) const SECURITY_HEADERS: [(&str, &str); 4] = [
    ("X-Frame-Options", "DENY"),
    ("X-Content-Type-Options", "nosniff"),
    ("Referrer-Policy", "strict-origin-when-cross-origin"),
    (
        "Permissions-Policy",
        "geolocation=(), microphone=(), camera=()",
    ),
];

pub(crate) fn security_headers(headers: &Headers) -> Result<()> {
    for (name, value) in SECURITY_HEADERS {
        headers.set(name, value)?;
    }
    Ok(())
}

/// Fetch already normalizes URL dot segments. Preserve the native site's
/// prefix, repeated-separator and directory-index routing without HTML redirects.
fn asset_path(path: &str) -> String {
    let path = path
        .strip_prefix("/krds-ux-writing")
        .filter(|rest| rest.is_empty() || rest.starts_with('/'))
        .unwrap_or(path);
    let trailing = path.ends_with('/');
    let parts: Vec<_> = path.split('/').filter(|part| !part.is_empty()).collect();
    let mut path = format!("/{}", parts.join("/"));
    let last = parts.last().copied().unwrap_or("");
    let extension = last.rfind('.').is_some_and(|at| at > 0);
    if path == "/" {
        path.push_str("index.html");
    } else if trailing || !extension {
        path.push_str("/index.html");
    }
    path
}

pub(crate) async fn serve(request: Request, env: &Env) -> Result<Response> {
    let mut url = request.url()?;
    let requested = request.path();
    let fallback = asset_path(&requested);
    // The manifest can contain extensionless files. Prefer their actual bytes
    // before applying the directory-index route to an absent exact asset.
    let exact = (!requested.ends_with('/') && fallback != "/index.html")
        .then(|| fallback.strip_suffix("/index.html"))
        .flatten();
    url.set_path(exact.unwrap_or(&fallback));
    let mut init = RequestInit::new();
    init.with_method(request.method())
        .with_headers(request.headers().clone());
    // The ASSETS binding only accepts GET/HEAD; forwarding other methods
    // preserves its documented status behavior without making network calls.
    let rewritten = Request::new_with_init(url.as_str(), &init)?;
    let mut response = env.service("ASSETS")?.fetch_request(rewritten).await?;
    if response.status_code() == 404 && exact.is_some() {
        url.set_path(&fallback);
        let rewritten = Request::new_with_init(url.as_str(), &init)?;
        response = env.service("ASSETS")?.fetch_request(rewritten).await?;
    }
    let headers = Headers::new();
    for (name, value) in response.headers().entries() {
        headers.set(&name, &value)?;
    }
    security_headers(&headers)?;
    Ok(response.with_headers(headers))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn root_generator_nested_and_prefix_paths_share_directory_indexes() {
        for (input, expected) in [
            ("/", "/index.html"),
            ("/generator", "/generator/index.html"),
            ("/generator/", "/generator/index.html"),
            ("/principles/structure", "/principles/structure/index.html"),
            ("/krds-ux-writing", "/index.html"),
            ("/krds-ux-writing/generator/", "/generator/index.html"),
            (
                "/krds-ux-writing/dictionary/full.html",
                "/dictionary/full.html",
            ),
            (
                "/krds-ux-writing/wasm/krds_web_bg.wasm",
                "/wasm/krds_web_bg.wasm",
            ),
            ("//generator//", "/generator/index.html"),
            (
                "/krds-ux-writing-other/",
                "/krds-ux-writing-other/index.html",
            ),
        ] {
            assert_eq!(asset_path(input), expected, "{input}");
        }
    }

    #[test]
    fn unicode_and_encoded_paths_are_not_decoded_or_reinterpreted() {
        assert_eq!(asset_path("/서울😀/안내.html"), "/서울😀/안내.html");
        assert_eq!(
            asset_path("/dictionary/%2Fserver.js"),
            "/dictionary/%2Fserver.js"
        );
        assert_eq!(asset_path("/file.html/"), "/file.html/index.html");
        assert_eq!(asset_path("/.env"), "/.env/index.html");
    }
}
