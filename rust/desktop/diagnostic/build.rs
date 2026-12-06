use std::{env, io, process::Command};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed=build.rs");
    let rustc = env::var_os("RUSTC").ok_or_else(|| io::Error::other("RUSTC is absent"))?;
    let mut command = Command::new(rustc);
    command.arg("--version").env_clear();
    for key in [
        "PATH",
        "RUSTUP_HOME",
        "CARGO_HOME",
        "HOME",
        "USERPROFILE",
        "SystemRoot",
        "SYSTEMROOT",
        "WINDIR",
    ] {
        if let Some(value) = env::var_os(key) {
            command.env(key, value);
        }
    }
    command.env("RUSTUP_TOOLCHAIN", "1.99.1");
    let output = command.output()?;
    let version = std::str::from_utf8(&output.stdout)?.trim();
    if !output.status.success() || !version.starts_with("rustc 1.99.1 ") {
        return Err(io::Error::other("diagnostic requires exactly Rust 1.99.1").into());
    }
    println!("cargo:rustc-env=KRDS_DIAGNOSTIC_RUSTC={version}");
    Ok(())
}
