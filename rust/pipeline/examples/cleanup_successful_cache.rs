//! Remove only reproducible caches of measured successful owned runs.
use krds_pipeline::{Result, files};
use serde_json::{Value, json};
use std::{fs, path::Path};

fn run() -> Result<Value> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let (base, runs) = args
        .split_first()
        .ok_or("usage: cleanup_successful_cache OWNED_TARGET RUN...")?;
    let base = fs::canonicalize(base).map_err(|e| e.to_string())?;
    if !base.ends_with(Path::new("rust/pipeline/target")) || runs.is_empty() {
        return Err(
            "cleanup requires the owned pipeline target and explicit successful run names".into(),
        );
    }
    let mut records = Vec::new();
    for name in runs {
        let name = Path::new(name);
        if !files::safe_relative(name) || name.components().count() != 1 {
            return Err("unsafe cache run name".into());
        }
        let run = base.join(name);
        let mut qualified = false;
        for report in [
            "release.json",
            "platform.json",
            "desktop.json",
            "checks.json",
        ] {
            let path = run.join(report);
            if path.is_file() {
                let value: Value =
                    serde_json::from_slice(&files::read(&path)?).map_err(|e| e.to_string())?;
                qualified |= value["passed"] == true
                    && (report != "checks.json" || value["profile_complete"] == true);
            }
        }
        if !qualified {
            return Err("a measured successful run report is required before cache cleanup".into());
        }
        let mut removed = Vec::new();
        for relative in ["cargo-target", "workspace/rust/release/target"] {
            let cache = run.join(relative);
            if !cache.exists() {
                continue;
            }
            let meta = fs::symlink_metadata(&cache).map_err(|e| e.to_string())?;
            if !meta.is_dir()
                || meta.file_type().is_symlink()
                || fs::canonicalize(&cache).map_err(|e| e.to_string())? != cache
            {
                return Err("cache cleanup refuses directory aliases".into());
            }
            fs::remove_dir_all(&cache).map_err(|e| e.to_string())?;
            removed.push(cache);
        }
        if removed.is_empty() {
            return Err("no reproducible cache at the explicitly owned run".into());
        }
        records.push(json!({"run":run,"removed":removed,"retained":"all sources, reports, captured process streams, produced products and archives"}));
    }
    Ok(json!({"schema":"krds/owned-successful-cache-cleanup@1","passed":true,"runs":records}))
}

fn main() -> std::process::ExitCode {
    match run() {
        Ok(report) => {
            println!("{report}");
            std::process::ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            std::process::ExitCode::from(2)
        }
    }
}
