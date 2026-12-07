//! Build-excluded recording adapter; migrated tool behavior is in the native Rust crate.
#![forbid(unsafe_code)]
use serde_json::{Map, Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
};

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../characterization/native-fixture")
}
fn prepare(spec: &Value) -> Result<PathBuf, String> {
    let root = fixture();
    if root.exists() {
        fs::remove_dir_all(&root).map_err(|error| error.to_string())?;
    }
    fs::create_dir_all(&root).map_err(|error| error.to_string())?;
    if let Some(files) = spec["files"].as_object() {
        for (file, text) in files {
            let target = root.join(file);
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent).map_err(|error| error.to_string())?;
            }
            fs::write(target, text.as_str().unwrap_or("")).map_err(|error| error.to_string())?;
        }
    }
    Ok(root)
}
fn files(spec: &Value, root: &Path) -> Value {
    let mut result = Map::new();
    if let Some(files) = spec["files"].as_object() {
        for file in files.keys() {
            result.insert(
                file.clone(),
                fs::read(root.join(file))
                    .map(|bytes| Value::String(String::from_utf8_lossy(&bytes).into_owned()))
                    .unwrap_or(Value::Null),
            );
        }
    }
    Value::Object(result)
}
fn api(input: String, nav: bool) -> Result<String, String> {
    let spec: Value = serde_json::from_str(&input).map_err(|error| error.to_string())?;
    let root = prepare(&spec)?;
    let name = spec["fn"].as_str().unwrap_or("");
    let args = spec["args"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    let value = if nav {
        krds_web_common_tooling::nav::api(name, args, &root)
    } else {
        krds_web_common_tooling::prompts::api(name, args, &root)
    };
    let result = match value {
        Ok(value) => json!({"value":value,"files":files(&spec,&root)}),
        Err(error) => {
            let (name, message) = error.split_once(": ").unwrap_or(("Error", &error));
            json!({"error":{"name":name,"message":message},"files":files(&spec,&root)})
        }
    };
    serde_json::to_string(&result).map_err(|error| error.to_string())
}
fn cli(input: String, name: &str) -> Result<String, String> {
    let spec: Value = serde_json::from_str(&input).map_err(|error| error.to_string())?;
    let root = prepare(&spec)?;
    let args = spec["args"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|v| v.as_str().unwrap_or("").to_owned())
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let (stdout, stderr, code) = if name == "sync-prompts" {
        let clock: Value = serde_json::from_str(include_str!("recording-clock.json"))
            .map_err(|error| error.to_string())?;
        let date = clock["utc_date"]
            .as_str()
            .ok_or("recording UTC date is missing")?;
        krds_web_common_tooling::prompts::run_with_date(&root, Some(date))?
    } else {
        krds_web_common_tooling::run_tool(name, &args, &root)?
    };
    serde_json::to_string(
        &json!({"stdout":stdout,"stderr":stderr,"code":code,"files":files(&spec,&root)}),
    )
    .map_err(|error| error.to_string())
}
pub fn nav_api(input: String) -> Result<String, String> {
    api(input, true)
}
pub fn prompt_api(input: String) -> Result<String, String> {
    api(input, false)
}
pub fn nav_cli(input: String) -> Result<String, String> {
    cli(input, "sync-site-nav")
}
pub fn prompt_cli(input: String) -> Result<String, String> {
    cli(input, "sync-prompts")
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_adapter_reaches_native_marker_logic() {
        let value=super::nav_api(r#"{"fn":"readMarkerRegion","args":["한국😀\n  <!-- gnb:start -->x<!-- gnb:end -->","gnb"]}"#.into()).unwrap();
        let value: serde_json::Value = serde_json::from_str(&value).unwrap();
        assert_eq!(value["value"]["index"], 5);
        assert_eq!(value["value"]["indent"], "  ");
    }
    #[test]
    fn native_errors_retain_the_original_type_and_message() {
        let value = krds_web_common_tooling::nav::api(
            "readMarkerRegion",
            &[1.into(), "gnb".into()],
            std::path::Path::new("/fixture"),
        )
        .unwrap_err();
        assert_eq!(value, "TypeError: html.split is not a function");
    }
}
