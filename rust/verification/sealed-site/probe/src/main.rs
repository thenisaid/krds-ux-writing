//! The reviewed in-memory reproduction with rejected selections also reported.
//! No environment loading, listener, credential or upstream request is involved.
use krds_generation_core::port::{Config, HttpOutput, Platform, Runtime};
use serde_json::json;
use std::{collections::HashMap, path::PathBuf};

#[tokio::main]
async fn main() -> Result<(), String> {
    let mut args = std::env::args_os().skip(1);
    let source = PathBuf::from(args.next().ok_or("source root")?);
    let product = PathBuf::from(args.next().ok_or("product root")?);
    let mut observations = Vec::new();
    for (label, root) in [
        ("pinned-product-site", product),
        ("original-source-root", source),
    ] {
        let values = HashMap::from([(
            "KRDS_ASSET_ROOT".to_string(),
            root.to_string_lossy().into_owned(),
        )]);
        let selected = match krds_http_host::asset_root(&values) {
            Ok(root) => root,
            Err(error) => {
                observations.push(json!({"variant":label,"accepted":false,"error":error}));
                continue;
            }
        };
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
            let output = runtime
                .handle(json!({"method":"GET", "path":path, "headers":{}}))
                .await;
            let (status, bytes) = match output {
                HttpOutput::Static { status, bytes, .. } => (status, bytes),
                HttpOutput::Answer(answer) => (answer.status, answer.body.into_bytes()),
                HttpOutput::Stream { .. } => return Err("Static probe generated a stream".into()),
            };
            observations.push(json!({"variant":label,"accepted":true,"path":path,"status":status,"bytes":bytes.len()}));
        }
    }
    println!(
        "{}",
        serde_json::to_string_pretty(
            &json!({"observations":observations,"listeners_opened":0,"upstream_calls":0})
        )
        .map_err(|error| error.to_string())?
    );
    Ok(())
}
