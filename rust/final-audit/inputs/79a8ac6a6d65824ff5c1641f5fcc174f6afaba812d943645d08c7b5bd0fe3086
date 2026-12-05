use serde_json::Value;
use std::path::Path;

#[path = "chrome.rs"]
pub mod chrome;
#[path = "owl.rs"]
pub mod owl;
#[path = "platform.rs"]
mod platform;
#[path = "pycompat.rs"]
pub mod pycompat;
#[path = "pydata.rs"]
mod pydata;
#[path = "switch.rs"]
pub mod switch;
#[path = "trace.rs"]
mod trace;

pub fn export_owl(input: &Value) -> Value {
    owl::export_owl(input)
}
pub fn switch_ai(input: &Value) -> Result<Value, String> {
    switch::switch_ai(input)
}
pub fn validate_chrome(input: &Value) -> Value {
    chrome::validate_chrome(input)
}

pub fn run_tool(name: &str, args: &[String], root: &Path) -> Result<(String, String, i32), String> {
    match name.rsplit('/').next().unwrap_or(name) {
        "export-owl" | "export-owl.py" => run_owl(root),
        "switch-ai-mode" | "switch-ai-mode.sh" => switch::run_switch_at(
            args,
            root,
            &root.join("scripts/switch-ai-mode.sh").to_string_lossy(),
        ),
        "verify-real-chrome" | "verify-real-chrome.py" => chrome::run_chrome(args, root),
        _ => Err(format!("Unknown native support tool: {name}")),
    }
}

fn run_owl(root: &Path) -> Result<(String, String, i32), String> {
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    let int_limit = match pydata::integer_limit() {
        Ok(limit) => limit,
        Err(error) => return Ok((String::new(), error, 1)),
    };
    let pinned = std::env::var("KRDS_OWL_NOW").ok();
    let configured_seed = std::env::var("PYTHONHASHSEED").ok();
    let secret;
    if let Some(seed) = configured_seed.filter(|s| s != "random" && !s.is_empty()) {
        match seed.trim_start().parse::<u32>() {
            Ok(seed)=>secret=pycompat::hash_secret(seed),
            Err(_)=>return Ok((String::new(),"Fatal Python error: config_init_hash_seed: PYTHONHASHSEED must be \"random\" or an integer in range [0; 4294967295]\nPython runtime state: preinitialized\n\n".into(),1)),
        }
    } else {
        static SECRET: std::sync::OnceLock<Result<[u8; 16], String>> = std::sync::OnceLock::new();
        secret = *SECRET
            .get_or_init(|| {
                let mut bytes = [0; 16];
                getrandom::fill(&mut bytes).map_err(|e| e.to_string())?;
                Ok(bytes)
            })
            .as_ref()
            .map_err(Clone::clone)?;
    }
    let mut input = serde_json::json!({"root":root.to_string_lossy(),"now":pinned.as_deref().unwrap_or(""),"hashSecret":secret,"intLimit":int_limit});
    for (key, file, site) in [
        ("jargon", "jargon-dictionary.json", "read_jargon"),
        ("issues", "agency-issues.json", "read_issues"),
    ] {
        match std::fs::read(root.join(file)) {
            Ok(bytes) => {
                let text = match owl::read_text(bytes) {
                    Ok(text) => text,
                    Err(error) => {
                        input["inputFile"] = Value::String(key.into());
                        let error = serde_json::json!({"type":error.kind,"message":error.message});
                        return Ok((
                            "📂 데이터 로딩...\n".into(),
                            trace::owl_trace(&error, &input, &root),
                            1,
                        ));
                    }
                };
                match owl::parse_data_with_limit(&text, int_limit) {
                    Ok(_) => input[format!("{key}Raw")] = Value::String(text),
                    Err(error) => {
                        input["inputFile"] = Value::String(key.into());
                        input[format!("{key}Raw")] = Value::String(text);
                        let error = serde_json::json!({"type":error.kind,"message":error.message});
                        return Ok((
                            "📂 데이터 로딩...\n".into(),
                            trace::owl_trace(&error, &input, &root),
                            1,
                        ));
                    }
                }
            }
            Err(error) => {
                return Ok((
                    "📂 데이터 로딩...\n".into(),
                    trace::os_trace(&error, &root.join(file), site, &root),
                    1,
                ));
            }
        }
    }
    let result = export_owl(&input);
    let stdout = result["stdout"].as_str().unwrap_or_default();
    for (path, text) in result["files"].as_object().into_iter().flatten() {
        let report = path.ends_with("/ontology-report.json");
        let mut text = text.as_str().unwrap_or_default().to_string();
        if report && pinned.is_none() {
            let mut value: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
            value["generated"] = Value::String(local_now());
            text = serde_json::to_string_pretty(&value).map_err(|e| e.to_string())?;
        }
        if let Err(error) = std::fs::write(path, text) {
            let prefix = stdout
                .split_once("  → ")
                .map(|(prefix, _)| prefix)
                .unwrap_or(stdout);
            return Ok((
                prefix.into(),
                trace::os_trace(
                    &error,
                    Path::new(path),
                    if report { "write_report" } else { "write_owl" },
                    &root,
                ),
                1,
            ));
        }
    }
    Ok((
        result["stdout"].as_str().unwrap_or_default().into(),
        if result.get("error").is_some() {
            trace::owl_trace(&result["error"], &input, &root)
        } else {
            String::new()
        },
        result["status"].as_i64().unwrap_or(1) as i32,
    ))
}

fn local_now() -> String {
    let dt = chrono::Local::now().naive_local();
    let base = dt.format("%Y-%m-%dT%H:%M:%S").to_string();
    let micros = chrono::Timelike::nanosecond(&dt) / 1000;
    if micros == 0 {
        base
    } else {
        format!("{base}.{micros:06}")
    }
}
