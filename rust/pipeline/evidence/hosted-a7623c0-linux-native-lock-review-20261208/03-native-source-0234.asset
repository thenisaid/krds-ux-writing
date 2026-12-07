//! Axum transport for the pure Rust generation/runtime engine.
#![forbid(unsafe_code)]
use axum::body::Body;
use axum::extract::{ConnectInfo, Request, State};
use axum::http::{HeaderName, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use krds_generation_core::port::{Config, HttpOutput, Runtime};
use serde_json::json;
use std::net::SocketAddr;
use std::sync::Arc;

use crate::settings;

/// Preserve native dotenv/configuration behavior while serving only the Rust
/// product bundle. The source-language reference tree is never a fallback.
pub fn native_configuration() -> Result<Config, String> {
    let values = settings::load();
    let mut config = Config::from_env(krds_generation_core::port::Platform::Native);
    config.api_base = settings::value(
        &values,
        "ANTHROPIC_BASE_URL",
        "https://api.anthropic.com/v1",
    );
    config.api_key = values.get("ANTHROPIC_API_KEY").cloned().unwrap_or_default();
    config.endpoint =
        krds_generation_core::port::shared::build_api_endpoint(json!(config.api_base))?
            .as_str()
            .unwrap_or("")
            .to_owned();
    config.ollama_url = values
        .get("OLLAMA_URL")
        .cloned()
        .map(|value| settings::trim(&value).into())
        .unwrap_or_default();
    config.ollama_model = settings::value(&values, "OLLAMA_MODEL", "exaone3.5:32b");
    config.insecure_tls = values
        .get("ALLOW_INSECURE_TLS")
        .is_some_and(|value| value == "true");
    config.lan_origin = settings::lan_ip()
        .map(|ip| format!("http://{ip}:{}", settings::value(&values, "PORT", "3000")));
    config.assets = asset_root(&values)?;
    Ok(config)
}

pub fn asset_root(
    values: &std::collections::HashMap<String, String>,
) -> Result<std::path::PathBuf, String> {
    let root = if let Some(root) = values.get("KRDS_ASSET_ROOT") {
        std::path::PathBuf::from(root)
    } else if let Some(root) = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|path| path.join("site")))
        && root.join("rust-assets.json").is_file()
    {
        root
    } else {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../dist/site");
        if !root.join("rust-assets.json").exists() {
            return Err(
                "Rust 웹 산출물이 없습니다. rust/build.sh --out rust/dist/product로 빌드하거나 KRDS_ASSET_ROOT를 지정해 주세요."
                    .into(),
            );
        }
        root
    };
    let root = root.canonicalize().map_err(|error| error.to_string())?;
    krds_package::verify_site(&root)?;
    Ok(root)
}

pub fn router(config: Config) -> Result<axum::Router, String> {
    let runtime = Arc::new(Runtime::new(config)?);
    Ok(axum::Router::new().fallback(route).with_state(runtime))
}

async fn route(State(runtime): State<Arc<Runtime>>, req: Request) -> Response {
    handle(req, &runtime).await
}

pub async fn handle(req: Request, runtime: &Runtime) -> Response {
    let (parts, body) = req.into_parts();
    let ip = parts
        .extensions
        .get::<ConnectInfo<SocketAddr>>()
        .map(|peer| peer.0.ip().to_string())
        .unwrap_or_else(|| "unknown".into());
    let mut headers = serde_json::Map::new();
    for name in parts.headers.keys() {
        let values = parts
            .headers
            .get_all(name)
            .iter()
            // Node's incoming headers and Fetch's Headers expose each byte as
            // Latin-1. HeaderValue::to_str would silently discard non-ASCII IPs.
            .map(|value| {
                value
                    .as_bytes()
                    .iter()
                    .copied()
                    .map(char::from)
                    .collect::<String>()
            })
            .collect::<Vec<_>>();
        headers.insert(name.to_string(), json!(values.join(", ")));
    }
    let mut description = json!({
        "method": parts.method.as_str(),
        "path": parts.uri.path_and_query().map_or("/", |path| path.as_str()),
        "headers": headers, "ip": ip,
    });
    let output = match runtime.begin(&description).await {
        Err(answer) => answer,
        Ok(authorized) => {
            // Original Origin/rate/preflight/static checks precede body
            // subscription. Accepted native bodies retain their unbounded size.
            let bytes = match axum::body::to_bytes(body, usize::MAX).await {
                Ok(bytes) => bytes,
                Err(_)
                    if runtime.config.platform == krds_generation_core::port::Platform::Native =>
                {
                    // A malformed HTTP body retains the existing transport
                    // rejection. Malformed complete JSON uses the app error below.
                    return StatusCode::BAD_REQUEST.into_response();
                }
                Err(_) => {
                    // Fetch Request.json rejection is a null/invalid payload in
                    // the original platform handler, with its JSON/CORS response.
                    description["body"] = json!("");
                    let answer = runtime.finish(description, authorized);
                    return into_response(answer);
                }
            };
            // TextDecoder UTF-8 replacement and initial BOM consumption remain
            // unchanged, including codepoints split across transport byte frames.
            let (text, _) = encoding_rs::UTF_8.decode_with_bom_removal(&bytes);
            description["body"] = json!(text);
            description["bodyDecoded"] = json!(true);
            runtime.finish(description, authorized)
        }
    };
    into_response(output)
}

fn into_response(output: HttpOutput) -> Response {
    let (status, headers, body) = match output {
        HttpOutput::Answer(answer) => (answer.status, answer.headers, Body::from(answer.body)),
        HttpOutput::Static {
            status,
            headers,
            bytes,
        } => (status, headers, Body::from(bytes)),
        HttpOutput::Stream { answer, receiver } => (
            answer.status,
            answer.headers,
            Body::from_stream(tokio_stream::wrappers::UnboundedReceiverStream::new(
                receiver,
            )),
        ),
    };
    let mut response = Response::new(body);
    *response.status_mut() =
        StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    if let Some(headers) = headers.as_object() {
        for (name, value) in headers {
            if let (Ok(name), Some(value)) = (HeaderName::try_from(name), value.as_str())
                && let Ok(value) = HeaderValue::from_str(value)
            {
                response.headers_mut().insert(name, value);
            }
        }
    }
    response
}

/// Shared native entry point used by the independently packaged service.
pub async fn serve_from_environment() -> Result<(), Box<dyn std::error::Error>> {
    use axum::serve::ListenerExt;
    use krds_generation_core::port::Platform;
    let values = settings::load();
    let platform = if values
        .get("KRDS_PLATFORM")
        .is_some_and(|value| value == "vercel")
    {
        Platform::Vercel
    } else {
        Platform::Native
    };
    let config = if platform == Platform::Native {
        native_configuration()?
    } else {
        Config::from_env(platform)
    };
    let app = router(config)?;
    let raw_port = settings::value(&values, "PORT", "3000");
    let binding = settings::binding(&raw_port, 3000)?;
    match binding {
        settings::Binding::Tcp(port) => {
            let address = if values
                .get("ALLOW_LAN_ACCESS")
                .is_some_and(|value| value == "true")
            {
                [0, 0, 0, 0]
            } else {
                [127, 0, 0, 1]
            };
            let listener = tokio::net::TcpListener::bind(SocketAddr::from((address, port))).await?;
            if platform == Platform::Native {
                print!(
                    "{}",
                    settings::startup(&values, settings::lan_ip().as_deref())
                );
            }
            let listener = listener.tap_io(|stream| {
                let _ = stream.set_nodelay(true);
            });
            axum::serve(
                listener,
                app.into_make_service_with_connect_info::<SocketAddr>(),
            )
            .with_graceful_shutdown(shutdown())
            .await?;
        }
        settings::Binding::Pipe(path) => {
            #[cfg(unix)]
            {
                let listener = tokio::net::UnixListener::bind(path)?;
                if platform == Platform::Native {
                    print!(
                        "{}",
                        settings::startup(&values, settings::lan_ip().as_deref())
                    );
                }
                axum::serve(listener, app)
                    .with_graceful_shutdown(shutdown())
                    .await?;
            }
            #[cfg(windows)]
            {
                let listener = pipes::Listener::new(path)?;
                if platform == Platform::Native {
                    print!(
                        "{}",
                        settings::startup(&values, settings::lan_ip().as_deref())
                    );
                }
                axum::serve(listener, app)
                    .with_graceful_shutdown(shutdown())
                    .await?;
            }
        }
    }
    Ok(())
}

async fn shutdown() {
    let _ = tokio::signal::ctrl_c().await;
}

#[cfg(windows)]
mod pipes {
    use tokio::net::windows::named_pipe::{NamedPipeServer, ServerOptions};
    pub struct Listener {
        path: String,
        next: Option<NamedPipeServer>,
    }
    impl Listener {
        pub fn new(path: String) -> std::io::Result<Self> {
            let server = ServerOptions::new()
                .first_pipe_instance(true)
                .create(&path)?;
            Ok(Self {
                path,
                next: Some(server),
            })
        }
    }
    impl axum::serve::Listener for Listener {
        type Io = NamedPipeServer;
        type Addr = String;
        async fn accept(&mut self) -> (Self::Io, Self::Addr) {
            loop {
                let server = match self
                    .next
                    .take()
                    .map(Ok)
                    .unwrap_or_else(|| ServerOptions::new().create(&self.path))
                {
                    Ok(server) => server,
                    Err(error) => {
                        eprintln!("{error}");
                        tokio::time::sleep(std::time::Duration::from_millis(250)).await;
                        continue;
                    }
                };
                if server.connect().await.is_ok() {
                    return (server, self.path.clone());
                }
            }
        }
        fn local_addr(&self) -> std::io::Result<Self::Addr> {
            Ok(self.path.clone())
        }
    }
}
