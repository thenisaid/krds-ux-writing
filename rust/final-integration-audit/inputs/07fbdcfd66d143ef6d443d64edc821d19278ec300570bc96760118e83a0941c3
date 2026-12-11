//! Remaining authored workflow steps. Git/find supply inventories; Rust owns
//! selection, exact exclusion, reporting and GitHub output/summary effects.
use crate::{get, or, output, text};
use serde_json::{Value, json};
use std::{collections::HashMap, io::Write, path::Path, process::Command};

fn env(input: &Value, name: &str, fallback: &str) -> String {
    get(input, "env")
        .get(name)
        .map(text)
        .unwrap_or_else(|| fallback.into())
}
fn echo(value: &str) -> String {
    if value.starts_with('-')
        && value.len() > 1
        && value.as_bytes()[1..]
            .iter()
            .all(|byte| matches!(byte, b'n' | b'e' | b'E'))
    {
        return if value.contains('n') {
            String::new()
        } else {
            "\n".into()
        };
    }
    format!("{value}\n")
}
fn lines(value: &str) -> impl Iterator<Item = &str> {
    value.split_terminator('\n')
}
fn inventory(raw: &str, pr: bool) -> String {
    let mut out = String::new();
    for line in lines(raw) {
        let eligible = if pr {
            [".md", ".txt", ".html"]
                .iter()
                .any(|suffix| line.ends_with(suffix))
                && !line.contains("node_modules")
        } else {
            !line.contains("node_modules") && !line.contains(".git")
        };
        if eligible {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}
pub fn scenario(input: Value) -> Result<Value, String> {
    if !input.is_object() || domain_core::port::values::is_wire_primitive(&input) {
        return Err("TypeError: workflow scenario input must be an object".into());
    }
    match get(&input, "tool").as_str() {
        Some("collect") => Ok(collect(&input)),
        Some("summary") => Ok(output(
            String::new(),
            String::new(),
            0,
            json!({"summary":summary(&input,false)}),
            json!([]),
        )),
        Some("summary-manual") => Ok(output(
            String::new(),
            String::new(),
            0,
            json!({"summary":summary(&input,true)}),
            json!([]),
        )),
        _ => Err("TypeError: unknown workflow tool".into()),
    }
}
fn collect(input: &Value) -> Value {
    let pr = env(input, "GITHUB_EVENT_NAME", "") == "pull_request";
    let target = env(input, "TARGET_FILE", "");
    let raw = if pr {
        inventory(&text(&or(get(input, "git_stdout"), json!(""))), true)
    } else if !target.is_empty() {
        echo(&target)
    } else {
        inventory(&text(&or(get(input, "find_stdout"), json!(""))), false)
    };
    let stderr = text(&or(
        get(input, if pr { "git_stderr" } else { "find_stderr" }),
        json!(""),
    ));
    if !pr
        && target.is_empty()
        && (raw.is_empty() || krds_tools_core::number(&get(input, "find_status")) > 0.0)
    {
        return output(String::new(), stderr, 1, json!({"changed":raw}), json!([]));
    }
    let mut filtered = String::new();
    for line in lines(&raw) {
        let line = line.strip_prefix("./").unwrap_or(line);
        if !["TRD.md", "DESIGN.md", "design-guide.md"].contains(&line) {
            filtered.push_str(line);
            filtered.push('\n');
        }
    }
    let count = filtered.bytes().filter(|byte| *byte == b'\n').count();
    output(
        format!("변경된 검사 대상 파일:\n{filtered}"),
        stderr,
        0,
        json!({"changed":filtered,"outputs":format!("file_count={count}\n")}),
        json!([]),
    )
}
fn summary(input: &Value, manual: bool) -> String {
    let environment = get(input, "env");
    let values = environment
        .as_object()
        .map(|values| {
            values
                .iter()
                .map(|(name, value)| {
                    (
                        std::ffi::OsString::from(name),
                        std::ffi::OsString::from(text(value)),
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    String::from_utf8_lossy(&crate::shell_bytes::render_summary(&values, manual)).into_owned()
}
fn walk(root: &Path, path: &Path, out: &mut String, errors: &mut String) {
    let entries = match std::fs::read_dir(path) {
        Ok(entries) => entries,
        Err(error) => {
            errors.push_str(&format!("find: '{}': {error}\n", path.display()));
            return;
        }
    };
    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                errors.push_str(&format!("find: '{}': {error}\n", path.display()));
                continue;
            }
        };
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if [".md", ".txt", ".html"]
            .iter()
            .any(|suffix| name.ends_with(suffix))
            && let Ok(relative) = path.strip_prefix(root)
        {
            out.push_str(&format!(
                "./{}\n",
                relative.to_string_lossy().replace('\\', "/")
            ));
        }
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            walk(root, &path, out, errors);
        }
    }
}
fn append(path: &str, contents: &str) -> Result<(), String> {
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .and_then(|mut file| file.write_all(contents.as_bytes()))
        .map_err(|error| error.to_string())
}
pub fn run_tool(
    name: &str,
    root: &Path,
    values: &HashMap<String, String>,
) -> Result<(String, String, i32), String> {
    if name == "ci-summary" {
        let environment = values
            .iter()
            .map(|(key, value)| {
                (
                    std::ffi::OsString::from(key),
                    std::ffi::OsString::from(value),
                )
            })
            .collect();
        return crate::shell_bytes::run_summary(root, &environment).map(
            |(stdout, stderr, code)| {
                (
                    String::from_utf8_lossy(&stdout).into_owned(),
                    String::from_utf8_lossy(&stderr).into_owned(),
                    code,
                )
            },
        );
    }
    let value = |key: &str, default: &str| {
        values
            .get(key)
            .filter(|value| !value.is_empty())
            .cloned()
            .unwrap_or_else(|| default.into())
    };
    let mut input = json!({"tool":if name=="ci-changed-files" {"collect"}else if value("KRDS_CI_SUMMARY_KIND","")=="manual" {"summary-manual"}else{"summary"},"env":values});
    if name == "ci-changed-files" {
        if value("GITHUB_EVENT_NAME", "") == "pull_request" {
            match Command::new("git")
                .args([
                    "diff",
                    "--name-only",
                    &format!("origin/{}...HEAD", value("GITHUB_BASE_REF", "")),
                ])
                .current_dir(root)
                .output()
            {
                Ok(result) => {
                    input["git_stdout"] = json!(String::from_utf8_lossy(&result.stdout));
                    input["git_stderr"] = json!(String::from_utf8_lossy(&result.stderr));
                }
                Err(error) => {
                    input["git_stderr"] = json!(error.to_string());
                }
            }
        } else if value("TARGET_FILE", "").is_empty() {
            let mut files = String::new();
            let mut errors = String::new();
            walk(root, root, &mut files, &mut errors);
            input["find_stdout"] = json!(files);
            input["find_status"] = json!(i32::from(!errors.is_empty()));
            input["find_stderr"] = json!(errors);
        }
    }
    let result = scenario(input)?;
    let writes = get(&result, "writes");
    if let Some(changed) = writes.get("changed") {
        std::fs::write(
            value("LINT_FILE_LIST", "/tmp/changed_files.txt"),
            text(changed),
        )
        .map_err(|error| error.to_string())?;
    }
    if let Some(contents) = writes.get("outputs") {
        append(&value("GITHUB_OUTPUT", ""), &text(contents))?;
    }
    if let Some(contents) = writes.get("summary") {
        append(&value("GITHUB_STEP_SUMMARY", ""), &text(contents))?;
    }
    Ok((
        text(&get(&result, "stdout")),
        text(&get(&result, "stderr")),
        get(&result, "code").as_i64().unwrap_or(1) as i32,
    ))
}
