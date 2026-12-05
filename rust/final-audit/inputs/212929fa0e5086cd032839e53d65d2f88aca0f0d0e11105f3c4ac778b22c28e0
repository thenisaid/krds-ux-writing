//! Filesystem proof facade over the real native extractor, isolated to fixtures.
#![forbid(unsafe_code)]
mod pinned;
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use std::fs;
use std::path::Path;

fn snapshot(root: &Path) -> Value {
    let mut object = serde_json::Map::new();
    for name in [
        "principles.md",
        "jargon-dictionary.json",
        "jargon-dictionary.js",
    ] {
        let path = root.join(name);
        let value = if let Ok(stat) = fs::symlink_metadata(&path) {
            let mut value = if stat.is_symlink() {
                json!({"kind":"symlink","target":fs::read_link(&path).ok().map(|p|p.to_string_lossy().into_owned())})
            } else if stat.is_dir() {
                json!({"kind":"directory"})
            } else {
                json!({"kind":"file"})
            };
            if !stat.is_dir()
                && let Ok(bytes) = fs::read(&path)
            {
                value["base64"] = json!(STANDARD.encode(bytes));
            }
            value
        } else {
            json!({"kind":"missing"})
        };
        object.insert(name.to_owned(), value);
    }
    Value::Object(object)
}
pub fn run_extract_file_case(input: Value) -> Result<Value, String> {
    let rust = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .ok_or("Error: missing fixture root")?;
    let prefix = rust.join("domain-reference/extract/file-cases");
    let root = input["root"]
        .as_str()
        .filter(|root| root.starts_with(&(prefix.to_string_lossy().into_owned() + "/")))
        .ok_or("TypeError: root must be an owned extractor fixture")?;
    let root = Path::new(root);
    if root.try_exists().unwrap_or(false) {
        fs::remove_dir_all(root).map_err(|e| format!("Error: {e}"))?;
    }
    fs::create_dir_all(root.join("scripts")).map_err(|e| format!("Error: {e}"))?;
    fs::copy(
        rust.join("domain-reference/extract/source/scripts/extract-jargon.cjs"),
        root.join("scripts/extract-jargon.cjs"),
    )
    .map_err(|e| format!("Error: {e}"))?;
    if let Some(files) = input["files"].as_object() {
        for (name, data) in files {
            let path = root.join(name);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).map_err(|e| format!("Error: {e}"))?;
            }
            match data["kind"].as_str() {
                Some("directory") => fs::create_dir_all(path).map_err(|e| format!("Error: {e}"))?,
                Some("symlink") => std::os::unix::fs::symlink(
                    data["target"]
                        .as_str()
                        .ok_or("Error: missing symlink target")?,
                    path,
                )
                .map_err(|e| format!("Error: {e}"))?,
                _ => {
                    let bytes = if let Some(base64) = data["base64"].as_str() {
                        STANDARD.decode(base64).map_err(|e| format!("Error: {e}"))?
                    } else {
                        data["text"]
                            .as_str()
                            .ok_or("Error: missing fixture text")?
                            .as_bytes()
                            .to_vec()
                    };
                    fs::write(path, bytes).map_err(|e| format!("Error: {e}"))?;
                }
            }
        }
    }
    let before = snapshot(root);
    let date = domain::tool::utc_date_from_millis(pinned::now_ms())?;
    let default_runs = vec![json!([])];
    let mut runs = Vec::new();
    for args in input["runs"].as_array().unwrap_or(&default_runs) {
        let args = args
            .as_array()
            .ok_or("TypeError: args.includes is not a function")?
            .iter()
            .map(|arg| {
                arg.as_str()
                    .map(str::to_owned)
                    .ok_or("TypeError: argv must contain strings".to_owned())
            })
            .collect::<Result<Vec<_>, _>>()?;
        let output = domain::tool::native::run_with_date(&args, root, &date);
        let mut run =
            json!({"stdout":output.stdout,"stderr":output.stderr,"status":output.exit_code});
        if let Some(error) = output.error {
            run["error"] = json!(error);
        }
        run["writes"] = json!(output.writes);
        run["files"] = snapshot(root);
        runs.push(run);
    }
    Ok(json!({"before":before,"runs":runs}))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn harness_rejects_roots_outside_its_owned_fixtures() {
        assert_eq!(
            run_extract_file_case(json!({"root":"/"})),
            Err("TypeError: root must be an owned extractor fixture".to_owned())
        );
    }
}
