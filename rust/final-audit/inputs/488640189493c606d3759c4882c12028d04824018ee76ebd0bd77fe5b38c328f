//! Native filesystem boundary of the jargon extraction tool.
use super::{sync_plan, utc_date_from_millis};
use domain_core::port::values;
use serde_json::{Value, json};
use std::fs::{self, File};
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Default)]
pub struct ToolRun {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
    pub error: Option<String>,
    /// Attempted writes, including the failing attempt. Main writes before logs.
    pub writes: Vec<Value>,
}
fn fs_error(error: std::io::Error, operation: &str, path: Option<&Path>) -> String {
    // libuv's ELOOP descriptions are part of Node's filesystem error API.
    // Darwin/BSD and Linux use different errno numbers for the same condition.
    let loop_errno = if cfg!(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd"
    )) {
        62
    } else {
        40
    };
    let (code, description) = if error.raw_os_error() == Some(loop_errno) {
        ("ELOOP", "too many symbolic links encountered")
    } else {
        match error.kind() {
            std::io::ErrorKind::NotFound => ("ENOENT", "no such file or directory"),
            std::io::ErrorKind::PermissionDenied => ("EACCES", "permission denied"),
            std::io::ErrorKind::IsADirectory => ("EISDIR", "illegal operation on a directory"),
            std::io::ErrorKind::NotADirectory => ("ENOTDIR", "not a directory"),
            std::io::ErrorKind::AlreadyExists => ("EEXIST", "file already exists"),
            _ => ("EIO", "i/o error"),
        }
    };
    let suffix = path.map_or_else(String::new, |path| format!(" '{}'", path.to_string_lossy()));
    format!("Error: {code}: {description}, {operation}{suffix}")
}
pub fn read_text(path: &Path) -> Result<String, String> {
    let mut file = File::open(path).map_err(|error| fs_error(error, "open", Some(path)))?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)
        .map_err(|error| fs_error(error, "read", None))?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}
pub fn read_existing_text(path: &Path) -> Value {
    read_text(path).map_or(Value::Null, Value::String)
}
pub fn read_existing_output(path: &Path) -> Value {
    read_text(path)
        .ok()
        .and_then(|text| values::parse_json(&values::units(&text)))
        .and_then(|node| node.into_value().ok())
        .map(escape_json_markers)
        .unwrap_or(Value::Null)
}
fn escape_json_markers(value: Value) -> Value {
    if values::is_wire_primitive(&value) {
        return value;
    }
    match value {
        Value::Array(items) => Value::Array(items.into_iter().map(escape_json_markers).collect()),
        Value::Object(object) => {
            // JSON.parse creates ordinary objects even when a key happens to
            // resemble a binding transport tag for a non-JSON JavaScript value.
            let reserved = object.len() == 1
                && [
                    "$bigint",
                    "$function",
                    "$symbol",
                    "$date",
                    "$map",
                    "$set",
                    "$regexp",
                    "$error",
                    "$bytes",
                    "$buffer",
                    "$typed",
                    "$object",
                    "$cycle",
                ]
                .iter()
                .any(|key| object.contains_key(*key));
            if reserved {
                let pairs = object
                    .into_iter()
                    .map(|(key, item)| json!([key, escape_json_markers(item)]))
                    .collect::<Vec<_>>();
                json!({"$object16":pairs})
            } else {
                Value::Object(
                    object
                        .into_iter()
                        .map(|(key, item)| (key, escape_json_markers(item)))
                        .collect(),
                )
            }
        }
        other => other,
    }
}
fn root_path(root: &Path) -> Result<PathBuf, String> {
    let path = if root.is_absolute() {
        root.to_path_buf()
    } else {
        std::env::current_dir()
            .map_err(|error| fs_error(error, "getcwd", None))?
            .join(root)
    };
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                normalized.pop();
            }
            other => normalized.push(other.as_os_str()),
        }
    }
    Ok(normalized)
}
fn execute(args: &[String], root: &Path, date: &str, run: &mut ToolRun) -> Result<(), String> {
    let root = root_path(root)?;
    let output = root.join("jargon-dictionary.json");
    let browser = root.join("jargon-dictionary.js");
    let md = read_text(&root.join("principles.md"))?;
    let plan = sync_plan(
        &json!({"md":md,"dryRun":args.iter().any(|arg|arg=="--dry-run"),
        "existingOutput":read_existing_output(&output),"existingBrowserBundle":read_existing_text(&browser)}),
        date,
        &output.to_string_lossy(),
        &browser.to_string_lossy(),
        Value::Null,
        Value::Null,
    )?;
    if plan.dry_run {
        run.stdout = plan.json.clone() + "\n";
    } else {
        for (changed, path, contents) in [
            (plan.json_changed, &output, &plan.json),
            (plan.browser_changed, &browser, &plan.browser),
        ] {
            if changed {
                run.writes.push(json!({"filePath":path.to_string_lossy(),"contents":contents,"encoding":"utf8"}));
                fs::write(path, contents).map_err(|error| fs_error(error, "open", Some(path)))?;
            }
        }
    }
    run.stderr = plan.logs()?.concat();
    Ok(())
}
pub fn run_with_date(args: &[String], root: &Path, date: &str) -> ToolRun {
    let mut run = ToolRun::default();
    if let Err(error) = execute(args, root, date, &mut run) {
        run.exit_code = 1;
        run.error = Some(error);
    }
    run
}

/// Stable native adapter. Errors propagate as the original main's exception;
/// successful calls return its captured stdout, stderr and numeric exit code.
pub fn run_tool(name: &str, args: &[String], root: &Path) -> Result<(String, String, i32), String> {
    if !matches!(
        name,
        "extract-jargon" | "extract-jargon.js" | "scripts/extract-jargon.js"
    ) {
        return Err(format!("Unknown tool: {name}"));
    }
    let ms = match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(duration) => duration.as_secs_f64() * 1000.0,
        Err(error) => -error.duration().as_secs_f64() * 1000.0,
    };
    let date = utc_date_from_millis(ms)?;
    let run = run_with_date(args, root, &date);
    if let Some(error) = run.error {
        return Err(error);
    }
    Ok((run.stdout, run.stderr, run.exit_code))
}
