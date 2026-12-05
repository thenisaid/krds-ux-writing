use crate::{get, manual, run, text};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    io::Write,
    path::{Path, PathBuf},
    process::Command,
};

fn git(root: &Path, args: &[&str]) -> Option<std::process::Output> {
    Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .ok()
}
pub struct NativeSource {
    root: PathBuf,
    custom: Option<String>,
    base_temp: tempfile::TempDir,
}
impl NativeSource {
    pub fn new(root: &Path, custom: Option<String>) -> Result<Self, String> {
        Ok(Self {
            root: root.into(),
            custom,
            base_temp: tempfile::tempdir().map_err(|e| e.to_string())?,
        })
    }
    fn invoke(&self, file: &str) -> Result<(String, String, i32), String> {
        if let Some(custom) = &self.custom {
            let result = Command::new(custom)
                .args(["--json", file])
                .current_dir(&self.root)
                .output()
                .map_err(|e| e.to_string())?;
            return Ok((
                String::from_utf8_lossy(&result.stdout).into_owned(),
                String::from_utf8_lossy(&result.stderr).into_owned(),
                result.status.code().unwrap_or(1),
            ));
        }
        let result = krds_cli::port::run(&["--json".into(), file.into()], b"", false, &self.root);
        Ok((result.stdout, result.stderr, result.exit_code))
    }
}
impl run::Source for NativeSource {
    fn file(&self, file: &str) -> bool {
        self.root.join(file).is_file()
    }
    fn base_valid(&self, reference: &str) -> bool {
        git(
            &self.root,
            &[
                "rev-parse",
                "--verify",
                "--quiet",
                &format!("{reference}^{{commit}}"),
            ],
        )
        .is_some_and(|output| output.status.success())
    }
    fn old_path(&self, file: &str, reference: &str) -> String {
        if let Some(output) = git(
            &self.root,
            &[
                "-c",
                "core.quotepath=false",
                "diff",
                "--name-status",
                "-M",
                "--diff-filter=R",
                &format!("{reference}...HEAD"),
            ],
        ) {
            for line in String::from_utf8_lossy(&output.stdout).lines() {
                let fields = line.split('\t').collect::<Vec<_>>();
                if fields.get(2) == Some(&file) {
                    return fields.get(1).unwrap_or(&file).to_string();
                }
            }
        }
        file.into()
    }
    fn base_file(&self, file: &str, reference: &str) -> bool {
        git(
            &self.root,
            &["ls-tree", "--name-only", reference, "--", file],
        )
        .is_some_and(|output| !output.stdout.is_empty())
    }
    fn lint(&self, file: &str, base: Option<&str>) -> Result<(String, String, i32), String> {
        if let Some(reference) = base {
            let Some(output) = git(&self.root, &["show", &format!("{reference}:{file}")])
                .filter(|output| output.status.success())
            else {
                return Ok((String::new(), String::new(), 128));
            };
            let extension = file.rsplit('.').next().unwrap_or(file);
            let path = self.base_temp.path().join(format!("base.{extension}"));
            std::fs::write(&path, output.stdout).map_err(|e| e.to_string())?;
            self.invoke(&path.to_string_lossy())
        } else {
            self.invoke(file)
        }
    }
}
fn value(values: &HashMap<String, String>, key: &str, default: &str) -> String {
    values
        .get(key)
        .filter(|s| !s.is_empty())
        .map(String::as_str)
        .unwrap_or(default)
        .into()
}
fn append(path: Option<&String>, bytes: &str) -> Result<(), String> {
    if let Some(path) = path.filter(|s| !s.is_empty()) {
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .and_then(|mut file| file.write_all(bytes.as_bytes()))
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}
fn files(
    root: &Path,
    path: &Path,
    result: &mut serde_json::Map<String, Value>,
) -> Result<(), String> {
    let mut entries = std::fs::read_dir(path)
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    entries.sort_by_key(|entry| {
        entry
            .file_name()
            .to_string_lossy()
            .encode_utf16()
            .collect::<Vec<_>>()
    });
    for entry in entries {
        let name = entry.file_name().to_string_lossy().into_owned();
        if ["node_modules", ".git", "lint.html"]
            .iter()
            .any(|ignore| name.contains(ignore))
        {
            continue;
        }
        let path = entry.path();
        if entry.file_type().map_err(|e| e.to_string())?.is_dir() {
            files(root, &path, result)?;
        } else if [".md", ".txt", ".html"]
            .iter()
            .any(|extension| name.ends_with(extension))
        {
            let name = path
                .strip_prefix(root)
                .map_err(|e| e.to_string())?
                .to_string_lossy()
                .replace('\\', "/");
            if let Ok(bytes) = std::fs::read(&path) {
                result.insert(name, json!(String::from_utf8_lossy(&bytes)));
            }
        }
    }
    Ok(())
}
fn manual(root: &Path, values: &HashMap<String, String>) -> Result<(String, String, i32), String> {
    let target = crate::trim(&json!(value(values, "TARGET_FILE", "")))?;
    let mut data = serde_json::Map::new();
    if target.is_empty() {
        files(root, root, &mut data)?;
    } else if root.join(&target).exists() {
        if let Ok(bytes) = std::fs::read(root.join(&target)) {
            data.insert(target.clone(), json!(String::from_utf8_lossy(&bytes)));
        } else {
            data.insert(format!("{target}/__directory"), json!(""));
        }
    }
    let result = manual::scenario(&json!({"files":data,"env":values}))?;
    if let Some(writes) = get(&result, "writes").as_object() {
        for (path, contents) in writes {
            append(Some(path), &text(contents))?;
        }
    }
    Ok((
        text(&get(&result, "stdout")),
        text(&get(&result, "stderr")),
        get(&result, "code").as_i64().unwrap_or(1) as i32,
    ))
}
fn random() -> Result<(u16, u16), String> {
    let mut bytes = [0; 4];
    getrandom::fill(&mut bytes).map_err(|e| e.to_string())?;
    Ok((
        u16::from_le_bytes([bytes[0], bytes[1]]) & 32767,
        u16::from_le_bytes([bytes[2], bytes[3]]) & 32767,
    ))
}
pub fn run_tool(name: &str, args: &[String], root: &Path) -> Result<(String, String, i32), String> {
    if ["ci-summary", "ci-deploy-summary", "ci-deploy-capture"].contains(&name) {
        return run_tool_bytes(name, args, root).map(|(stdout, stderr, code)| {
            (
                String::from_utf8_lossy(&stdout).into_owned(),
                String::from_utf8_lossy(&stderr).into_owned(),
                code,
            )
        });
    }
    // Node exposes OS environment bytes with UTF-8 replacement. In particular,
    // an unrelated malformed entry must not abort a shell/JS-derived command.
    let values = std::env::vars_os()
        .map(|(key, value)| {
            (
                key.to_string_lossy().into_owned(),
                value.to_string_lossy().into_owned(),
            )
        })
        .collect();
    run_tool_with_env(name, args, root, &values, None)
}
/// Native entrypoints retain Bash bytes; the stable String adapter above keeps
/// the original source recorder's UTF-8 decoding contract for library callers.
pub fn run_tool_bytes(
    name: &str,
    args: &[String],
    root: &Path,
) -> Result<(Vec<u8>, Vec<u8>, i32), String> {
    if name == "ci-summary" {
        return crate::shell_bytes::run_summary(root, &std::env::vars_os().collect());
    }
    if ["ci-deploy-summary", "ci-deploy-capture"].contains(&name) {
        return crate::ops_bytes::run(name, root, &std::env::vars_os().collect());
    }
    run_tool(name, args, root)
        .map(|(stdout, stderr, code)| (stdout.into_bytes(), stderr.into_bytes(), code))
}
/// Environment and random injection let native tests replay actual filesystem
/// and Git operations without changing a process's global environment.
pub fn run_tool_with_env(
    name: &str,
    _args: &[String],
    root: &Path,
    values: &HashMap<String, String>,
    random_values: Option<(u16, u16)>,
) -> Result<(String, String, i32), String> {
    match name {
        "ci-sync-commit" | "ci-deploy-capture" | "ci-deploy-summary" => {
            crate::ops::run_tool_with_env(name, root, values)
        }
        "ci-changed-files" | "ci-summary" => crate::workflow::run_tool(name, root, values),
        "ci-manual" => manual(root, values),
        "lint-delta-run" => {
            let list = value(values, "LINT_FILE_LIST", "/tmp/changed_files.txt");
            let list = std::fs::read_to_string(list).ok();
            let custom = values
                .get("LINT_BIN")
                .filter(|s| !s.is_empty() && *s != "bin/krds-lint")
                .cloned();
            let source = NativeSource::new(root, custom)?;
            let random = match random_values {
                Some(random) => random,
                None => random()?,
            };
            let (stdout, stderr, code, output) = run::execute(
                &source,
                list.as_deref(),
                &value(values, "LINT_BASE_REF", ""),
                random,
            )?;
            append(values.get("GITHUB_OUTPUT"), &output)?;
            Ok((stdout, stderr, code))
        }
        "ci-comment" => comment(values),
        _ => Err(format!("unknown CI tool: {name}")),
    }
}
fn parse_json(text: &str) -> Result<Value, String> {
    krds_tools_core::json::parse(&json!(text)).map_err(|error| String::from_utf16_lossy(&error))
}
fn comment(values: &HashMap<String, String>) -> Result<(String, String, i32), String> {
    let event = std::fs::read_to_string(value(values, "GITHUB_EVENT_PATH", ""))
        .map_err(|e| e.to_string())?;
    let event = parse_json(&event)?;
    let repository = value(values, "GITHUB_REPOSITORY", "");
    let (owner, repo) = repository
        .split_once('/')
        .ok_or("GITHUB_REPOSITORY must name owner/repo")?;
    let issue = get(&get(&event, "pull_request"), "number");
    let context = json!({"repo":{"owner":owner,"repo":repo},"issue":{"number":issue}});
    let base = value(values, "GITHUB_API_URL", "https://api.github.com");
    let token = values
        .get("GITHUB_TOKEN")
        .ok_or("GITHUB_TOKEN is required")?;
    let client = reqwest::blocking::Client::builder()
        .user_agent("krds-ci-rust")
        .build()
        .map_err(|e| e.to_string())?;
    let url = format!(
        "{base}/repos/{owner}/{repo}/issues/{}/comments",
        text(&issue)
    );
    let response = client
        .get(url)
        .bearer_auth(token)
        .header("Accept", "application/vnd.github+json")
        .send()
        .and_then(reqwest::blocking::Response::error_for_status)
        .map_err(|e| e.to_string())?;
    let comments = parse_json(&response.text().map_err(|e| e.to_string())?)?;
    let result = crate::comment::scenario(
        &json!({"tool":"comment","env":values,"context":context,"comments":comments}),
    )?;
    if let Some(effects) = get(&result, "effects").as_array() {
        for effect in effects.iter().skip(1) {
            let args = get(effect, "args");
            let url = if get(effect, "op") == "updateComment" {
                format!(
                    "{base}/repos/{owner}/{repo}/issues/comments/{}",
                    text(&get(&args, "comment_id"))
                )
            } else {
                format!(
                    "{base}/repos/{owner}/{repo}/issues/{}/comments",
                    text(&issue)
                )
            };
            let request = if get(effect, "op") == "updateComment" {
                client.patch(url)
            } else {
                client.post(url)
            };
            let body = domain::port::json_stringify(&json!({"body":get(&args,"body")}), false)?;
            request
                .bearer_auth(token)
                .header("Content-Type", "application/json")
                .header("Accept", "application/vnd.github+json")
                .body(body)
                .send()
                .and_then(reqwest::blocking::Response::error_for_status)
                .map_err(|e| e.to_string())?;
        }
    }
    Ok((text(&get(&result, "stdout")), String::new(), 0))
}
