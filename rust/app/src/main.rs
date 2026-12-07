#[path = "units/native_host.rs"]
mod native_host;
mod replay_accounting;

#[tokio::main]
async fn main() {
    if let Err(error) =
        replay_accounting::register(std::env::var_os("RUST_ANYTHING_FALLBACK_LOG").as_deref())
    {
        eprintln!("fallback measurement: {error}");
        std::process::exit(1);
    }
    if let Err(error) = native_host::serve().await {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
