mod replay_accounting;

#[tokio::main]
async fn main() {
    if let Err(error) =
        replay_accounting::register(std::env::var_os("RUST_ANYTHING_FALLBACK_LOG").as_deref())
    {
        eprintln!("fallback measurement: {error}");
        std::process::exit(1);
    }
    if let Err(error) = krds_http_host::serve_from_environment().await {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
