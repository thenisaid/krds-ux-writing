//! Native tool implementations; original-language programs are reference only.
#![forbid(unsafe_code)]
pub mod diagnostics;
pub mod json;
pub mod lint_delta;
pub mod mcst;

use base64::Engine;
use domain_core::port::values::{is_js_space, property, string_units};
use serde_json::{Value, json};
use std::path::{Component, Path, PathBuf};

pub fn get(value: &Value, key: &str) -> Value {
    property(value, key)
}
pub fn truthy(value: &Value) -> bool {
    domain_core::port::values::truthy(value)
}
pub fn js_text(value: &Value) -> String {
    string_units(value)
        .map(|units| String::from_utf16_lossy(&units))
        .unwrap_or_default()
}
pub fn trim_units(text: &[u16]) -> &[u16] {
    let start = text
        .iter()
        .position(|u| !is_js_space(*u))
        .unwrap_or(text.len());
    let end = text
        .iter()
        .rposition(|u| !is_js_space(*u))
        .map_or(start, |i| i + 1);
    &text[start..end]
}
pub fn js_trim(text: &str) -> String {
    String::from_utf16_lossy(trim_units(&text.encode_utf16().collect::<Vec<_>>()))
}
pub fn sanitize(value: &Value) -> String {
    let value = if value.is_null() || domain_core::js::is_undefined(value) {
        json!("")
    } else {
        value.clone()
    };
    let units = string_units(&value)
        .unwrap_or_default()
        .into_iter()
        .map(|unit| {
            if [96, 13, 10, 124].contains(&unit) {
                32
            } else {
                unit
            }
        })
        .collect::<Vec<_>>();
    String::from_utf16_lossy(trim_units(&units))
}
pub fn number(value: &Value) -> f64 {
    if let Some(number) = domain_core::js::as_number(value) {
        return number;
    }
    if value.is_null() {
        return 0.0;
    }
    if domain_core::js::is_undefined(value) {
        return f64::NAN;
    }
    if let Some(b) = value.as_bool() {
        return f64::from(b);
    }
    let text = js_trim(&js_text(value));
    if text.is_empty() {
        return 0.0;
    }
    for (prefix, radix) in [
        ("0x", 16),
        ("0X", 16),
        ("0b", 2),
        ("0B", 2),
        ("0o", 8),
        ("0O", 8),
    ] {
        if let Some(digits) = text.strip_prefix(prefix) {
            return u64::from_str_radix(digits, radix).map_or(f64::NAN, |n| n as f64);
        }
    }
    text.parse().unwrap_or(f64::NAN)
}
fn absolute(root: &Path, name: &str) -> PathBuf {
    let path = if Path::new(name).is_absolute() {
        PathBuf::from(name)
    } else {
        root.join(name)
    };
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}
fn relative(root: &Path, name: &str) -> String {
    let path = absolute(root, name);
    path.strip_prefix(root)
        .map(|path| path.to_string_lossy().into_owned())
        .unwrap_or_else(|_| path.to_string_lossy().into_owned())
}

pub struct ScriptState {
    pub root: PathBuf,
    pub date: String,
    pub files: serde_json::Map<String, Value>,
    pub writes: serde_json::Map<String, Value>,
    pub effects: Vec<Value>,
    pub download: Value,
    pub live_filesystem: bool,
    pub callback_failure: bool,
}
impl ScriptState {
    pub fn read_bytes(&self, name: &str) -> Result<Vec<u8>, String> {
        if self.live_filesystem {
            let path = absolute(&self.root, name);
            return std::fs::read(&path).map_err(|error| fs_error(&error, "readFile", &path));
        }
        let name = relative(&self.root, name);
        let value = self.files.get(&name).ok_or_else(|| {
            format!(
                "Error: ENOENT: no such file or directory, open '{}'",
                self.root.join(&name).display()
            )
        })?;
        if let Some(bytes) = value.get("$bytes").and_then(Value::as_str) {
            base64::engine::general_purpose::STANDARD
                .decode(bytes)
                .map_err(|e| e.to_string())
        } else {
            Ok(js_text(value).into_bytes())
        }
    }
    pub fn read_text(&self, name: &str) -> Result<String, String> {
        self.read_bytes(name)
            .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
    }
    pub fn exists(&self, name: &str) -> bool {
        if self.live_filesystem {
            return absolute(&self.root, name).exists();
        }
        self.files.contains_key(&relative(&self.root, name))
    }
    pub fn mkdir_parent(&self, name: &str) -> Result<(), String> {
        if self.live_filesystem {
            let path = absolute(&self.root, name);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|error| fs_error(&error, "mkdir", parent))?;
            }
        }
        Ok(())
    }
    pub fn write(&mut self, name: &str, value: Value) -> Result<(), String> {
        if self.live_filesystem {
            let path = absolute(&self.root, name);
            std::fs::write(&path, file_bytes(&value)?)
                .map_err(|error| fs_error(&error, "open", &path))?;
        }
        let name = relative(&self.root, name);
        self.files.insert(name.clone(), value.clone());
        self.writes.insert(name, value);
        Ok(())
    }
    pub fn append(&mut self, name: &str, text: &str) -> Result<(), String> {
        if self.live_filesystem {
            use std::io::Write;
            let path = absolute(&self.root, name);
            let mut file = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&path)
                .map_err(|error| fs_error(&error, "open", Path::new(name)))?;
            return file
                .write_all(text.as_bytes())
                .map_err(|error| fs_error(&error, "write", &path));
        }
        let original = if self.exists(name) {
            self.read_text(name)?
        } else {
            String::new()
        };
        self.write(name, json!(original + text))
    }
    pub fn write_json(&mut self, name: &str, value: &Value) -> Result<(), String> {
        self.write(
            name,
            json!(domain::port::json_stringify(value, true)? + "\n"),
        )
    }
}

fn file_bytes(value: &Value) -> Result<Vec<u8>, String> {
    if let Some(bytes) = value.get("$bytes").and_then(Value::as_str) {
        base64::engine::general_purpose::STANDARD
            .decode(bytes)
            .map_err(|e| e.to_string())
    } else {
        Ok(js_text(value).into_bytes())
    }
}

fn fs_error(error: &std::io::Error, operation: &str, path: &Path) -> String {
    use std::io::ErrorKind;
    let (code, message) = match error.kind() {
        ErrorKind::NotFound => ("ENOENT", "no such file or directory"),
        ErrorKind::PermissionDenied => ("EACCES", "permission denied"),
        ErrorKind::IsADirectory => ("EISDIR", "illegal operation on a directory"),
        ErrorKind::NotADirectory => ("ENOTDIR", "not a directory"),
        ErrorKind::AlreadyExists => ("EEXIST", "file already exists"),
        _ if error.raw_os_error() == Some(libc::ELOOP) => {
            ("ELOOP", "too many symbolic links encountered")
        }
        _ if error.raw_os_error() == Some(libc::ENAMETOOLONG) => ("ENAMETOOLONG", "name too long"),
        _ if error.raw_os_error() == Some(libc::ENOSPC) => ("ENOSPC", "no space left on device"),
        _ => return format!("Error: {error}"),
    };
    if code == "EISDIR" && operation == "readFile" {
        return format!("Error: {code}: {message}, read");
    }
    let operation = if operation == "readFile" {
        "open"
    } else {
        operation
    };
    format!("Error: {code}: {message}, {operation} '{}'", path.display())
}

pub fn scenario(input: Value) -> Result<Value, String> {
    if !input.is_object() || domain_core::js::is_undefined(&input) {
        return Err("TypeError: scenario input must be an object".into());
    }
    let tool = get(&input, "tool");
    let tool = tool.as_str().unwrap_or("");
    if ![
        "lint-delta",
        "fetch-mcst-terms",
        "score-mcst-candidates",
        "apply-mcst-approved",
    ]
    .contains(&tool)
    {
        return Err("TypeError: unknown tool".into());
    }
    let args = get(&input, "args");
    let args = args.as_array().cloned().unwrap_or_default();
    let arg = |i| {
        args.get(i)
            .cloned()
            .unwrap_or_else(domain_core::js::undefined)
    };
    if let Some(name) = input.get("fn").and_then(Value::as_str) {
        return match (tool, name) {
            ("lint-delta", "parseLintResult") => lint_delta::parse_result(&arg(0), &arg(1)),
            ("lint-delta", "issueKey") => lint_delta::issue_key(&arg(0)),
            ("lint-delta", "diffErrors") => lint_delta::diff(&arg(0), &arg(1)),
            ("lint-delta", "evaluate") => lint_delta::evaluate(&arg(0)),
            ("lint-delta", "formatDetail") => lint_delta::format_detail(&arg(0), &arg(1)),
            ("lint-delta", "formatLine") => Ok(json!(lint_delta::format_line(&arg(0)))),
            ("fetch-mcst-terms", "parseCsvLine") => mcst::parse_line(&arg(0)),
            ("fetch-mcst-terms", "parseCsv") => mcst::parse_csv(&arg(0)),
            ("apply-mcst-approved", "parseReview") => mcst::parse_review(&arg(0)),
            ("apply-mcst-approved", "findCategory3TableRange") => mcst::category_range(&arg(0)),
            _ => Err(format!("ReferenceError: {name} is not defined")),
        };
    }
    let mut state = ScriptState {
        root: "/KRDS-recording".into(),
        date: input
            .get("date")
            .and_then(Value::as_str)
            .unwrap_or("2026-12-05T00:00:00.000Z")
            .chars()
            .take(10)
            .collect(),
        files: input
            .get("files")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default(),
        writes: serde_json::Map::new(),
        effects: Vec::new(),
        download: get(&input, "download"),
        live_filesystem: false,
        callback_failure: false,
    };
    let args = input
        .get("argv")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(js_text)
        .collect::<Vec<_>>();
    let (stdout, stderr, code) = match tool {
        "lint-delta" => lint_delta::run(&args, &mut state)?,
        "fetch-mcst-terms" => mcst::fetch(&args, &mut state)?,
        "score-mcst-candidates" => mcst::score(&mut state)?,
        "apply-mcst-approved" => mcst::apply(&mut state)?,
        _ => return Err("TypeError: unknown tool".into()),
    };
    Ok(
        json!({"stdout":stdout,"stderr":stderr,"code":code,"writes":state.writes,"effects":state.effects}),
    )
}

/// Native tools run with a project root and preserve file/output conventions.
pub fn run_tool(name: &str, args: &[String], root: &Path) -> Result<(String, String, i32), String> {
    run_tool_with_inputs(
        name,
        args,
        root,
        &chrono::Utc::now().format("%Y-%m-%d").to_string(),
        None,
    )
}

/// The production CLI uses real time and transport; characterization injects
/// just those sources of nondeterminism while retaining real file operations.
pub fn run_tool_with_inputs(
    name: &str,
    args: &[String],
    root: &Path,
    date: &str,
    download: Option<Value>,
) -> Result<(String, String, i32), String> {
    let tool = Path::new(name)
        .file_stem()
        .and_then(|name| name.to_str())
        .unwrap_or(name);
    if tool == "extract-jargon" {
        return domain::port::run_tool(tool, args, root);
    }
    let mut state = ScriptState {
        root: root.to_owned(),
        date: date.into(),
        files: serde_json::Map::new(),
        writes: serde_json::Map::new(),
        effects: Vec::new(),
        download: download.clone().unwrap_or_else(|| json!({})),
        live_filesystem: true,
        callback_failure: false,
    };
    if download.is_none()
        && tool == "fetch-mcst-terms"
        && (args.iter().any(|a| a == "--refresh")
            || !state.exists("research/raw/mcst-easy-terms.csv"))
    {
        match mcst::download() {
            Ok(bytes) => {
                state.download =
                    json!({"bodyBytes":base64::engine::general_purpose::STANDARD.encode(bytes)});
            }
            Err(error) => {
                return Ok((
                    format!(
                        "국립국어원 데이터 다운로드 중... ({})\n",
                        mcst::DATASET_PAGE
                    ),
                    format!(
                        "오류: {}\n",
                        error.strip_prefix("Error: ").unwrap_or(&error)
                    ),
                    1,
                ));
            }
        }
    }
    let output = match tool {
        "lint-delta" => lint_delta::run(args, &mut state),
        "fetch-mcst-terms" => mcst::fetch(args, &mut state),
        "score-mcst-candidates" => mcst::score(&mut state),
        "apply-mcst-approved" => mcst::apply(&mut state),
        _ => return Err(format!("Error: unknown tool {tool}")),
    }?;
    Ok(output)
}
