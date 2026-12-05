//! The official Vercel Rust runtime adapts the same gated Axum API.
#![forbid(unsafe_code)]
use krds_generation_core::port::{Config, Platform};
use tower::Layer;

#[tokio::main]
async fn main() -> Result<(), vercel_runtime::Error> {
    let router = krds_vercel::router(Config::from_env(Platform::Vercel))?;
    vercel_runtime::run(vercel_runtime::axum::VercelLayer::new().layer(router)).await
}
