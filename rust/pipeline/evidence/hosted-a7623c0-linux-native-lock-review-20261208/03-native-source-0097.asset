//! Direct file capture prevents descendants holding pipe handles from blocking
//! the controller. Unix launches own a process group, killed at the deadline
//! and after the direct child exits. No shell or output decoding is involved.

use crate::{FileEvidence, fingerprint, private_file};
use serde::Serialize;
use std::io;
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Debug, Serialize)]
pub struct Capture {
    pub pid: Option<u32>,
    pub exit_code: Option<i32>,
    pub signal: Option<i32>,
    pub timed_out: bool,
    pub elapsed_millis: u64,
    pub launch_error: Option<String>,
    pub cleanup_error: Option<String>,
    pub termination_scope: &'static str,
    pub stdout: FileEvidence,
    pub stderr: FileEvidence,
}

impl Capture {
    pub fn passed(&self) -> bool {
        self.exit_code == Some(0)
            && !self.timed_out
            && self.launch_error.is_none()
            && self.cleanup_error.is_none()
    }
}

struct OwnedChild {
    child: Child,
    terminated: bool,
}

impl OwnedChild {
    fn terminate(&mut self) -> io::Result<()> {
        if self.terminated {
            return Ok(());
        }
        #[cfg(unix)]
        {
            let pid = i32::try_from(self.child.id())
                .map_err(|_| io::Error::other("child PID does not fit pid_t"))?;
            if pid <= 0 {
                return Err(io::Error::other("child PID is not positive"));
            }
            // SAFETY: Command::process_group(0) creates a group led by this
            // spawned child. Its positive PID is checked before negation;
            // SIGKILL targets that owned group, never the controller's group.
            let result = unsafe { libc::kill(-pid, libc::SIGKILL) };
            if result == 0 {
                self.terminated = true;
                return Ok(());
            }
            let error = io::Error::last_os_error();
            if error.raw_os_error() == Some(libc::ESRCH) {
                self.terminated = true;
                return Ok(());
            }
            let _ = self.child.kill();
            Err(error)
        }
        #[cfg(not(unix))]
        {
            let result = match self.child.try_wait()? {
                Some(_) => Ok(()),
                None => self.child.kill(),
            };
            if result.is_ok() {
                self.terminated = true;
            }
            result
        }
    }
}

impl Drop for OwnedChild {
    fn drop(&mut self) {
        let _ = self.terminate();
        // A blocked native child must never make controller cleanup unbounded.
        let _ = self.child.try_wait();
    }
}

/// Capture a native process in an existing private directory. A zero deadline
/// is rejected. Short deadlines are for native fixtures; smoke runs use the
/// fixed 35-second deadline in `run`, preserving the executable's own 20s wait.
pub fn capture(command: &mut Command, directory: &Path, bound: Duration) -> io::Result<Capture> {
    if bound.is_zero() {
        return Err(io::Error::other("process bound must be positive"));
    }
    let stdout_path = directory.join("stdout.bin");
    let stderr_path = directory.join("stderr.bin");
    command
        .stdin(Stdio::null())
        .stdout(private_file(&stdout_path)?)
        .stderr(private_file(&stderr_path)?);
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    let started = Instant::now();
    let mut pid = None;
    let mut status = None;
    let mut timed_out = false;
    let mut launch_error = None;
    let mut cleanup_error = None;
    match command.spawn() {
        Err(error) => launch_error = Some(error.to_string()),
        Ok(child) => {
            pid = Some(child.id());
            let mut owned = OwnedChild {
                child,
                terminated: false,
            };
            loop {
                match owned.child.try_wait() {
                    Ok(Some(value)) => {
                        status = Some(value);
                        break;
                    }
                    Err(error) => {
                        launch_error = Some(error.to_string());
                        break;
                    }
                    Ok(None) => {}
                }
                if started.elapsed() >= bound {
                    timed_out = true;
                    if let Err(error) = owned.terminate() {
                        cleanup_error = Some(error.to_string());
                    }
                    let termination_started = Instant::now();
                    loop {
                        match owned.child.try_wait() {
                            Ok(Some(value)) => {
                                status = Some(value);
                                break;
                            }
                            Err(error) => {
                                launch_error = Some(error.to_string());
                                break;
                            }
                            Ok(None) => {}
                        }
                        if termination_started.elapsed() >= Duration::from_secs(1) {
                            cleanup_error = Some(
                                "direct child remained after the 1-second termination grace".into(),
                            );
                            break;
                        }
                        thread::sleep(Duration::from_millis(10));
                    }
                    break;
                }
                thread::sleep(Duration::from_millis(10).min(bound - started.elapsed().min(bound)));
            }
            if let Err(error) = owned.terminate() {
                cleanup_error = Some(error.to_string());
            }
        }
    }
    let elapsed_millis = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    Ok(Capture {
        pid,
        exit_code: status.as_ref().and_then(ExitStatus::code),
        signal: exit_signal(status.as_ref()),
        timed_out,
        elapsed_millis,
        launch_error,
        cleanup_error,
        termination_scope: if cfg!(unix) {
            "process-group"
        } else {
            "process"
        },
        stdout: fingerprint(&stdout_path)?,
        stderr: fingerprint(&stderr_path)?,
    })
}

fn exit_signal(status: Option<&ExitStatus>) -> Option<i32> {
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        status.and_then(ExitStatusExt::signal)
    }
    #[cfg(not(unix))]
    {
        let _ = status;
        None
    }
}
