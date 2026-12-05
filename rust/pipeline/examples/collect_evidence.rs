//! Losslessly collect measured reports without publishing caches or fixtures.
use krds_pipeline::{Result, files};
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, path::Path};

fn collect_directory(
    base: &Path,
    directory: &Path,
    view: &Path,
    records: &mut BTreeMap<String, Value>,
) -> Result<()> {
    if !directory.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(directory).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        let metadata = fs::symlink_metadata(&path).map_err(|e| e.to_string())?;
        if metadata.file_type().is_symlink() {
            return Err("report collection refuses symlinks".into());
        }
        if !metadata.is_file()
            || !matches!(
                path.extension().and_then(|p| p.to_str()),
                Some("json" | "stdout" | "stderr" | "sha256")
            )
            || path.file_name().is_some_and(|p| p == ".rustc_info.json")
        {
            continue;
        }
        let name = files::p(path.strip_prefix(base).map_err(|e| e.to_string())?)?;
        let bytes = files::read(&path)?;
        let sha = files::hash(&bytes);
        let object = view.join("objects").join(&sha);
        if object.exists() {
            if files::read(&object)? != bytes {
                return Err("report object collision".into());
            }
        } else {
            files::create(&object, &bytes)?;
        }
        records.insert(
            name,
            json!({"bytes":bytes.len(),"sha256":sha,"mode":files::mode(&path)?}),
        );
    }
    Ok(())
}

fn run() -> Result<Value> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() != 3 && args.len() != 4 {
        return Err(
            "usage: collect_evidence OWNED_TARGET NEW_VIEW NEW_ARCHIVE [PREVIOUS_VIEW]".into(),
        );
    }
    let base = fs::canonicalize(&args[0]).map_err(|e| e.to_string())?;
    let view = files::reserve(Path::new(&args[1]))?;
    let mut records = BTreeMap::new();
    collect_directory(&base, &base, &view, &mut records)?;
    for entry in fs::read_dir(&base).map_err(|e| e.to_string())? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.join("commands.json").is_file()
            || path.join("staging.json").is_file()
            || path.join("replay.json").is_file()
        {
            collect_directory(&base, &path, &view, &mut records)?;
            for name in ["reports", "anchors", "public", "internal"] {
                let at = path.join(name);
                if name == "public" || name == "internal" {
                    let manifest = at.join("release-manifest.json");
                    if manifest.is_file() {
                        let bytes = files::read(&manifest)?;
                        let sha = files::hash(&bytes);
                        let object = view.join("objects").join(&sha);
                        if !object.exists() {
                            files::create(&object, &bytes)?;
                        }
                        records.insert(files::p(manifest.strip_prefix(&base).map_err(|e| e.to_string())?)?,
                            json!({"bytes":bytes.len(),"sha256":sha,"mode":files::mode(&manifest)?}));
                    }
                } else {
                    collect_directory(&base, &at, &view, &mut records)?;
                }
            }
        }
    }
    // The default fresh reference output is one level below this parent.
    let defaults = base.join("reference-tests");
    if defaults.is_dir() {
        for entry in fs::read_dir(defaults).map_err(|e| e.to_string())? {
            let path = entry.map_err(|e| e.to_string())?.path();
            if path.join("commands.json").is_file() {
                collect_directory(&base, &path, &view, &mut records)?;
            }
        }
    }
    let previous_index_sha256 = if let Some(previous) = args.get(3) {
        let bytes = files::read(&Path::new(previous).join("index.json"))?;
        let index: Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        if index["schema"] != "krds/pipeline-evidence@1" || !index["files"].is_object() {
            return Err("previous measured evidence index has the wrong schema".into());
        }
        records.retain(|name, record| index["files"].get(name) != Some(record));
        let used: std::collections::BTreeSet<_> = records
            .values()
            .filter_map(|value| value["sha256"].as_str())
            .collect();
        for entry in fs::read_dir(view.join("objects")).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            let name = entry.file_name();
            let name = name
                .to_str()
                .ok_or("evidence object name is not a digest")?;
            if name.len() != 64
                || !name.bytes().all(|b| b.is_ascii_hexdigit())
                || !entry.file_type().map_err(|e| e.to_string())?.is_file()
            {
                return Err("unexpected file in the exclusively owned evidence view".into());
            }
            if !used.contains(name) {
                fs::remove_file(entry.path()).map_err(|e| e.to_string())?;
            }
        }
        Some(files::hash(&bytes))
    } else {
        None
    };
    if records.is_empty() {
        return Err("empty measured report archive refused".into());
    }
    let count = records.len();
    files::json(
        &view.join("index.json"),
        &json!({"schema":"krds/pipeline-evidence@1",
        "source":base,"files":records,"decode":"Each original path is the exact bytes at objects/<sha256>; duplicate output streams share a verified object. Modes are retained in the index.",
        "previous_index_sha256":previous_index_sha256,
        "excluded":"runtime binaries, downloaded tools, caches, node_modules, source/workspace/reference trees and browser state"}),
    )?;
    let archive = files::archive(&view, Path::new(&args[2]))?;
    Ok(json!({"record_files":count,"archive":archive,"passed":true}))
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
