//! Native-only process characterization helper, shared by the proof and Cargo tests.
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Map, Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

pub fn execute_with_binary(input: &Value, binary: &Path) -> Result<Value, String> {
    let id = input["id"].as_str().ok_or("Fixture id missing")?;
    if id.is_empty()
        || !id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
    {
        return Err("Invalid fixture id".into());
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let support = if root.parent().and_then(Path::file_name) == Some(std::ffi::OsStr::new("proof"))
    {
        root.join("../..")
    } else {
        root
    };
    let support = support.canonicalize().map_err(|e| e.to_string())?;
    let root = support.join("reference/runs/owl-json").join(id);
    if root.exists() {
        fs::remove_dir_all(&root).map_err(|e| e.to_string())?;
    }
    fs::create_dir_all(root.join("scripts")).map_err(|e| e.to_string())?;
    for (key, name, default) in [
        ("jargonRaw", "jargon-dictionary.json", "{\"entries\":[]}"),
        ("issuesRaw", "agency-issues.json", "{\"issues\":[]}"),
    ] {
        fs::write(root.join(name), input[key].as_str().unwrap_or(default))
            .map_err(|e| e.to_string())?;
    }
    for (name, item) in input["initial"].as_object().into_iter().flatten() {
        if !["krds-ontology.owl", "ontology-report.json"].contains(&name.as_str()) {
            return Err("Unexpected fixture path".into());
        }
        let target = root.join(name);
        match item["type"].as_str() {
            Some("directory") => fs::create_dir(&target).map_err(|e| e.to_string())?,
            Some("symlink") => std::os::unix::fs::symlink(
                item["target"].as_str().ok_or("Symlink target missing")?,
                &target,
            )
            .map_err(|e| e.to_string())?,
            _ => fs::write(
                &target,
                STANDARD
                    .decode(item["base64"].as_str().unwrap_or_default())
                    .map_err(|e| e.to_string())?,
            )
            .map_err(|e| e.to_string())?,
        }
    }
    let mut command = Command::new(binary);
    command
        .args([
            "--root",
            root.to_str().ok_or("Invalid fixture path")?,
            "export-owl",
        ])
        .args(
            input["args"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str),
        )
        .current_dir(&root)
        .env(
            "PYTHONHASHSEED",
            input["seed"].as_u64().unwrap_or(0).to_string(),
        )
        .env(
            "KRDS_OWL_NOW",
            input["now"]
                .as_str()
                .unwrap_or("2026-12-05T12:34:56.123456"),
        )
        .env_remove("PYTHONINTMAXSTRDIGITS");
    if let Some(limit) = input["intLimit"].as_str() {
        command.env("PYTHONINTMAXSTRDIGITS", limit);
    }
    let output = command.output().map_err(|e| e.to_string())?;
    let mut files = Map::new();
    for name in ["krds-ontology.owl", "ontology-report.json"] {
        let target = root.join(name);
        let meta = match fs::symlink_metadata(&target) {
            Ok(meta) => meta,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e.to_string()),
        };
        use std::os::unix::fs::PermissionsExt;
        let mut item = json!({"type":if meta.is_symlink(){"symlink"}else if meta.is_dir(){"directory"}else{"file"},"mode":meta.permissions().mode() & 0o777});
        if meta.is_symlink() {
            item["target"] = json!(fs::read_link(&target).map_err(|e| e.to_string())?);
        } else if meta.is_file() {
            item["base64"] = json!(STANDARD.encode(fs::read(&target).map_err(|e| e.to_string())?));
        }
        files.insert(name.into(), item);
    }
    Ok(
        json!({"stdout":STANDARD.encode(output.stdout),"stderr":STANDARD.encode(output.stderr),"status":output.status.code().unwrap_or(-1),"files":files}),
    )
}
