//! Reuse installed pinned tools. Acquisitions remain explicit operator commands.
use crate::{Result, external_path, read};
use serde_json::{Value, json};
use std::{
    ffi::{OsStr, OsString},
    fs,
    path::{Path, PathBuf},
    process::Command,
};

pub const NODE: &str = "v22.23.5";
pub const PACKAGES: [(&str, &str); 4] = [
    ("@vercel/rust", "24.0.0"),
    ("@vercel/build-utils", "15.1.0"),
    ("@vercel/routing-utils", "6.6.0"),
    ("wrangler", "4.171.0"),
];

pub fn command(program: &OsStr, args: &[OsString], cwd: &Path) -> Command {
    let mut command = Command::new(program);
    command.args(args).current_dir(cwd).env_clear();
    // Preserve tool/cache locations and compiler settings without forwarding
    // application keys, deployment tokens, or npm authentication configuration.
    for key in [
        "PATH",
        "HOME",
        "USERPROFILE",
        "RUSTUP_HOME",
        "CARGO_HOME",
        "CARGO_TARGET_DIR",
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
        "TMPDIR",
        "TMP",
        "TEMP",
    ] {
        if let Some(value) = std::env::var_os(key) {
            command.env(key, value);
        }
    }
    command
        .env("RUSTUP_TOOLCHAIN", "1.99.1")
        .env("CARGO_BUILD_JOBS", "4")
        .env("WRANGLER_SEND_METRICS", "false")
        .env("CI", "true")
        .env("GIT_TERMINAL_PROMPT", "0");
    command
}

fn version(
    program: &OsStr,
    args: &[OsString],
    root: &Path,
    expected: &str,
    prefix: bool,
) -> Result<String> {
    let output = command(program, args, root).output().map_err(|e| {
        format!(
            "Missing pinned tool {}: {e}; see rust/default-build/README.md",
            program.to_string_lossy()
        )
    })?;
    let actual = String::from_utf8(output.stdout).map_err(|e| e.to_string())?;
    let actual = actual.trim();
    let valid = if prefix {
        actual.starts_with(&format!("{expected} "))
    } else {
        actual == expected
    };
    if !output.status.success() || !valid {
        return Err(format!(
            "Expected {expected}, found {actual}; see rust/default-build/README.md"
        ));
    }
    Ok(actual.into())
}

pub fn packages(root: &Path) -> Result<Value> {
    let runner = root.join("rust/research/platform-runner");
    let mut installed = serde_json::Map::new();
    for (name, expected) in PACKAGES {
        let path = runner.join("node_modules").join(name).join("package.json");
        let package: Value = serde_json::from_slice(&read(&path).map_err(|_| {
            "Install the committed platform-runner lockfile with npm ci; see rust/default-build/README.md".to_owned()
        })?).map_err(|e| e.to_string())?;
        if package["version"] != expected {
            return Err(format!(
                "Expected {name}@{expected}; rerun the documented npm ci"
            ));
        }
        installed.insert(name.into(), json!(expected));
    }
    Ok(Value::Object(installed))
}

pub fn node(root: &Path, explicit: Option<&Path>) -> Result<PathBuf> {
    let candidate = explicit
        .map(Path::to_owned)
        .or_else(|| std::env::var_os("KRDS_NODE_BINARY").map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("node"));
    version(
        candidate.as_os_str(),
        &["--version".into()],
        root,
        NODE,
        false,
    )?;
    Ok(candidate)
}

fn native_header(bytes: &[u8]) -> bool {
    bytes.starts_with(b"\x7fELF")
        || bytes.starts_with(b"MZ")
        || bytes.starts_with(&[0xcf, 0xfa, 0xed, 0xfe])
        || bytes.starts_with(&[0xfe, 0xed, 0xfa, 0xcf])
        || bytes.starts_with(&[0xca, 0xfe, 0xba, 0xbe])
}

pub fn zig(root: &Path, explicit: Option<&Path>) -> Result<PathBuf> {
    let executable = if cfg!(windows) { "zig.exe" } else { "zig" };
    let mut candidates = Vec::new();
    if let Some(path) = explicit {
        candidates.push(path.to_owned());
    } else if let Some(path) = std::env::var_os("KRDS_ZIG_BINARY") {
        candidates.push(path.into());
    } else {
        for directory in [
            "rust/research/platform-runner/.tools/zig-aarch64-macos-0.15.2",
            "rust/build/deploy-tools/zig-x86_64-linux-0.15.2",
            "rust/build/default-tools/zig-x86_64-linux-0.15.2",
            "rust/build/default-tools/zig-aarch64-macos-0.15.2",
        ] {
            candidates.push(root.join(directory).join(executable));
        }
        if let Some(path) = std::env::var_os("PATH") {
            candidates.extend(std::env::split_paths(&path).map(|p| p.join(executable)));
        }
    }
    for candidate in candidates {
        if !candidate.is_file() {
            continue;
        }
        // A Python or shell shim is not the selected native Zig implementation.
        let mut file = fs::File::open(&candidate).map_err(|e| e.to_string())?;
        let mut header = [0u8; 8];
        use std::io::Read;
        if file.read(&mut header).map_err(|e| e.to_string())? < 4 || !native_header(&header) {
            continue;
        }
        let path = fs::canonicalize(candidate).map_err(|e| e.to_string())?;
        version(
            &external_path(&path),
            &["version".into()],
            root,
            "0.15.2",
            false,
        )?;
        return Ok(path);
    }
    Err(
        "Native Zig 0.15.2 is required; set KRDS_ZIG_BINARY or follow rust/default-build/README.md"
            .into(),
    )
}

pub fn check(
    root: &Path,
    platform: &str,
    explicit_node: Option<&Path>,
    explicit_zig: Option<&Path>,
) -> Result<Value> {
    let cargo = version(
        OsStr::new("cargo"),
        &["+1.99.1".into(), "--version".into()],
        root,
        "cargo 1.99.1",
        true,
    )?;
    let bindgen = version(
        OsStr::new("wasm-bindgen"),
        &["--version".into()],
        root,
        "wasm-bindgen 0.2.130",
        false,
    )?;
    let mut report = json!({"cargo":cargo,"wasm-bindgen":bindgen});
    if platform != "native" {
        report["node"] = json!(node(root, explicit_node)?.to_string_lossy());
        report["packages"] = packages(root)?;
    }
    if platform == "cloudflare" {
        report["worker-build"] = json!(version(
            OsStr::new("worker-build"),
            &["--version".into()],
            root,
            "0.9.0",
            false
        )?);
    }
    if platform == "vercel" {
        report["cargo-zigbuild"] = json!(version(
            OsStr::new("cargo-zigbuild"),
            &["--version".into()],
            root,
            "cargo-zigbuild 0.24.1",
            false
        )?);
        report["zig"] = json!(zig(root, explicit_zig)?.to_string_lossy());
    }
    Ok(report)
}
