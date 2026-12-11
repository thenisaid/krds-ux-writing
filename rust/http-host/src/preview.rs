//! Local Rust replacement for the documented Python static preview command.
#![forbid(unsafe_code)]
use std::net::SocketAddr;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let values = krds_http_host::settings::load();
    let root = krds_http_host::asset_root(&values)?;
    let port = values
        .get("PORT")
        .and_then(|value| value.parse().ok())
        .unwrap_or(8300);
    let app = axum::Router::new().fallback_service(tower_http::services::ServeDir::new(root));
    let listener = tokio::net::TcpListener::bind(SocketAddr::from(([127, 0, 0, 1], port))).await?;
    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}
