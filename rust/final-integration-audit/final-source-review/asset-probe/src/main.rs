//! In-memory static dispatch only: no listener, upstream request or environment load.
use krds_generation_core::port::{Config, HttpOutput, Platform, Runtime};
use serde_json::json;
use std::{collections::HashMap, path::PathBuf};

#[tokio::main]
async fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let source = PathBuf::from(args.next().ok_or("source root")?);
    let product = PathBuf::from(args.next().ok_or("product root")?);
    let mut observations = Vec::new();
    for (label, root) in [("pinned-product-site", product), ("original-source-root", source.clone())] {
        let values = HashMap::from([("KRDS_ASSET_ROOT".to_string(), root.to_string_lossy().into_owned())]);
        let selected = krds_http_host::asset_root(&values)?;
        let runtime = Runtime::new(Config {
            platform: Platform::Native,
            api_base: "http://127.0.0.1:1/v1".into(),
            api_key: String::new(),
            endpoint: "http://127.0.0.1:1/v1/messages".into(),
            ollama_url: String::new(),
            ollama_model: String::new(),
            kv_url: String::new(),
            kv_token: String::new(),
            insecure_tls: false,
            lan_origin: None,
            assets: selected.clone(),
        })?;
        for path in ["/generator/app.js", "/krds-lint.js", "/index.html"] {
            let output = runtime.handle(json!({"method":"GET", "path":path, "headers":{}})).await;
            let (status, bytes, mime) = match output {
                HttpOutput::Static { status, bytes, headers } => (status, bytes, headers["Content-Type"].clone()),
                HttpOutput::Answer(answer) => (answer.status, answer.body.into_bytes(), answer.headers["Content-Type"].clone()),
                HttpOutput::Stream { .. } => return Err("Static probe unexpectedly generated a stream".into()),
            };
            let original = std::fs::read(source.join(path.trim_start_matches('/'))).map_err(|e| e.to_string())?;
            observations.push(json!({"variant":label,"asset_root":selected,"rust_asset_manifest":selected.join("rust-assets.json").is_file(),
                                     "path":path,"status":status,"content_type":mime,"bytes":bytes.len(),
                                     "matches_unchanged_original_bytes":bytes == original}));
        }
    }
    println!("{}", serde_json::to_string_pretty(&json!({"observations":observations,"listeners_opened":0,"upstream_calls":0})).map_err(|e| e.to_string())?);
    Ok(())
}
