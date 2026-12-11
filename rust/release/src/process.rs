//! Captured native child processes with bounded waits and an explicit environment.
use crate::Result;
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::Serialize;
use std::{
    collections::BTreeMap,
    io::{Read, Write},
    path::Path,
    process::{Child, Command, ExitStatus, Stdio},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

#[derive(Debug, Clone, Serialize)]
pub struct Bytes {
    pub bytes: usize,
    pub sha256: String,
    pub base64: String,
    pub utf8: Option<String>,
}
impl Bytes {
    pub fn new(bytes: &[u8]) -> Self {
        Self {
            bytes: bytes.len(),
            sha256: crate::manifest::hash(bytes),
            base64: STANDARD.encode(bytes),
            utf8: String::from_utf8(bytes.to_owned()).ok(),
        }
    }
    pub fn decode(&self) -> Result<Vec<u8>> {
        STANDARD.decode(&self.base64).map_err(|e| e.to_string())
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Output {
    pub exit_code: Option<i32>,
    pub signal: Option<i32>,
    pub timed_out: bool,
    pub stdout: Bytes,
    pub stderr: Bytes,
}
fn output(status: ExitStatus, timed_out: bool, stdout: Vec<u8>, stderr: Vec<u8>) -> Output {
    #[cfg(unix)]
    let signal = {
        use std::os::unix::process::ExitStatusExt;
        status.signal()
    };
    #[cfg(not(unix))]
    let signal = None;
    Output {
        exit_code: status.code(),
        signal,
        timed_out,
        stdout: Bytes::new(&stdout),
        stderr: Bytes::new(&stderr),
    }
}

fn reader(stream: impl Read + Send + 'static) -> JoinHandle<std::io::Result<Vec<u8>>> {
    thread::spawn(move || {
        let mut bytes = Vec::new();
        let mut stream = stream;
        stream.read_to_end(&mut bytes)?;
        Ok(bytes)
    })
}

pub struct Running {
    child: Child,
    stdout: Option<JoinHandle<std::io::Result<Vec<u8>>>>,
    stderr: Option<JoinHandle<std::io::Result<Vec<u8>>>>,
    reaped: bool,
}
impl Running {
    pub fn spawn(command: &mut Command) -> Result<Self> {
        let mut child = command
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("native process start: {e}"))?;
        let stdout = child.stdout.take().ok_or("child stdout missing")?;
        let stderr = child.stderr.take().ok_or("child stderr missing")?;
        Ok(Self {
            child,
            stdout: Some(reader(stdout)),
            stderr: Some(reader(stderr)),
            reaped: false,
        })
    }
    pub fn write_stdin(&mut self, input: &[u8]) -> Result<()> {
        if let Some(mut stdin) = self.child.stdin.take() {
            stdin
                .write_all(input)
                .map_err(|e| format!("child stdin: {e}"))?;
        }
        Ok(())
    }
    pub fn has_exited(&mut self) -> Result<bool> {
        self.child
            .try_wait()
            .map(|s| s.is_some())
            .map_err(|e| e.to_string())
    }
    pub fn finish(mut self, timeout: Duration, stop: bool) -> Result<Output> {
        let deadline = Instant::now() + timeout;
        if stop {
            let _ = self.child.kill();
        }
        let mut timed_out = false;
        let status = loop {
            if let Some(status) = self.child.try_wait().map_err(|e| e.to_string())? {
                break status;
            }
            if Instant::now() >= deadline {
                timed_out = true;
                self.child
                    .kill()
                    .map_err(|e| format!("kill timed-out process: {e}"))?;
                break self.child.wait().map_err(|e| e.to_string())?;
            }
            thread::sleep(Duration::from_millis(10));
        };
        self.reaped = true;
        let read = |handle: Option<JoinHandle<std::io::Result<Vec<u8>>>>| -> Result<Vec<u8>> {
            handle
                .ok_or("output reader missing")?
                .join()
                .map_err(|_| "output reader panicked")?
                .map_err(|e| e.to_string())
        };
        Ok(output(
            status,
            timed_out,
            read(self.stdout.take())?,
            read(self.stderr.take())?,
        ))
    }
}
impl Drop for Running {
    fn drop(&mut self) {
        if !self.reaped {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

pub fn sanitized(root: &Path) -> BTreeMap<String, String> {
    BTreeMap::from([
        ("PATH".into(), String::new()),
        ("HOME".into(), root.to_string_lossy().into_owned()),
        ("TMPDIR".into(), root.to_string_lossy().into_owned()),
        ("LANG".into(), "C.UTF-8".into()),
        ("LC_ALL".into(), "C.UTF-8".into()),
    ])
}

pub fn native(
    executable: &Path,
    args: &[String],
    cwd: &Path,
    env: &BTreeMap<String, String>,
    input: &[u8],
    timeout: Duration,
) -> Result<Output> {
    let mut command = Command::new(executable);
    command
        .args(args)
        .current_dir(cwd)
        .env_clear()
        .envs(env)
        .stdin(Stdio::piped());
    let mut running = Running::spawn(&mut command)?;
    // A help command may exit before reading stdin. Preserve its real exit.
    if let Err(error) = running.write_stdin(input)
        && !input.is_empty()
    {
        return Err(error);
    }
    running.finish(timeout, false)
}

/// Cargo/rustup/bindgen/Git are infrastructure, with no product credentials.
pub fn infrastructure(program: &str, args: &[String], cwd: &Path) -> Result<Output> {
    let mut command = Command::new(program);
    command
        .args(args)
        .current_dir(cwd)
        .env_clear()
        .stdin(Stdio::null());
    for key in [
        "PATH",
        "HOME",
        "USER",
        "TMPDIR",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "DEVELOPER_DIR",
        "SDKROOT",
        "SystemRoot",
        "SYSTEMROOT",
        "TEMP",
        "TMP",
    ] {
        if let Some(value) = std::env::var_os(key) {
            command.env(key, value);
        }
    }
    command
        .env("LANG", "C")
        .env("LC_ALL", "C")
        .env("CARGO_TERM_COLOR", "never");
    Running::spawn(&mut command)?.finish(Duration::from_secs(1800), false)
}
