//! Independently anchored qualification of the shipped Node-only provider entry.
use crate::{Result, files, platform, proofs, runner::Runner, stage};
use serde_json::{Value, json};
use std::{collections::BTreeSet, fs, path::Path, process::Command};

pub const MANIFEST: &str = "rust/default-build/bootstrap/bootstrap-manifest.json";
pub const MANIFEST_SHA256: &str =
    "81884b5ccc6c8771ee6cd1e1b3bd476c0e03184bd75bdbb734a42a34160044fe";
pub const BINARY: &str = "rust/default-build/bootstrap/krds-build-bootstrap-linux-x64";
pub const BINARY_SHA256: &str = "2fa95d492a793bc3af82a103710dd4a6631470085c378c082e7ca12a8848c341";
pub const LOADER: &str = "rust/default-build/bootstrap-loader.mjs";
pub const SETUP: &str = "rust/build/default-vercel-bootstrap/ci-isolated-1";
pub const SYSTEM_PATH: &str = "/usr/bin:/bin";
const INPUTS: &[&str] = &[
    "package.json",
    "vercel.json",
    "rust/default-build/package.json",
    LOADER,
    "rust/default-build/Cargo.toml",
    "rust/default-build/Cargo.lock",
    "rust/default-build/src/lib.rs",
    "rust/default-build/src/storage.rs",
    "rust/default-build/src/tools.rs",
    "rust/default-build/src/bootstrap.rs",
    "rust/default-build/src/bootstrap_main.rs",
];
const REQUIRED_PREPARATION: &[&str] = &[
    "private pinned Rust toolchain",
    "actual WASM and Linux Rust targets",
    "wasm-bindgen-cli",
    "cargo-zigbuild",
    "verify every installed pinned tool",
    "existing production Rust Vercel producer",
];

fn regular(root: &Path, relative: &Path) -> Result<Vec<u8>> {
    if !files::safe_relative(relative) {
        return Err("bootstrap qualification path escaped its owned root".into());
    }
    let mut path = root.to_path_buf();
    for part in relative.components() {
        if !fs::symlink_metadata(&path).is_ok_and(|m| m.is_dir() && !m.file_type().is_symlink()) {
            return Err(format!(
                "bootstrap parent must be an ordinary directory: {}",
                path.display()
            ));
        }
        path.push(part);
    }
    let metadata = fs::symlink_metadata(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    if !metadata.is_file() || metadata.file_type().is_symlink() {
        return Err(format!(
            "bootstrap input must be an ordinary file: {}",
            path.display()
        ));
    }
    files::read(&path)
}

fn document(root: &Path, relative: &str) -> Result<Value> {
    serde_json::from_slice(&regular(root, Path::new(relative))?).map_err(|e| e.to_string())
}

fn sealed(root: &Path, relative: &str, bytes: &Value, hash: &Value) -> Result<()> {
    let observed = regular(root, Path::new(relative))?;
    let consumed = files::hash(&observed);
    if bytes.as_u64() != Some(observed.len() as u64) || hash.as_str() != Some(&consumed) {
        return Err(format!(
            "bootstrap input seal changed: {relative}; expected bytes {bytes}, SHA-256 {hash}; consumed bytes {}, SHA-256 {consumed}",
            observed.len()
        ));
    }
    Ok(())
}

/// Byte custody only; actual isolated execution and full runtime remain required.
pub fn bundle(source: &Path) -> Result<Value> {
    let bytes = regular(source, Path::new(MANIFEST))?;
    let consumed = files::hash(&bytes);
    if consumed != MANIFEST_SHA256 {
        return Err(format!(
            "bootstrap manifest seal changed; expected SHA-256 {MANIFEST_SHA256}, consumed SHA-256 {consumed}"
        ));
    }
    let manifest: Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    let inputs = manifest["inputs"]
        .as_object()
        .ok_or("bootstrap source inventory missing")?;
    if manifest["schema"] != "krds/vercel-native-bootstrap@1"
        || manifest["rust"] != crate::RUST_VERSION
        || manifest["target"] != "x86_64-unknown-linux-musl"
        || manifest["binary"]["path"] != BINARY
        || manifest["binary"]["sha256"] != BINARY_SHA256
        || manifest["binary"]["mode"] != 0o755
        || inputs.len() != INPUTS.len()
        || INPUTS.iter().any(|path| !inputs.contains_key(*path))
    {
        return Err("bootstrap source/binary inventory or pinned contract changed".into());
    }
    sealed(
        source,
        BINARY,
        &manifest["binary"]["bytes"],
        &manifest["binary"]["sha256"],
    )?;
    #[cfg(unix)]
    if files::mode(&source.join(BINARY))? != 0o755 {
        return Err("bootstrap executable mode differs from sealed 0755".into());
    }
    for (path, seal) in inputs {
        sealed(source, path, &seal["bytes"], &seal["sha256"])?;
    }
    Ok(manifest)
}

fn system_command(
    runner: &Runner,
    program: &str,
    args: &[String],
    source: &Path,
) -> Result<Command> {
    let mut command = runner.command(program, args, source)?;
    command.env("PATH", SYSTEM_PATH);
    for key in [
        "RUSTUP_HOME",
        "CARGO_HOME",
        "CARGO_TARGET_DIR",
        "RUSTUP_TOOLCHAIN",
        "CC",
        "CXX",
        "AR",
    ] {
        command.env_remove(key);
    }
    Ok(command)
}

pub fn isolated_command(
    source: &Path,
    node: &Path,
    setup: &Path,
    runner: &Runner,
) -> Result<Command> {
    let relative = setup
        .strip_prefix(source)
        .map_err(|_| "bootstrap setup is outside source")?;
    if !files::safe_relative(relative) || !node.is_absolute() {
        return Err(
            "bootstrap qualification requires an absolute Node and new source-relative setup"
                .into(),
        );
    }
    system_command(
        runner,
        &files::p(node)?,
        &[
            files::p(&source.join(LOADER))?,
            files::p(source)?,
            "--isolated".into(),
            "--out".into(),
            files::p(setup)?,
        ],
        source,
    )
}

/// Validate setup telemetry and actual output anchors before runtime consumption.
/// This never substitutes for the unchanged full production runtime comparison.
pub fn validate_reports(source: &Path, setup: &Path) -> Result<Value> {
    let manifest = bundle(source)?;
    let input = document(setup, "bootstrap-input.json")?;
    if input["schema"] != "krds/vercel-private-tools@1"
        || input["isolated"] != true
        || input.get("initial_tools") != Some(&Value::Null)
        || input["initial_tools_error"]
            .as_str()
            .is_none_or(str::is_empty)
        || input["account_calls"] != 0
        || input["bundle"] != manifest
    {
        return Err(
            "bootstrap did not report isolated missing-tool preparation from the sealed bundle"
                .into(),
        );
    }
    let commands = document(setup, "commands.json")?;
    let rows = commands
        .as_array()
        .filter(|rows| !rows.is_empty())
        .ok_or("bootstrap preparation commands are missing")?;
    let mut labels = BTreeSet::new();
    let mut streams = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        let label = row["label"]
            .as_str()
            .filter(|s| !s.is_empty())
            .ok_or("bootstrap command label missing")?;
        labels.insert(label);
        if row["exit"] != 0
            || row.get("launch_error") != Some(&Value::Null)
            || row["program"].as_str().is_none_or(str::is_empty)
            || row["argv"]
                .as_array()
                .is_none_or(|args| args.iter().any(|arg| !arg.is_string()))
        {
            return Err(format!("bootstrap preparation did not complete: {label}"));
        }
        for suffix in ["stdout", "stderr"] {
            let relative = format!("{index:03}.{suffix}");
            let bytes = regular(setup, Path::new(&relative))?;
            let sha = files::hash(&bytes);
            if row[format!("{suffix}_sha256")] != sha {
                return Err(format!(
                    "bootstrap preparation stream seal differs: {relative}; consumed SHA-256 {sha}"
                ));
            }
            streams.push(json!({"path":relative,"bytes":bytes.len(),"sha256":sha}));
        }
    }
    for label in REQUIRED_PREPARATION {
        if !labels.contains(label) || rows.iter().filter(|row| row["label"] == *label).count() != 1
        {
            return Err(format!(
                "bootstrap omitted or duplicated required preparation: {label}"
            ));
        }
    }
    let result = document(setup, "result.json")?;
    let payload = source.join("rust/default-build/.vercel/output");
    if result["schema"] != "krds/vercel-bootstrap-result@1"
        || result["completed"] != true
        || result["account_calls"] != 0
        || result["setup_directory"] != json!(setup)
        || result["payload_directory"] != json!(payload)
        || result["bundle_manifest_sha256"] != MANIFEST_SHA256
    {
        return Err(
            "bootstrap result omitted completion or exact owned bundle/output paths".into(),
        );
    }
    let mut anchors = Vec::new();
    for (relative, field) in [
        ("static/public/rust-assets.json", "site_manifest_sha256"),
        (
            "functions/api/generate.func/executable",
            "executable_sha256",
        ),
        ("config.json", "routing_config_sha256"),
    ] {
        let bytes = regular(&payload, Path::new(relative))?;
        let sha = files::hash(&bytes);
        if result[field] != sha {
            return Err(format!(
                "bootstrap produced output seal differs: {relative}; expected {}, consumed SHA-256 {sha}",
                result[field]
            ));
        }
        anchors.push(json!({"path":payload.join(relative),"bytes":bytes.len(),"sha256":sha}));
    }
    Ok(
        json!({"input":input,"commands":commands,"streams":streams,"result":result,
        "independent_output_anchors":anchors,"full_runtime_qualification_still_required":true}),
    )
}

pub fn retain_preparation(setup: &Path, out: &Path) -> Result<Value> {
    if !setup.exists() {
        return Ok(json!({"setup_created":false,"files":[]}));
    }
    let retained = files::reserve(&out.join("bootstrap-tools-evidence"))?;
    let mut paths = fs::read_dir(setup)
        .map_err(|e| e.to_string())?
        .map(|entry| entry.map(|entry| entry.path()).map_err(|e| e.to_string()))
        .collect::<Result<Vec<_>>>()?;
    paths.sort();
    let mut rows = Vec::new();
    for path in paths {
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if !matches!(
            name,
            "bootstrap-input.json" | "commands.json" | "result.json"
        ) && !(name.len() == 10
            && name.as_bytes()[..3].iter().all(u8::is_ascii_digit)
            && matches!(&name[3..], ".stdout" | ".stderr"))
        {
            continue;
        }
        let bytes = regular(setup, Path::new(name))?;
        files::create(&retained.join(name), &bytes)?;
        rows.push(json!({"source":path,"retained":retained.join(name),"bytes":bytes.len(),"sha256":files::hash(&bytes)}));
    }
    Ok(json!({"setup_created":true,"files":rows}))
}

pub fn run(source: &Path, node: &Path, runner: &mut Runner) -> Result<Value> {
    if std::env::consts::OS != "linux" || std::env::consts::ARCH != "x86_64" {
        return Err(
            "isolated provider bootstrap qualification requires actual Linux x86-64".into(),
        );
    }
    let consumed = bundle(source);
    files::json(
        &runner.out.join("bootstrap-bundle.json"),
        &json!({
        "manifest_sha256":MANIFEST_SHA256,"bundle":consumed.as_ref().ok(),"error":consumed.as_ref().err()}),
    )?;
    let consumed = consumed?;
    let before = stage::guarded(source)?;
    let setup = source.join(SETUP);
    let outcome = (|| -> Result<Value> {
        if !node.is_absolute() {
            return Err("pinned Node program must be an absolute path".into());
        }
        let node = fs::canonicalize(node).map_err(|e| e.to_string())?;
        let version = system_command(runner, &files::p(&node)?, &["--version".into()], source)?;
        let version = runner.run_command("initial absolute pinned Node 22.23.5", version)?;
        if version.stdout.utf8.as_deref().map(str::trim) != Some("v22.23.5") {
            return Err("isolated bootstrap Node version differs from pinned 22.23.5".into());
        }
        let node_bytes = files::read(&node)?;
        files::json(
            &runner.out.join("initial-node.json"),
            &json!({
            "program":node,"version":"22.23.5","bytes":node_bytes.len(),"sha256":files::hash(&node_bytes),"path":SYSTEM_PATH}),
        )?;
        for tool in ["cargo", "wasm-bindgen", "cargo-zigbuild", "zig"] {
            let probe = format!(
                "if command -v {tool}; then exit 1; else printf '%s\\n' '{tool} unavailable on system-only PATH'; fi"
            );
            let command = system_command(runner, "/bin/sh", &["-c".into(), probe], source)?;
            runner.run_command(&format!("independent initial absence of {tool}"), command)?;
        }
        match fs::symlink_metadata(&setup) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.to_string()),
            Ok(_) => {
                return Err(format!(
                    "refusing bootstrap setup collision at {}",
                    setup.display()
                ));
            }
        }
        runner.run(
            "unchanged locked production runtime verifier dependencies",
            "npm",
            &["ci".into(), "--no-audit".into(), "--no-fund".into()],
            &source.join("rust/research/platform-runner"),
        )?;
        let command = isolated_command(source, &node, &setup, runner)?;
        runner.run_command(
            "shipped sealed ELF via provider loader with fresh pinned private tools",
            command,
        )?;
        let prepared = validate_reports(source, &setup)?;
        files::json(&runner.out.join("bootstrap-prepared.json"), &prepared)?;
        krds_package::verify_site(&source.join("rust/default-build/.vercel/output/static/public"))?;
        let verifier = runner.command(
            &files::p(&node)?,
            &[
                files::p(&source.join("rust/research/platform-runner/verify-vercel.mjs"))?,
                files::p(&source.join("rust/default-build"))?,
                files::p(&runner.out.join("bootstrap-vercel-runtime.json"))?,
                "--timeouts".into(),
            ],
            source,
        )?;
        runner.run_command(
            "unchanged complete Vercel runtime comparison on isolated bootstrap ELF",
            verifier,
        )?;
        let runtime: Value = serde_json::from_slice(&files::read(
            &runner.out.join("bootstrap-vercel-runtime.json"),
        )?)
        .map_err(|e| e.to_string())?;
        let runtime = platform::qualify(&runtime, "vercel")?;
        let after = validate_reports(source, &setup)?;
        if prepared != after {
            return Err("runtime verifier changed bootstrap telemetry or output anchors".into());
        }
        let archives = files::reserve(&runner.out.join("archives"))?;
        let payload = files::archive(
            &source.join("rust/default-build/.vercel/output"),
            &archives.join("isolated-vercel-output.tar.gz"),
        )?;
        Ok(json!({"prepared":prepared,"runtime":runtime,"payload_archive":payload}))
    })();
    let retained = retain_preparation(&setup, &runner.out);
    let after = stage::guarded(source);
    let bundle_after = bundle(source);
    let unchanged = after.as_ref().is_ok_and(|after| *after == before)
        && bundle_after.as_ref().is_ok_and(|after| *after == consumed);
    let report = json!({"schema":"krds/isolated-provider-bootstrap-qualification@1",
        "passed":outcome.is_ok() && retained.is_ok() && unchanged,
        "bundle":consumed,"initial_path":SYSTEM_PATH,"setup":setup,
        "bundle_after":bundle_after.as_ref().ok(),"bundle_after_error":bundle_after.as_ref().err(),
        "qualification":outcome.as_ref().ok(),"error":outcome.as_ref().err(),
        "retained_preparation":retained.as_ref().ok(),"retention_error":retained.as_ref().err(),
        "changed_guarded_inputs":after.as_ref().ok().map(|after| proofs::input_changes(&before, after)),
        "source_guard_error":after.as_ref().err(),"sources_locks_records_assertions_unchanged":unchanged,
        "required_vercel_fixtures":253,"required_vercel_requests":344,"required_vercel_routes":27,
        "explicit_authored_skips":24,"full_runtime_timeouts_required":true});
    files::json(&runner.out.join("isolated-bootstrap.json"), &report)?;
    outcome?;
    retained?;
    if !unchanged {
        return Err("isolated bootstrap qualification changed guarded sources, locks, records or assertions".into());
    }
    Ok(report)
}
