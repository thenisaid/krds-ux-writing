//! Test-only Chromium executable wrapper: all non-loopback traffic is rejected locally.
#[cfg(unix)]
use std::os::unix::process::CommandExt;
use std::{env, process::Command};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let executable = env::var_os("KRDS_REAL_CHROMIUM").ok_or("KRDS_REAL_CHROMIUM missing")?;
    let proxy = env::var("KRDS_REJECT_PROXY")?;
    if !proxy.starts_with("127.0.0.1:") {
        return Err("Reject proxy must be loopback".into());
    }
    let mut command = Command::new(executable);
    command
        .args(env::args_os().skip(1))
        .arg(format!("--proxy-server=http://{proxy}"))
        .args([
            "--proxy-bypass-list=127.0.0.1;localhost;[::1]",
            "--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE localhost, EXCLUDE 127.0.0.1",
            "--disable-quic",
            "--force-webrtc-ip-handling-policy=disable_non_proxied_udp",
        ]);
    #[cfg(unix)]
    return Err(command.exec().into());
    #[cfg(not(unix))]
    {
        std::process::exit(command.status()?.code().unwrap_or(1));
    }
}
