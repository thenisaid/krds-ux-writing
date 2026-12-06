//! Original workflow Git/deployment orchestration and output rules.
//! Git and the official deployment CLI are infrastructure. Characterization
//! injects process results; native execution uses the same Rust decisions.
use crate::{get, or, output, text};
use serde_json::{Map, Value, json};
use std::{collections::HashMap, io::Write, path::Path, process::Command};

const SYNC_PATHS: [&str; 3] = [
    "principles/no-translation/index.html",
    "principles/core-info/index.html",
    "principles/safety-net/index.html",
];
const SYNC_MESSAGE: &str = "chore: sync prompt snippets from prompt-library.html [skip ci]";

#[derive(Default)]
struct ProcessOutput {
    stdout: String,
    stderr: String,
    code: i32,
}
trait Processes {
    fn invoke(&mut self, command: &str, args: &[String]) -> Result<ProcessOutput, String>;
}
#[derive(Default)]
struct Execution {
    stdout: String,
    stderr: String,
    code: i32,
    writes: Map<String, Value>,
}
impl Execution {
    fn capture(&mut self, process: ProcessOutput) -> i32 {
        self.stdout.push_str(&process.stdout);
        self.stderr.push_str(&process.stderr);
        self.code = process.code;
        process.code
    }
}
fn strings(args: &[&str]) -> Vec<String> {
    args.iter().map(|arg| (*arg).into()).collect()
}
fn execute(
    tool: &str,
    values: &HashMap<String, String>,
    processes: &mut impl Processes,
) -> Result<Execution, String> {
    let value = |name: &str| values.get(name).map(String::as_str).unwrap_or("");
    let mut result = Execution::default();
    match tool {
        "sync-commit" => {
            for args in [
                strings(&["config", "user.name", "github-actions[bot]"]),
                strings(&[
                    "config",
                    "user.email",
                    "github-actions[bot]@users.noreply.github.com",
                ]),
            ] {
                if result.capture(processes.invoke("git", &args)?) != 0 {
                    return Ok(result);
                }
            }
            // The original `git diff --quiet || (...)` also enters the group
            // on Git errors; retain that behavior rather than silently fixing it.
            if result.capture(processes.invoke("git", &strings(&["diff", "--quiet"]))?) == 0 {
                return Ok(result);
            }
            let mut add = strings(&["add"]);
            add.extend(SYNC_PATHS.iter().map(|path| (*path).into()));
            for args in [
                add,
                strings(&["commit", "-m", SYNC_MESSAGE]),
                strings(&["push"]),
            ] {
                if result.capture(processes.invoke("git", &args)?) != 0 {
                    break;
                }
            }
        }
        "deploy-capture" => {
            let process = processes.invoke(
                "vercel",
                &strings(&[
                    "deploy",
                    "--prebuilt",
                    "--prod",
                    &format!("--token={}", value("VERCEL_TOKEN")),
                ]),
            )?;
            // Bash command substitution removes repeated trailing LF only.
            // Leading spaces and a trailing CR are preserved.
            let url = process.stdout.trim_end_matches('\n');
            result.stderr = process.stderr;
            result.code = process.code;
            if result.code == 0 {
                result
                    .writes
                    .insert("output".into(), json!(format!("deploy_url={url}\n")));
                result.stdout = format!("배포 완료: {url}\n");
            }
        }
        "deploy-summary" => {
            let summary = format!(
                "## 🚀 Vercel 배포 결과\n\n| 항목 | 값 |\n|------|---|\n| 브랜치 | `{}` |\n| 커밋 | `{}` |\n| 배포 URL | {} |\n\n📌 AI 생성 기능은 Vercel URL에서만 작동합니다 (GitHub Pages는 정적 파일 제공 유지).\n",
                value("KRDS_REF_NAME"),
                value("KRDS_SHA"),
                value("KRDS_DEPLOY_URL")
            );
            result.writes.insert("summary".into(), json!(summary));
        }
        _ => return Err("TypeError: unknown workflow operation".into()),
    }
    Ok(result)
}

struct RecordedProcesses<'a> {
    input: &'a Value,
    effects: Vec<Value>,
}
impl Processes for RecordedProcesses<'_> {
    fn invoke(&mut self, command: &str, args: &[String]) -> Result<ProcessOutput, String> {
        self.effects.push(json!({"command":command,"args":args}));
        let key = if command == "vercel" {
            "vercel"
        } else if args.first().map(String::as_str) == Some("config") {
            if args.get(1).map(String::as_str) == Some("user.name") {
                "configure-name"
            } else {
                "configure-email"
            }
        } else {
            args.first().map(String::as_str).unwrap_or("")
        };
        let value = get(&get(self.input, "results"), key);
        Ok(ProcessOutput {
            stdout: text(&or(get(&value, "stdout"), json!(""))),
            stderr: text(&or(get(&value, "stderr"), json!(""))),
            code: get(&value, "code").as_i64().unwrap_or(0) as i32,
        })
    }
}

/// Replay original process fixtures through the native CLI's rules.
pub fn scenario(input: Value) -> Result<Value, String> {
    if !input.is_object() || domain_core::port::values::is_wire_primitive(&input) {
        return Err("TypeError: workflow operation input must be an object".into());
    }
    let tool = get(&input, "tool");
    let tool = tool
        .as_str()
        .ok_or("TypeError: unknown workflow operation")?;
    let values = get(&input, "env")
        .as_object()
        .map(|values| {
            values
                .iter()
                .map(|(key, value)| (key.clone(), text(value)))
                .collect()
        })
        .unwrap_or_default();
    let mut processes = RecordedProcesses {
        input: &input,
        effects: Vec::new(),
    };
    let result = execute(tool, &values, &mut processes)?;
    Ok(output(
        result.stdout,
        result.stderr,
        result.code,
        json!(result.writes),
        json!(processes.effects),
    ))
}

struct NativeProcesses<'a> {
    root: &'a Path,
    values: &'a HashMap<String, String>,
}
impl Processes for NativeProcesses<'_> {
    fn invoke(&mut self, command: &str, args: &[String]) -> Result<ProcessOutput, String> {
        let result = Command::new(command)
            .args(args)
            .current_dir(self.root)
            .envs(self.values)
            .output()
            .map_err(|error| error.to_string())?;
        Ok(ProcessOutput {
            stdout: String::from_utf8_lossy(&result.stdout).into(),
            stderr: String::from_utf8_lossy(&result.stderr).into(),
            code: result.status.code().unwrap_or(1),
        })
    }
}

/// Execute a workflow operation with an injected Actions environment.
pub fn run_tool_with_env(
    name: &str,
    root: &Path,
    values: &HashMap<String, String>,
) -> Result<(String, String, i32), String> {
    let tool = name.strip_prefix("ci-").unwrap_or(name);
    let result = execute(tool, values, &mut NativeProcesses { root, values })?;
    for (kind, contents) in &result.writes {
        let name = if kind == "output" {
            "GITHUB_OUTPUT"
        } else {
            "GITHUB_STEP_SUMMARY"
        };
        let path = values
            .get(name)
            .ok_or_else(|| format!("{name} is required"))?;
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(root.join(path))
            .and_then(|mut file| file.write_all(text(contents).as_bytes()))
            .map_err(|error| error.to_string())?;
    }
    Ok((result.stdout, result.stderr, result.code))
}
