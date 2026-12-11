//! Native dependency setup for the provider's initially Node-only build host.
use crate::{Result, external_path, hash, read, tools};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    ffi::OsString,
    fs,
    io::Write,
    path::{Component, Path, PathBuf},
    process::{Command, Stdio},
    time::{SystemTime, UNIX_EPOCH},
};

pub const BINARY: &str = "rust/default-build/bootstrap/krds-build-bootstrap-linux-x64";
pub const MANIFEST: &str = "rust/default-build/bootstrap/bootstrap-manifest.json";
pub const INPUTS: &[&str] = &[
    "package.json",
    "vercel.json",
    "rust/default-build/package.json",
    "rust/default-build/bootstrap-loader.mjs",
    "rust/default-build/Cargo.toml",
    "rust/default-build/Cargo.lock",
    "rust/default-build/src/lib.rs",
    "rust/default-build/src/storage.rs",
    "rust/default-build/src/tools.rs",
    "rust/default-build/src/bootstrap.rs",
    "rust/default-build/src/bootstrap_main.rs",
];
const RUSTUP_URL: &str =
    "https://static.rust-lang.org/rustup/archive/1.28.2/x86_64-unknown-linux-gnu/rustup-init";
const RUSTUP_SHA: &str = "20a06e644b0d9bd2fbdbfd52d42540bdde820ea7df86e92e533c073da0cdd43c";
const NODE_URL: &str = "https://nodejs.org/dist/v22.23.5/node-v22.23.5-linux-x64.tar.xz";
const NODE_SHA: &str = "cdeb8670a0c81f51b4dc4ac61919f9b1ad917b304bf8221eb939570663d240f8";
const ZIG_URL: &str = "https://ziglang.org/download/0.15.2/zig-x86_64-linux-0.15.2.tar.xz";
const ZIG_SHA: &str = "02aa270f183da276e5b5920b1dac44a63f1a49e55050ebde3aecc9eb82f93239";

#[derive(Clone, Deserialize, Serialize)]
struct Seal {
    bytes: u64,
    sha256: String,
}

fn regular(path: &Path) -> Result<Vec<u8>> {
    let meta = fs::symlink_metadata(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if !meta.is_file() || meta.file_type().is_symlink() {
        return Err(format!(
            "Expected an ordinary bootstrap input: {}",
            path.display()
        ));
    }
    read(path)
}

fn matches(path: &Path, seal: &Seal) -> Result<()> {
    let bytes = regular(path)?;
    if bytes.len() as u64 != seal.bytes || hash(&bytes) != seal.sha256 {
        return Err(format!("Bootstrap byte seal changed: {}", path.display()));
    }
    Ok(())
}

fn safe_relative(path: &str) -> bool {
    safe_path(Path::new(path))
}

fn safe_path(path: &Path) -> bool {
    !path.as_os_str().is_empty()
        && path
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
}

pub fn verify_bundle(root: &Path, executable: &Path) -> Result<Value> {
    let manifest: Value =
        serde_json::from_slice(&regular(&root.join(MANIFEST))?).map_err(|e| e.to_string())?;
    if manifest["schema"] != "krds/vercel-native-bootstrap@1"
        || manifest["rust"] != "1.99.1"
        || manifest["target"] != "x86_64-unknown-linux-musl"
        || manifest["binary"]["path"] != BINARY
    {
        return Err("Unsupported or incomplete native bootstrap manifest".into());
    }
    let seals: BTreeMap<String, Seal> =
        serde_json::from_value(manifest["inputs"].clone()).map_err(|e| e.to_string())?;
    if seals.len() != INPUTS.len() || INPUTS.iter().any(|path| !seals.contains_key(*path)) {
        return Err("Native bootstrap source inventory changed".into());
    }
    for (path, seal) in &seals {
        if !safe_relative(path) {
            return Err("Bootstrap input escaped the source inventory".into());
        }
        let selected = root.join(path);
        if !fs::canonicalize(&selected)
            .map_err(|e| e.to_string())?
            .starts_with(root)
        {
            return Err("Bootstrap input is outside the source root".into());
        }
        matches(&selected, seal)?;
    }
    let binary = root.join(BINARY);
    if fs::canonicalize(&binary).map_err(|e| e.to_string())?
        != fs::canonicalize(executable).map_err(|e| e.to_string())?
    {
        return Err("Running bootstrap is not the sealed source artifact".into());
    }
    let seal: Seal =
        serde_json::from_value(manifest["binary"].clone()).map_err(|e| e.to_string())?;
    matches(&binary, &seal)?;
    let bytes = regular(&binary)?;
    if bytes.len() < 20
        || bytes[..4] != *b"\x7fELF"
        || bytes[4] != 2
        || bytes[5] != 1
        || u16::from_le_bytes([bytes[18], bytes[19]]) != 62
    {
        return Err("Bootstrap is not the declared native Linux x64 ELF".into());
    }
    Ok(manifest)
}

fn directory(root: &Path, relative: impl AsRef<Path>) -> Result<PathBuf> {
    let relative = relative.as_ref();
    if !safe_path(relative) {
        return Err("Invalid owned bootstrap directory".into());
    }
    let mut path = root.to_path_buf();
    for part in relative.components() {
        path.push(part);
        match fs::symlink_metadata(&path) {
            Ok(meta) if meta.is_dir() && !meta.file_type().is_symlink() => {}
            Ok(_) => {
                return Err(format!(
                    "Bootstrap directory is not ordinary: {}",
                    path.display()
                ));
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                fs::create_dir(&path).map_err(|e| e.to_string())?;
            }
            Err(error) => return Err(error.to_string()),
        }
    }
    Ok(path)
}

fn fresh_output(root: &Path, requested: Option<PathBuf>) -> Result<PathBuf> {
    let out = if let Some(requested) = requested {
        let out = if requested.is_absolute() {
            requested
        } else {
            root.join(requested)
        };
        let relative = out
            .strip_prefix(root)
            .map_err(|_| "Bootstrap output is outside the source root")?;
        if !safe_path(relative) {
            return Err("Invalid owned bootstrap output path".into());
        }
        if let Some(parent) = relative
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
        {
            directory(root, parent)?;
        }
        out
    } else {
        let base = directory(root, "rust/build/default-vercel-bootstrap")?;
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_nanos();
        base.join(format!("{stamp}-{}", std::process::id()))
    };
    fs::create_dir(&out).map_err(|e| format!("Fresh bootstrap output {}: {e}", out.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&out, fs::Permissions::from_mode(0o700)).map_err(|e| e.to_string())?;
    }
    Ok(out)
}

fn executable(path: &Path) -> Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).map_err(|e| e.to_string())?;
    }
    #[cfg(not(unix))]
    let _ = path;
    Ok(())
}

struct Journal {
    root: PathBuf,
    out: PathBuf,
    environment: Vec<(&'static str, OsString)>,
    rows: Vec<Value>,
}

impl Journal {
    fn command(&self, program: &Path, args: &[OsString]) -> Command {
        let mut command = tools::command(&external_path(program), args, &self.root);
        for (key, value) in &self.environment {
            command.env(key, value);
        }
        command
    }

    fn observe(&mut self, label: &str, mut command: Command) -> Result<()> {
        let number = self.rows.len();
        eprintln!("Preparing Vercel Rust build: {label}");
        let (exit, success, stdout, stderr, launch_error) =
            match command.stdin(Stdio::null()).output() {
                Ok(output) => (
                    output.status.code(),
                    output.status.success(),
                    output.stdout,
                    output.stderr,
                    None,
                ),
                Err(error) => (None, false, Vec::new(), Vec::new(), Some(error.to_string())),
            };
        for (name, bytes) in [("stdout", &stdout), ("stderr", &stderr)] {
            let path = self.out.join(format!("{number:03}.{name}"));
            fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(path)
                .and_then(|mut file| file.write_all(bytes))
                .map_err(|e| e.to_string())?;
        }
        self.rows.push(json!({
            "label":label,"program":command.get_program().to_string_lossy(),
            "argv":command.get_args().map(|arg| arg.to_string_lossy()).collect::<Vec<_>>(),
            "exit":exit,"launch_error":launch_error.as_deref(),"stdout_sha256":hash(&stdout),
            "stderr_sha256":hash(&stderr)
        }));
        fs::write(
            self.out.join("commands.json"),
            serde_json::to_vec_pretty(&self.rows).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        std::io::stdout()
            .write_all(&stdout)
            .map_err(|e| e.to_string())?;
        std::io::stderr()
            .write_all(&stderr)
            .map_err(|e| e.to_string())?;
        if let Some(error) = launch_error {
            return Err(format!(
                "{label} could not start: {error}; launch evidence retained in {}",
                self.out.display()
            ));
        }
        if !success {
            return Err(format!(
                "{label} failed with {exit:?}; streams retained in {}",
                self.out.display()
            ));
        }
        Ok(())
    }

    fn call(&mut self, label: &str, program: &Path, args: Vec<OsString>) -> Result<()> {
        let command = self.command(program, &args);
        self.observe(label, command)
    }

    fn download(&mut self, name: &str, url: &str, expected: &str) -> Result<PathBuf> {
        let path = self.out.join(name);
        self.call(
            name,
            Path::new("curl"),
            vec![
                "--disable".into(),
                "--fail".into(),
                "--silent".into(),
                "--show-error".into(),
                "--location".into(),
                "--proto".into(),
                "=https".into(),
                "--tlsv1.2".into(),
                "--connect-timeout".into(),
                "30".into(),
                "--max-time".into(),
                "600".into(),
                "--output".into(),
                external_path(&path),
                url.into(),
            ],
        )?;
        if hash(&regular(&path)?) != expected {
            return Err(format!("Pinned supplier hash differs: {name}"));
        }
        Ok(path)
    }

    fn unpack(&mut self, archive: &Path) -> Result<()> {
        self.call(
            "unpack checksum-verified supplier archive",
            Path::new("tar"),
            vec![
                "-xJf".into(),
                external_path(archive),
                "-C".into(),
                external_path(&self.out),
            ],
        )
    }
}

fn build_arguments(
    root: &Path,
    phase: &str,
    node: Option<&Path>,
    zig: Option<&Path>,
) -> Vec<OsString> {
    let mut args = vec![
        "+1.99.1".into(),
        "run".into(),
        "--locked".into(),
        "--release".into(),
        "--manifest-path".into(),
        external_path(&root.join("rust/default-build/Cargo.toml")),
        "--bin".into(),
        "krds-default-build".into(),
        "--".into(),
        phase.into(),
        "vercel".into(),
        "--source".into(),
        external_path(root),
    ];
    if let Some(node) = node {
        args.extend(["--node".into(), external_path(node)]);
    }
    if let Some(zig) = zig {
        args.extend(["--zig".into(), external_path(zig)]);
    }
    args
}

fn installed_tools(root: &Path) -> Result<Value> {
    let mut report = tools::check(root, "vercel", None, None)?;
    let output = tools::command(
        "rustup".as_ref(),
        &[
            "target".into(),
            "list".into(),
            "--installed".into(),
            "--toolchain".into(),
            "1.99.1".into(),
        ],
        root,
    )
    .output()
    .map_err(|e| format!("Missing Rust target inventory: {e}"))?;
    if !output.status.success() {
        return Err("Could not verify the installed pinned Rust targets".into());
    }
    let targets = String::from_utf8(output.stdout).map_err(|e| e.to_string())?;
    for target in ["wasm32-unknown-unknown", "x86_64-unknown-linux-gnu"] {
        if !targets.lines().any(|line| line == target) {
            return Err(format!("Missing pinned Rust target: {target}"));
        }
    }
    report["targets"] = json!(targets.lines().collect::<Vec<_>>());
    Ok(report)
}

fn installed_build(root: &Path, installed: &Value) -> Result<Command> {
    let node = installed["node"]
        .as_str()
        .ok_or("Verified installed Node program is missing")?;
    let zig = installed["zig"]
        .as_str()
        .ok_or("Verified installed Zig program is missing")?;
    Ok(tools::command(
        "cargo".as_ref(),
        &build_arguments(root, "build", Some(Path::new(node)), Some(Path::new(zig))),
        root,
    ))
}

pub fn run(args: &[OsString]) -> Result<i32> {
    if args == [OsString::from("--help")] {
        println!(
            "krds-build-bootstrap [--source ROOT] [--isolated [--out NEW_DIRECTORY]]\nVerify the shipped native/source seal, prepare private pinned Vercel tools if missing, and execute the existing Rust producer. An explicit setup directory must be new and within ROOT."
        );
        return Ok(0);
    }
    let mut source = None;
    let mut isolated = false;
    let mut output = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].to_str() {
            Some("--source") if source.is_none() => {
                source = Some(PathBuf::from(
                    args.get(index + 1).ok_or("Missing source root")?,
                ));
                index += 2;
            }
            Some("--isolated") if !isolated => {
                isolated = true;
                index += 1;
            }
            Some("--out") if output.is_none() => {
                output = Some(PathBuf::from(
                    args.get(index + 1).ok_or("Missing output directory")?,
                ));
                index += 2;
            }
            _ => return Err("Invalid or duplicate bootstrap option".into()),
        }
    }
    if output.is_some() && !isolated {
        return Err("An explicit setup output requires --isolated".into());
    }
    if std::env::consts::OS != "linux" || std::env::consts::ARCH != "x86_64" {
        return Err("The provider bootstrap requires an actual Linux x64 host".into());
    }
    let root = fs::canonicalize(source.unwrap_or_else(|| ".".into())).map_err(|e| e.to_string())?;
    let bundle = verify_bundle(&root, &std::env::current_exe().map_err(|e| e.to_string())?)?;
    let installed = installed_tools(&root);
    if !isolated && let Ok(report) = &installed {
        let mut command = installed_build(&root, report)?;
        return command
            .status()
            .map(|status| status.code().unwrap_or(1))
            .map_err(|e| e.to_string());
    }
    let out = fresh_output(&root, output)?;
    fs::write(
        out.join("bootstrap-input.json"),
        serde_json::to_vec_pretty(&json!({"schema":"krds/vercel-private-tools@1",
            "bundle":bundle,"isolated":isolated,"initial_tools":installed.as_ref().ok(),
            "initial_tools_error":installed.as_ref().err(),"account_calls":0}))
        .map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    let cargo_home = directory(&out, "cargo")?;
    let rustup_home = directory(&out, "rustup")?;
    let tool_root = directory(&out, "tools")?;
    let target = directory(&out, "cargo-target")?;
    let mut journal = Journal {
        root: root.clone(),
        out: out.clone(),
        rows: Vec::new(),
        environment: vec![
            ("CARGO_HOME", cargo_home.as_os_str().to_owned()),
            ("RUSTUP_HOME", rustup_home.as_os_str().to_owned()),
            ("CARGO_TARGET_DIR", target.as_os_str().to_owned()),
        ],
    };
    let rustup_init = journal.download("rustup-init", RUSTUP_URL, RUSTUP_SHA)?;
    executable(&rustup_init)?;
    journal.call(
        "private pinned Rust toolchain",
        &rustup_init,
        vec![
            "-y".into(),
            "--no-modify-path".into(),
            "--profile".into(),
            "minimal".into(),
            "--default-toolchain".into(),
            "1.99.1".into(),
        ],
    )?;
    let cargo_bin = cargo_home.join("bin");
    let mut paths = vec![cargo_bin.clone(), tool_root.join("bin")];
    if let Some(original) = std::env::var_os("PATH") {
        paths.extend(std::env::split_paths(&original));
    }
    journal.environment.push((
        "PATH",
        std::env::join_paths(paths).map_err(|e| e.to_string())?,
    ));
    let rustup = cargo_bin.join("rustup");
    journal.call(
        "actual WASM and Linux Rust targets",
        &rustup,
        vec![
            "target".into(),
            "add".into(),
            "wasm32-unknown-unknown".into(),
            "x86_64-unknown-linux-gnu".into(),
            "--toolchain".into(),
            "1.99.1".into(),
        ],
    )?;
    let cargo = cargo_bin.join("cargo");
    for (package, version) in [
        ("wasm-bindgen-cli", "0.2.130"),
        ("cargo-zigbuild", "0.24.1"),
    ] {
        journal.call(
            package,
            &cargo,
            vec![
                "+1.99.1".into(),
                "install".into(),
                package.into(),
                "--version".into(),
                version.into(),
                "--locked".into(),
                "--root".into(),
                external_path(&tool_root),
            ],
        )?;
    }
    let node_archive = journal.download("node.tar.xz", NODE_URL, NODE_SHA)?;
    journal.unpack(&node_archive)?;
    let zig_archive = journal.download("zig.tar.xz", ZIG_URL, ZIG_SHA)?;
    journal.unpack(&zig_archive)?;
    let node = out.join("node-v22.23.5-linux-x64/bin/node");
    let zig = out.join("zig-x86_64-linux-0.15.2/zig");
    journal.call(
        "verify every installed pinned tool",
        &cargo,
        build_arguments(&root, "check-tools", Some(&node), Some(&zig)),
    )?;
    journal.call(
        "existing production Rust Vercel producer",
        &cargo,
        build_arguments(&root, "build", Some(&node), Some(&zig)),
    )?;
    verify_bundle(&root, &std::env::current_exe().map_err(|e| e.to_string())?)?;
    let payload = root.join("rust/default-build/.vercel/output");
    fs::write(out.join("result.json"), serde_json::to_vec_pretty(&json!({
        "schema":"krds/vercel-bootstrap-result@1","completed":true,"account_calls":0,
        "setup_directory":out,"bundle_manifest_sha256":hash(&regular(&root.join(MANIFEST))?),
        "payload_directory":payload,
        "site_manifest_sha256":hash(&regular(&payload.join("static/public/rust-assets.json"))?),
        "executable_sha256":hash(&regular(&payload.join("functions/api/generate.func/executable"))?),
        "routing_config_sha256":hash(&regular(&payload.join("config.json"))?),
    })).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document;
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    struct Fixture(PathBuf);
    impl Fixture {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "krds-native-bootstrap-test-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&path).unwrap();
            let root = fs::canonicalize(path).unwrap();
            let mut inputs = BTreeMap::new();
            for path in INPUTS {
                let selected = root.join(path);
                fs::create_dir_all(selected.parent().unwrap()).unwrap();
                fs::write(&selected, path.as_bytes()).unwrap();
                inputs.insert(
                    *path,
                    json!({"bytes":path.len(),"sha256":hash(path.as_bytes())}),
                );
            }
            let binary = root.join(BINARY);
            fs::create_dir_all(binary.parent().unwrap()).unwrap();
            let mut elf = vec![0; 64];
            elf[..4].copy_from_slice(b"\x7fELF");
            elf[4] = 2;
            elf[5] = 1;
            elf[18] = 62;
            fs::write(&binary, &elf).unwrap();
            fs::write(
                root.join(MANIFEST),
                serde_json::to_vec(&json!({
                    "schema":"krds/vercel-native-bootstrap@1","rust":"1.99.1",
                    "target":"x86_64-unknown-linux-musl",
                    "binary":{"path":BINARY,"bytes":elf.len(),"sha256":hash(&elf)},"inputs":inputs
                }))
                .unwrap(),
            )
            .unwrap();
            Self(root)
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    #[cfg(unix)]
    #[test]
    fn selected_installed_tools_reach_the_native_producer_without_environment_overrides() {
        use std::os::unix::fs::PermissionsExt;
        let f = Fixture::new();
        let bin = directory(&f.0, "probe-bin").unwrap();
        let cargo = bin.join("cargo");
        fs::write(
            &cargo,
            b"#!/bin/sh\nwhile [ \"$#\" -gt 0 ]; do\ncase \"$1\" in\n--node) selected_node=$2; shift ;;\n--zig) selected_zig=$2; shift ;;\nesac\nshift\ndone\n[ \"$selected_node\" = \"$PROBE_NODE\" ] || exit 71\n[ \"$selected_zig\" = \"$PROBE_ZIG\" ] || exit 72\nprintf '%s\\n' 'verified tools reached producer'\n",
        )
        .unwrap();
        fs::set_permissions(&cargo, fs::Permissions::from_mode(0o755)).unwrap();
        let node = f.0.join("selected Node 😀/bin/node");
        let zig = f.0.join("selected Zig 😀/zig");
        let mut command = installed_build(&f.0, &json!({"node":node,"zig":zig})).unwrap();
        let output = command
            .env("PATH", &bin)
            .env_remove("KRDS_NODE_BINARY")
            .env_remove("KRDS_ZIG_BINARY")
            .env("PROBE_NODE", &node)
            .env("PROBE_ZIG", &zig)
            .output()
            .unwrap();
        assert!(output.status.success());
        assert_eq!(output.stdout, b"verified tools reached producer\n");
        assert!(output.stderr.is_empty());
    }

    #[test]
    fn unchanged_native_bundle_verifies_but_altered_source_and_binary_fail() {
        let f = Fixture::new();
        let binary = f.0.join(BINARY);
        assert!(verify_bundle(&f.0, &binary).is_ok());
        fs::write(f.0.join(INPUTS[0]), b"changed").unwrap();
        assert!(verify_bundle(&f.0, &binary).is_err());
        let f = Fixture::new();
        let binary = f.0.join(BINARY);
        fs::write(&binary, b"changed executable").unwrap();
        assert!(verify_bundle(&f.0, &binary).is_err());
    }
    #[test]
    fn missing_extra_and_unsealed_manifest_inputs_fail() {
        for mode in 0..3 {
            let f = Fixture::new();
            let mut m = document(&f.0.join(MANIFEST)).unwrap();
            match mode {
                0 => {
                    m["inputs"].as_object_mut().unwrap().remove(INPUTS[0]);
                }
                1 => {
                    m["inputs"][".env"] = json!({"bytes":0,"sha256":hash(b"")});
                }
                _ => {
                    m["target"] = json!("other-target");
                }
            }
            fs::write(f.0.join(MANIFEST), serde_json::to_vec(&m).unwrap()).unwrap();
            assert!(verify_bundle(&f.0, &f.0.join(BINARY)).is_err());
        }
    }
    #[test]
    fn owned_directory_rejects_files_and_parent_traversal() {
        let f = Fixture::new();
        fs::write(f.0.join("collision"), b"keep").unwrap();
        assert!(directory(&f.0, "collision/child").is_err());
        assert!(directory(&f.0, "../escape").is_err());
        assert_eq!(fs::read(f.0.join("collision")).unwrap(), b"keep");
    }
    #[test]
    fn missing_tool_launch_retains_the_attempt_and_exact_empty_streams() {
        let f = Fixture::new();
        let out = directory(&f.0, "attempt").unwrap();
        let mut journal = Journal {
            root: f.0.clone(),
            out: out.clone(),
            environment: Vec::new(),
            rows: Vec::new(),
        };
        let missing = f.0.join("absent-tool");
        let error = journal
            .call("missing-tool", &missing, Vec::new())
            .unwrap_err();
        assert!(error.contains("could not start") && error.contains("launch evidence retained"));
        let rows = document(&out.join("commands.json")).unwrap();
        assert_eq!(rows[0]["program"], missing.to_string_lossy().as_ref());
        assert!(rows[0]["exit"].is_null());
        assert!(
            rows[0]["launch_error"]
                .as_str()
                .is_some_and(|error| !error.is_empty())
        );
        assert_eq!(fs::read(out.join("000.stdout")).unwrap(), b"");
        assert_eq!(fs::read(out.join("000.stderr")).unwrap(), b"");
    }
    #[test]
    fn explicit_setup_is_fresh_and_cannot_escape_the_owned_root() {
        let f = Fixture::new();
        let out = fresh_output(&f.0, Some("new/setup".into())).unwrap();
        assert_eq!(out, f.0.join("new/setup"));
        fs::write(out.join("retain"), b"original").unwrap();
        assert!(fresh_output(&f.0, Some("new/setup".into())).is_err());
        assert_eq!(fs::read(out.join("retain")).unwrap(), b"original");
        assert!(fresh_output(&f.0, Some("../escape".into())).is_err());
        assert!(fresh_output(&f.0, Some(f.0.parent().unwrap().join("outside"))).is_err());
    }
    #[test]
    #[cfg(unix)]
    fn source_symlink_replacement_is_rejected() {
        let f = Fixture::new();
        let path = f.0.join(INPUTS[0]);
        let saved = f.0.join("saved");
        fs::rename(&path, &saved).unwrap();
        std::os::unix::fs::symlink(&saved, &path).unwrap();
        assert!(verify_bundle(&f.0, &f.0.join(BINARY)).is_err());
    }
}
