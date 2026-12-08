use krds_generation_core::port::{ApiEngine, Platform};
use serde_json::{Value, json};
use std::io::{self, BufRead};

#[tokio::main]
async fn main() {
    let args = std::env::args_os().skip(1).collect::<Vec<_>>();
    if args.first().is_some_and(|arg| arg == "npm") {
        let result = npm_args(&args[1..]);
        match result {
            Ok(value) => println!("{value}"),
            Err(error) => {
                eprintln!("{error}");
                std::process::exit(1);
            }
        }
        return;
    }
    if args.first().is_some_and(|arg| arg == "reference-config") {
        match reference_args(&args[1..]) {
            Ok(value) => println!("{value}"),
            Err(error) => {
                eprintln!("{error}");
                std::process::exit(1);
            }
        }
        return;
    }
    let callbacks = args.len() == 1 && args[0] == "callbacks";
    if !args.is_empty() && !callbacks {
        eprintln!(
            "krds-upstream-qualification [callbacks | npm --source <path> --out <new directory> [--build-target <cache>] | reference-config --source <path> --out <new directory>]"
        );
        std::process::exit(1);
    }
    for line in io::stdin().lock().lines() {
        let result = match line {
            Ok(line) if callbacks => serde_json::from_str(&line)
                .map_err(|error| error.to_string())
                .and_then(krds_upstream_qualification::callback_probe::run),
            Ok(line) => run(&line).await,
            Err(error) => Err(error.to_string()),
        };
        match result {
            Ok(value) => println!("{value}"),
            Err(error) => {
                eprintln!("{error}");
                std::process::exit(1);
            }
        }
    }
}

fn reference_args(args: &[std::ffi::OsString]) -> Result<Value, String> {
    let mut source = None;
    let mut out = None;
    for pair in args.chunks(2) {
        if pair.len() != 2 {
            return Err("reference-config requires explicit path arguments".into());
        }
        let path = std::path::Path::new(&pair[1]);
        if pair[0] == "--source" && source.is_none() {
            source = Some(path);
        } else if pair[0] == "--out" && out.is_none() {
            out = Some(path);
        } else {
            return Err("unknown or duplicated reference-config argument".into());
        }
    }
    krds_upstream_qualification::reference_config::run(
        source.ok_or("missing --source")?,
        out.ok_or("missing --out")?,
    )
}

fn npm_args(args: &[std::ffi::OsString]) -> Result<Value, String> {
    let mut source = None;
    let mut out = None;
    let mut target = None;
    for pair in args.chunks(2) {
        if pair.len() != 2 {
            return Err("npm qualification requires explicit path arguments".into());
        }
        let path = std::path::Path::new(&pair[1]);
        if pair[0] == "--source" && source.is_none() {
            source = Some(path);
        } else if pair[0] == "--out" && out.is_none() {
            out = Some(path);
        } else if pair[0] == "--build-target" && target.is_none() {
            target = Some(path);
        } else {
            return Err("unknown or duplicated npm qualification argument".into());
        }
    }
    krds_upstream_qualification::npm_verify::run(
        source.ok_or("missing --source")?,
        out.ok_or("missing --out")?,
        target,
    )
}

async fn run(line: &str) -> Result<Value, String> {
    let value: Value = serde_json::from_str(line).map_err(|error| error.to_string())?;
    let platform = match value["platform"].as_str() {
        Some("vercel") => Platform::Vercel,
        Some("cloudflare") => Platform::Cloudflare,
        _ => return Err("upstream case requires an explicit edge platform".into()),
    };
    let id = value["id"].clone();
    let answer = ApiEngine::scenario(platform, value["input"].clone()).await;
    Ok(match answer {
        Ok(value) => json!({"id":id,"value":value}),
        Err(error) => json!({"id":id,"error":error}),
    })
}
