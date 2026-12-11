//! Independent pure Rust preview/verification server; no source-language child.
#[tokio::main]
async fn main() {
    if let Err(error) = krds_http_host::serve_from_environment().await {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
