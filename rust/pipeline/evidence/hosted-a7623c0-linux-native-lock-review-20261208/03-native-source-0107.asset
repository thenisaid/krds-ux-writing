use serde_json::{Value, json};
use std::path::Path;

#[cfg(feature = "shell")]
pub mod shell;
#[cfg(feature = "shell")]
pub mod smoke;

pub const TITLE: &str = "KRDS UX 라이팅 검사기 (오프라인)";
pub const WIDTH: f64 = 1000.0;
pub const HEIGHT: f64 = 760.0;
pub const MIN_WIDTH: f64 = 640.0;
pub const MIN_HEIGHT: f64 = 480.0;
pub const ENTRY_URL: &str = "krds-offline://localhost/index.html";
pub const WINDOWS_ENTRY_URL: &str = "http://krds-offline.localhost/index.html";
pub const EMBEDDED_ASSET_PATHS: [&str; 5] = [
    "/index.html",
    "/dist/offline-loader.js",
    "/dist/offline-wasm-bytes.js",
    "/dist/krds_web_product.js",
    "/dist/krds_web_product_bg.wasm",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShellPlatform {
    CustomScheme,
    Windows,
}

impl ShellPlatform {
    pub const fn current() -> Self {
        if cfg!(target_os = "windows") {
            Self::Windows
        } else {
            Self::CustomScheme
        }
    }

    pub const fn entry_url(self) -> &'static str {
        match self {
            Self::CustomScheme => ENTRY_URL,
            Self::Windows => WINDOWS_ENTRY_URL,
        }
    }
}

fn normalized(path: &str) -> String {
    let absolute = path.starts_with('/');
    let mut parts = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                if parts.last().is_some_and(|p| *p != "..") {
                    parts.pop();
                } else if !absolute {
                    parts.push("..");
                }
            }
            part => parts.push(part),
        }
    }
    let mut result = if absolute { "/".into() } else { String::new() };
    result.push_str(&parts.join("/"));
    if path.ends_with('/') && !result.ends_with('/') && !result.is_empty() {
        result.push('/');
    }
    if result.is_empty() {
        ".".into()
    } else {
        result
    }
}
/// Exact original navigation predicate, including percent-encoded path behavior.
pub fn is_allowed_navigation(target: &str, entry: &Path) -> bool {
    let Ok(url) = url::Url::parse(target) else {
        return false;
    };
    url.scheme() == "file" && normalized(url.path()) == normalized(&entry.to_string_lossy())
}
/// Wry exposes the registered scheme as an HTTP origin in WebView2 navigation events.
pub fn is_allowed_shell_navigation(target: &str) -> bool {
    is_allowed_shell_navigation_for(target, ShellPlatform::current())
}

fn has_shell_origin(url: &url::Url, platform: ShellPlatform) -> bool {
    match platform {
        // Preserve the existing macOS scheme predicate exactly.
        ShellPlatform::CustomScheme => {
            url.scheme() == "krds-offline" && url.host_str() == Some("localhost")
        }
        ShellPlatform::Windows => {
            url.scheme() == "http"
                && url.host_str() == Some("krds-offline.localhost")
                && url.username().is_empty()
                && url.password().is_none()
                && url.port().is_none()
        }
    }
}

pub fn is_allowed_shell_navigation_for(target: &str, platform: ShellPlatform) -> bool {
    let Ok(url) = url::Url::parse(target) else {
        return false;
    };
    has_shell_origin(&url, platform) && url.path() == "/index.html"
}

pub fn is_allowed_shell_resource_for(target: &str, platform: ShellPlatform) -> bool {
    let Ok(url) = url::Url::parse(target) else {
        return false;
    };
    has_shell_origin(&url, platform) && EMBEDDED_ASSET_PATHS.contains(&url.path())
}
pub fn window_contract() -> Value {
    json!({"width":WIDTH as u32,"height":HEIGHT as u32,"minWidth":MIN_WIDTH as u32,"minHeight":MIN_HEIGHT as u32,"autoHideMenuBar":true,"contextIsolation":true,"nodeIntegration":false,"sandbox":true,"ipc":false,"newWindow":"deny"})
}
pub fn asset_path(root: &Path, uri: &str) -> Option<std::path::PathBuf> {
    let url = url::Url::parse(uri).ok()?;
    if url.scheme() != "krds-offline" || url.host_str() != Some("localhost") {
        return None;
    }
    let relative = url.path().trim_start_matches('/');
    if relative
        .split('/')
        .any(|p| p == ".." || p.contains('\\') || p.contains('%'))
    {
        return None;
    }
    let path = root.join(relative);
    let root = root.canonicalize().ok()?;
    let path = path.canonicalize().ok()?;
    path.starts_with(root).then_some(path)
}
pub fn mime(path: &Path) -> &'static str {
    match path.extension().and_then(|s| s.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "wasm" => "application/wasm",
        "css" => "text/css; charset=utf-8",
        "json" => "application/json; charset=utf-8",
        "png" => "image/png",
        "svg" => "image/svg+xml",
        _ => "application/octet-stream",
    }
}
pub fn characterize(input: &str) -> Result<String, String> {
    let v: Value = serde_json::from_str(input).map_err(|e| e.to_string())?;
    let output = match v["fn"].as_str().unwrap_or("") {
        "window" => window_contract(),
        "navigation" => json!(is_allowed_navigation(
            v["url"].as_str().unwrap_or(""),
            Path::new(v["entry"].as_str().unwrap_or(""))
        )),
        _ => return Err("TypeError: unknown characterization function".into()),
    };
    serde_json::to_string(&output).map_err(|e| e.to_string())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_navigation_does_not_decode_percent_encoded_paths() {
        let entry = Path::new("/기록😀/index.html");
        assert!(!is_allowed_navigation(
            "file:///%EA%B8%B0%EB%A1%9D%F0%9F%98%80/index.html",
            entry
        ));
        assert!(is_allowed_navigation(
            "file:///app/index.html?x=1#top",
            Path::new("/app/index.html")
        ));
        assert!(!is_allowed_navigation(
            "https://example.test/app/index.html",
            Path::new("/app/index.html")
        ));
    }
    #[test]
    fn custom_transport_denies_navigation_to_other_documents() {
        assert!(is_allowed_shell_navigation_for(
            ENTRY_URL,
            ShellPlatform::CustomScheme
        ));
        assert!(is_allowed_shell_navigation_for(
            "krds-offline://localhost/index.html#results",
            ShellPlatform::CustomScheme
        ));
        for target in [
            "krds-offline://localhost/index.html?q=서울😀#검사",
            "krds-offline://user@localhost/index.html",
            "krds-offline://localhost:8000/index.html",
        ] {
            assert!(is_allowed_shell_navigation_for(
                target,
                ShellPlatform::CustomScheme
            ));
        }
        for url in [
            "https://example.test/",
            "krds-offline://remote/index.html",
            "krds-offline://localhost/pkg/app.js",
            "javascript:alert(1)",
        ] {
            assert!(!is_allowed_shell_navigation_for(
                url,
                ShellPlatform::CustomScheme
            ));
        }
    }

    #[test]
    fn windows_navigation_accepts_only_the_webview2_entry_origin() {
        for target in [
            WINDOWS_ENTRY_URL,
            "http://krds-offline.localhost/index.html?q=서울😀#검사",
            "http://KRDS-OFFLINE.localhost:80/index.html",
            "http://krds-offline.localhost/dist/../index.html",
        ] {
            assert!(
                is_allowed_shell_navigation_for(target, ShellPlatform::Windows),
                "{target}"
            );
            assert!(!is_allowed_shell_navigation_for(
                target,
                ShellPlatform::CustomScheme
            ));
        }
        for target in [
            ENTRY_URL,
            "https://krds-offline.localhost/index.html",
            "http://krds-offline.localhost:8000/index.html",
            "http://user:secret@krds-offline.localhost/index.html",
            "http://krds-offline.localhost.evil.test/index.html",
            "http://krds-offline.localhost./index.html",
            "http://localhost/index.html",
            "http://krds-offline.localhost/dist/offline-loader.js",
            "http://krds-offline.localhost/%69ndex.html",
            "http://krds-offline.localhost/index.html/",
            "http://krds-offline.localhost/%2findex.html",
            "http://krds-offline.localhost/%5cindex.html",
            "http://krds-offline.localhost/%E0%A4%A/index.html",
            "data:text/html,한글😀",
            "javascript:alert(1)",
            "",
        ] {
            assert!(
                !is_allowed_shell_navigation_for(target, ShellPlatform::Windows),
                "{target}"
            );
        }
    }

    #[test]
    fn resources_are_limited_to_the_five_embedded_assets_on_each_platform() {
        for platform in [ShellPlatform::CustomScheme, ShellPlatform::Windows] {
            let origin = platform.entry_url().trim_end_matches("/index.html");
            for path in EMBEDDED_ASSET_PATHS {
                assert!(is_allowed_shell_resource_for(
                    &format!("{origin}{path}?v=서울😀"),
                    platform
                ));
            }
            for path in [
                "/favicon.ico",
                "/dist/legacy.js",
                "/dist/%6fffline-loader.js",
                "/",
            ] {
                assert!(!is_allowed_shell_resource_for(
                    &format!("{origin}{path}"),
                    platform
                ));
            }
            assert!(!is_allowed_shell_resource_for(
                "https://example.test/dist/offline-loader.js",
                platform
            ));
        }
    }
}
