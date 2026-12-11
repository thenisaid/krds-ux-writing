#[tokio::main]
async fn main() {
    if let Err(error) = krds_http_host::serve_from_environment().await {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
