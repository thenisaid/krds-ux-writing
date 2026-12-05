//! Characterization runner; excluded from the product package.
use std::io::{Read, Write};
use std::path::Path;

fn main() {
    let mut input = String::new();
    if let Err(error) = std::io::stdin().read_to_string(&mut input) {
        eprintln!("{error}");
        std::process::exit(2);
    }
    let input: serde_json::Value = match serde_json::from_str(&input) {
        Ok(input) => input,
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(2);
        }
    };
    let tool = input["tool"].as_str().unwrap_or("");
    let args = input["argv"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|value| value.as_str().map(str::to_owned))
        .collect::<Vec<_>>();
    let root = Path::new(input["root"].as_str().unwrap_or("."));
    let mut download = input
        .get("download")
        .cloned()
        .unwrap_or_else(|| serde_json::json!({}));
    download["$callbackFrames"] = serde_json::json!([
        "EventEmitter.emit (node:events:519:28)",
        format!(
            "{}/characterization/preload.cjs:23:16",
            env!("CARGO_MANIFEST_DIR")
        ),
        "node:internal/process/task_queues:149:7",
        "AsyncResource.runInAsyncScope (node:async_hooks:214:14)",
        "AsyncResource.runMicrotask (node:internal/process/task_queues:146:8)",
        "process.processTicksAndRejections (node:internal/process/task_queues:103:5)",
    ]);
    let result = krds_tools_core::run_tool_with_inputs(
        tool,
        &args,
        root,
        input["date"].as_str().unwrap_or("2026-12-05"),
        Some(download),
    );
    match result {
        Ok((stdout, stderr, code)) => {
            let _ = std::io::stdout().write_all(stdout.as_bytes());
            let _ = std::io::stderr().write_all(stderr.as_bytes());
            std::process::exit(code);
        }
        Err(error) => {
            let diagnostic = krds_tools_core::diagnostics::uncaught(tool, root, &error);
            let _ = std::io::stderr().write_all(diagnostic.as_bytes());
            std::process::exit(1);
        }
    }
}
