use crate::{Result, audit, build, manifest, verify};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

pub const HELP: &str = "KRDS native release infrastructure\n\nUsage:\n  krds-release build --source ROOT --out DIRECTORY [--internal]\n  krds-release audit --release DIRECTORY [--manifest-sha256 HASH] [--report FILE]\n  krds-release verify --release DIRECTORY --fixtures RUST_ROOT [--manifest-sha256 HASH] [--report FILE]\n\nBuild refuses any existing output and uses Rust 1.99.1, locked Cargo manifests\nand wasm-bindgen 0.2.130. Audit and verification need no Node, Python, shell,\nCargo or browser. Reports must be outside the release folder.\n";

fn options(args: &[String], allowed: &[&str], flags: &[&str]) -> Result<BTreeMap<String, String>> {
    let mut result = BTreeMap::new();
    let mut index = 0;
    while index < args.len() {
        let name = &args[index];
        if !allowed.contains(&name.as_str()) && !flags.contains(&name.as_str()) {
            return Err(format!("unknown option {name}"));
        }
        if result.contains_key(name) {
            return Err(format!("duplicate option {name}"));
        }
        if flags.contains(&name.as_str()) {
            result.insert(name.clone(), "true".into());
            index += 1;
        } else {
            let value = args
                .get(index + 1)
                .filter(|v| !v.starts_with("--"))
                .ok_or_else(|| format!("missing value for {name}"))?;
            result.insert(name.clone(), value.clone());
            index += 2;
        }
    }
    Ok(result)
}
fn required(values: &BTreeMap<String, String>, key: &str) -> Result<PathBuf> {
    values
        .get(key)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .ok_or_else(|| format!("required option {key}"))
}
fn external_report(path: &Path, root: &Path) -> Result<()> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let canonical = std::fs::canonicalize(parent)
        .map_err(|e| format!("report parent {}: {e}", parent.display()))?;
    if canonical.starts_with(std::fs::canonicalize(root).map_err(|e| e.to_string())?) {
        return Err("report must be outside the audited release directory".into());
    }
    if std::fs::symlink_metadata(path).is_ok() {
        return Err(format!("refusing existing report: {}", path.display()));
    }
    Ok(())
}

pub fn run(args: &[String]) -> Result<(String, String, i32)> {
    if args.is_empty() || args.iter().any(|arg| arg == "--help" || arg == "-h") {
        return Ok((HELP.into(), String::new(), 0));
    }
    if args == ["--version"] {
        return Ok((
            format!("krds-release {}\n", env!("CARGO_PKG_VERSION")),
            String::new(),
            0,
        ));
    }
    let command = args[0].as_str();
    let (value, passed, output_path, root): (Value, bool, Option<String>, PathBuf) = match command {
        "build" => {
            let values = options(&args[1..], &["--source", "--out"], &["--internal"])?;
            let source = required(&values, "--source")?;
            let out = required(&values, "--out")?;
            let built = build::run(&build::Options {
                source,
                out: out.clone(),
                internal: values.contains_key("--internal"),
            })?;
            (
                json!({"schema":"krds/native-release-build-result@1", "release":out, "files":built.files.len(), "target":built.target, "manifest_sha256":manifest::hash(manifest::read(&out.join(manifest::MANIFEST_NAME))?)}),
                true,
                None,
                out,
            )
        }
        "audit" | "verify" => {
            let values = options(
                &args[1..],
                if command == "verify" {
                    &["--release", "--fixtures", "--manifest-sha256", "--report"]
                } else {
                    &["--release", "--manifest-sha256", "--report"]
                },
                &[],
            )?;
            let root = required(&values, "--release")?;
            if let Some(path) = values.get("--report") {
                external_report(Path::new(path), &root)?;
            }
            let pin = values.get("--manifest-sha256").map(String::as_str);
            if pin.is_some_and(|p| {
                p.len() != 64
                    || !p
                        .bytes()
                        .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
            }) {
                return Err("--manifest-sha256 must be 64 lowercase hexadecimal characters".into());
            }
            if command == "audit" {
                let report = audit::run(&root, pin)?;
                let passed = report.passed;
                (
                    serde_json::to_value(report).map_err(|e| e.to_string())?,
                    passed,
                    values.get("--report").cloned(),
                    root,
                )
            } else {
                let fixtures = required(&values, "--fixtures")?;
                let report = verify::run(&root, &fixtures, pin)?;
                let passed = report.passed;
                (
                    serde_json::to_value(report).map_err(|e| e.to_string())?,
                    passed,
                    values.get("--report").cloned(),
                    root,
                )
            }
        }
        _ => return Err(format!("unknown command {command}")),
    };
    if let Some(path) = output_path {
        external_report(Path::new(&path), &root)?;
        manifest::write_json(Path::new(&path), &value)?;
    }
    let stdout = String::from_utf8(manifest::json(&value)?).map_err(|e| e.to_string())?;
    Ok((stdout, String::new(), if passed { 0 } else { 1 }))
}
