use crate::{Result, files};
use krds_release::process::{Output, Running};
use serde_json::{Value, json};
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

pub struct Runner {
    pub out: PathBuf,
    pub tool_bin: Option<PathBuf>,
    pub events: Vec<Value>,
}

impl Runner {
    pub fn new(out: &Path, tool_bin: Option<PathBuf>) -> Result<Self> {
        let tool_bin = tool_bin
            .map(|path| -> Result<PathBuf> {
                let path = fs::canonicalize(path).map_err(|e| format!("tool directory: {e}"))?;
                if !path.is_dir() {
                    return Err("tool-bin is not a directory".into());
                }
                Ok(path)
            })
            .transpose()?;
        let out = files::reserve(out)?;
        fs::create_dir(out.join("home")).map_err(|e| e.to_string())?;
        files::create(&out.join("empty.npmrc"), b"")?;
        Ok(Self {
            out,
            tool_bin,
            events: Vec::new(),
        })
    }

    pub fn command(&self, program: &str, args: &[String], cwd: &Path) -> Result<Command> {
        let mut command = Command::new(program);
        command.args(args).current_dir(cwd).env_clear();
        for key in [
            "PATH",
            "RUSTUP_HOME",
            "CARGO_HOME",
            "SDKROOT",
            "DEVELOPER_DIR",
            "CC",
            "CXX",
            "AR",
            "LIB",
            "INCLUDE",
            "LIBPATH",
            "VCINSTALLDIR",
            "VSINSTALLDIR",
            "VCTOOLSINSTALLDIR",
            "WindowsSdkDir",
            "WindowsSDKVersion",
            "SystemRoot",
            "SYSTEMROOT",
            "WINDIR",
            "ProgramFiles",
            "ProgramFiles(x86)",
            "PATHEXT",
            "SYSTEMDRIVE",
        ] {
            if let Some(value) = std::env::var_os(key) {
                command.env(key, value);
            }
        }
        let original_home = std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(PathBuf::from);
        if let Some(home) = original_home {
            for (key, suffix) in [("RUSTUP_HOME", ".rustup"), ("CARGO_HOME", ".cargo")] {
                if std::env::var_os(key).is_none() {
                    command.env(key, home.join(suffix));
                }
            }
        }
        if let Some(bin) = &self.tool_bin {
            let mut paths = vec![bin.clone()];
            paths.extend(std::env::split_paths(
                &std::env::var_os("PATH").unwrap_or_default(),
            ));
            command.env(
                "PATH",
                std::env::join_paths(paths).map_err(|e| e.to_string())?,
            );
        }
        for key in ["HOME", "USERPROFILE", "TMPDIR", "TMP", "TEMP"] {
            command.env(key, self.out.join("home"));
        }
        command
            .env("RUSTUP_TOOLCHAIN", crate::RUST_VERSION)
            .env("CARGO_BUILD_JOBS", "4")
            .env("CARGO_TARGET_DIR", self.out.join("cargo-target"))
            .env("NPM_CONFIG_USERCONFIG", self.out.join("empty.npmrc"))
            .env("WRANGLER_SEND_METRICS", "false")
            .env("CI", "true")
            .env("LANG", "C.UTF-8")
            .env("LC_ALL", "C.UTF-8")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_TERMINAL_PROMPT", "0");
        Ok(command)
    }

    pub fn run(
        &mut self,
        name: &str,
        program: &str,
        args: &[String],
        cwd: &Path,
    ) -> Result<Output> {
        let command = self.command(program, args, cwd)?;
        self.run_command(name, command)
    }

    pub fn run_command(&mut self, name: &str, mut command: Command) -> Result<Output> {
        let output = self.observe(name, &mut command)?;
        if output.exit_code != Some(0) || output.timed_out {
            return Err(format!(
                "{name} failed (exit {:?}, timeout {}); exact logs: {}",
                output.exit_code,
                output.timed_out,
                self.out.display()
            ));
        }
        Ok(output)
    }

    pub fn observe(&mut self, name: &str, command: &mut Command) -> Result<Output> {
        eprintln!("Validation: {name}");
        let program = command.get_program().to_string_lossy().into_owned();
        let args: Vec<_> = command
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        let target = command
            .get_envs()
            .find(|(key, _)| *key == std::ffi::OsStr::new("CARGO_TARGET_DIR"))
            .and_then(|(_, value)| value)
            .map(OsString::from);
        let output = Running::spawn(command)?.finish(Duration::from_secs(1800), false)?;
        let prefix = format!("{:03}", self.events.len() + 1);
        let stdout_path = self.out.join(format!("{prefix}.stdout"));
        let stderr_path = self.out.join(format!("{prefix}.stderr"));
        files::create(&stdout_path, &output.stdout.decode()?)?;
        files::create(&stderr_path, &output.stderr.decode()?)?;
        self.events.push(json!({
            "name":name, "program":program, "args":args, "cargo_target_dir":target,
            "exit_code":output.exit_code, "signal":output.signal, "timed_out":output.timed_out,
            "stdout":{"path":stdout_path,"bytes":output.stdout.bytes,"sha256":output.stdout.sha256},
            "stderr":{"path":stderr_path,"bytes":output.stderr.bytes,"sha256":output.stderr.sha256}
        }));
        self.checkpoint()?;
        Ok(output)
    }

    pub fn checkpoint(&self) -> Result<()> {
        let bytes = serde_json::to_vec_pretty(&json!({
            "schema":"krds/pipeline-commands@1", "events":self.events,
            "environment_policy":"cleared; compiler/system paths only, private HOME/TMP and npm config; no account/AI/KV/SMTP credentials",
            "tool_bin":self.tool_bin
        })).map_err(|e| e.to_string())?;
        let temporary = self.out.join("commands.next.json");
        fs::write(&temporary, bytes).map_err(|e| e.to_string())?;
        let destination = self.out.join("commands.json");
        if destination.exists() {
            fs::remove_file(&destination).map_err(|e| e.to_string())?;
        }
        fs::rename(temporary, destination).map_err(|e| e.to_string())
    }

    pub fn cargo(
        &mut self,
        name: &str,
        manifest: &Path,
        tail: &[&str],
        source: &Path,
    ) -> Result<Output> {
        let mut args = vec![
            format!("+{}", crate::RUST_VERSION),
            tail[0].to_owned(),
            "--manifest-path".into(),
            files::p(manifest)?,
        ];
        args.extend(tail[1..].iter().map(|s| (*s).to_owned()));
        self.run(name, "cargo", &args, source)
    }
}

pub fn output_json(output: &Output) -> Result<Value> {
    serde_json::from_slice(&output.stdout.decode()?).map_err(|e| e.to_string())
}

pub fn last_json(output: &Output) -> Result<Value> {
    let text = output
        .stdout
        .utf8
        .as_deref()
        .ok_or("process stdout is not UTF-8")?;
    text.lines()
        .rev()
        .find_map(|line| serde_json::from_str::<Value>(line).ok())
        .ok_or_else(|| "process did not emit a JSON report".to_owned())
}

pub fn require_complete(value: &Value, label: &str) -> Result<()> {
    if value.get("passed") != Some(&Value::Bool(true)) {
        return Err(format!("{label} did not report passed: true"));
    }
    if value
        .get("complete")
        .is_some_and(|v| v != &Value::Bool(true))
    {
        return Err(format!("{label} reports incomplete comparison"));
    }
    for field in ["failures", "differences", "violations"] {
        if value
            .get(field)
            .is_some_and(|v| v.as_array().is_none_or(|a| !a.is_empty()))
        {
            return Err(format!("{label} has {field}"));
        }
    }
    Ok(())
}
