//! Independently anchored qualification of the shipped Node-only provider entry.
use crate::{Result, files, platform, proofs, runner::Runner, stage};
use serde_json::{Value, json};
use std::{collections::BTreeSet, fs, path::Path, process::Command};

pub const MANIFEST: &str = "rust/default-build/bootstrap/bootstrap-manifest.json";
pub const MANIFEST_SHA256: &str =
    "b38787f56c81a9bd82714390533c950517da4eee09393a576242e1e375eefa56";
pub const BINARY: &str = "rust/default-build/bootstrap/krds-build-bootstrap-linux-x64";
pub const BINARY_SHA256: &str = "50bd538dcdc023e61a13e4dd921590bfeb6fbd7758c342bd377dd1d868b964f6";
pub const LOADER: &str = "rust/default-build/bootstrap-loader.mjs";
pub const SETUP: &str = "rust/build/default-vercel-bootstrap/ci-isolated-1";
pub const SYSTEM_PATH: &str = "/usr/bin:/bin";
const INNER_BUILD_ROOT: &str = "rust/build/default-vercel";
const INNER_RUNS: &str = "rust/build/default-vercel/runs";
const RUNTIME_METADATA: &str = "rust/default-build/build-info.json";
const RUNTIME_ELF: &str =
    "rust/default-build/.vercel/output/functions/api/generate.func/executable";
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

fn input_diagnostic(relative: &str, error: String) -> String {
    format!("{error}; declared input: {relative}")
}

fn regular(root: &Path, relative: &str) -> Result<Vec<u8>> {
    let read = || {
        let relative_path = Path::new(relative);
        if !files::safe_relative(relative_path) {
            return Err("bootstrap qualification path escaped its owned root".into());
        }
        let mut path = root.to_path_buf();
        for part in relative_path.components() {
            if !fs::symlink_metadata(&path).is_ok_and(|m| m.is_dir() && !m.file_type().is_symlink())
            {
                return Err(format!(
                    "bootstrap parent must be an ordinary directory: {}",
                    path.display()
                ));
            }
            path.push(part);
        }
        // Keep the declared spelling before the native reader's verbatim error.
        let read_error = |error| format!("{}: {error}", root.join(relative_path).display());
        let metadata = fs::symlink_metadata(&path)
            .map_err(|e| read_error(format!("{}: {e}", path.display())))?;
        if !metadata.is_file() || metadata.file_type().is_symlink() {
            return Err(format!(
                "bootstrap input must be an ordinary file: {}",
                path.display()
            ));
        }
        files::read(&path).map_err(read_error)
    };
    read().map_err(|error| input_diagnostic(relative, error))
}

fn document(root: &Path, relative: &str) -> Result<Value> {
    serde_json::from_slice(&regular(root, relative)?).map_err(|e| e.to_string())
}

fn sealed(root: &Path, relative: &str, bytes: &Value, hash: &Value) -> Result<()> {
    let observed = regular(root, relative)?;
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
    let bytes = regular(source, MANIFEST)?;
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
            let bytes = regular(setup, &relative)?;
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
        let bytes = regular(&payload, relative)?;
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
        let bytes = regular(setup, name)?;
        files::create(&retained.join(name), &bytes)?;
        rows.push(json!({"source":path,"retained":retained.join(name),"bytes":bytes.len(),"sha256":files::hash(&bytes)}));
    }
    Ok(json!({"setup_created":true,"files":rows}))
}

fn ordinary_directory(root: &Path, relative: &str) -> Result<std::path::PathBuf> {
    let relative_path = Path::new(relative);
    if !files::safe_relative(relative_path) {
        return Err("runtime metadata directory escaped its owned source".into());
    }
    let mut path = root.to_path_buf();
    for part in std::iter::once(None).chain(relative_path.components().map(Some)) {
        if let Some(part) = part {
            path.push(part);
        }
        if !fs::symlink_metadata(&path).is_ok_and(|m| m.is_dir() && !m.file_type().is_symlink()) {
            return Err(format!(
                "runtime metadata requires an ordinary owned directory: {}",
                path.display()
            ));
        }
    }
    Ok(path)
}

fn missing_runtime_path(source: &Path, relative: &str) -> Result<()> {
    match fs::symlink_metadata(source.join(relative)) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(input_diagnostic(relative, error.to_string())),
        Ok(_) => Err(format!(
            "refusing runtime metadata collision at {}; declared input: {relative}",
            source.join(relative).display()
        )),
    }
}

// This token is created before the actual producer runs and is never serialized
// or reconstructed from historical telemetry or a coverage/metadata sidecar.
struct RuntimeMetadataView {
    source: std::path::PathBuf,
}

struct InnerRuntimeMetadata {
    relative: String,
    bytes: Vec<u8>,
    mode: u32,
    executable: Value,
}

struct BoundRuntimeMetadata {
    view: RuntimeMetadataView,
    inner: InnerRuntimeMetadata,
    evidence: std::path::PathBuf,
    prepared_sha256: String,
    report: Value,
}

impl RuntimeMetadataView {
    fn fresh(source: &Path) -> Result<Self> {
        ordinary_directory(source, "rust/default-build")?;
        match fs::symlink_metadata(source.join("rust/build")) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.to_string()),
            Ok(_) => {
                ordinary_directory(source, "rust/build")?;
            }
        }
        missing_runtime_path(source, INNER_BUILD_ROOT)?;
        missing_runtime_path(source, RUNTIME_METADATA)?;
        Ok(Self {
            source: source.to_path_buf(),
        })
    }

    fn inner(&self) -> Result<InnerRuntimeMetadata> {
        let runs = ordinary_directory(&self.source, INNER_RUNS)?;
        let entries = fs::read_dir(&runs)
            .map_err(|e| e.to_string())?
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        if entries.len() != 1
            || !entries[0]
                .file_type()
                .is_ok_and(|m| m.is_dir() && !m.is_symlink())
        {
            return Err(
                "fresh runtime view requires exactly one ordinary owned inner build".into(),
            );
        }
        let name = entries[0].file_name();
        let name = name
            .to_str()
            .ok_or("inner build name must retain its valid Unicode spelling")?;
        let relative = format!("{INNER_RUNS}/{name}/vercel-output/build-info.json");
        let bytes = regular(&self.source, &relative)?;
        let metadata: Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        let executable = regular(&self.source, RUNTIME_ELF)?;
        if executable.len() < 20
            || executable[..4] != *b"\x7fELF"
            || executable[4] != 2
            || executable[5] != 1
            || u16::from_le_bytes([executable[18], executable[19]]) != 62
        {
            return Err("runtime metadata must bind the actual produced Linux x64 ELF".into());
        }
        let sha256 = files::hash(&executable);
        if metadata["deployable"] != true
            || metadata["sha256"] != sha256
            || metadata["bytes"].as_u64() != Some(executable.len() as u64)
        {
            return Err(format!(
                "inner runtime metadata does not bind the deployable produced ELF: {relative}; consumed ELF SHA-256 {sha256}"
            ));
        }
        Ok(InnerRuntimeMetadata {
            mode: files::mode(&self.source.join(&relative))?,
            relative,
            bytes,
            executable: json!({"path":self.source.join(RUNTIME_ELF),"bytes":executable.len(),"sha256":sha256}),
        })
    }

    fn bind(
        self,
        prepared: &Value,
        guarded_source_sha256: &str,
        evidence: &Path,
    ) -> Result<BoundRuntimeMetadata> {
        let inner = self.inner()?;
        if prepared["result"]["completed"] != true
            || prepared["result"]["executable_sha256"] != inner.executable["sha256"]
            || prepared["result"]["payload_directory"]
                != json!(self.source.join("rust/default-build/.vercel/output"))
        {
            return Err("runtime metadata differs from this completed bootstrap's output".into());
        }
        ordinary_directory(&self.source, "rust/default-build")?;
        missing_runtime_path(&self.source, RUNTIME_METADATA)?;
        if !fs::symlink_metadata(evidence).is_ok_and(|m| m.is_dir() && !m.file_type().is_symlink())
        {
            return Err("runtime metadata evidence directory must be exclusively owned".into());
        }
        let prepared_bytes = regular(evidence, "bootstrap-prepared.json")?;
        if serde_json::from_slice::<Value>(&prepared_bytes).map_err(|e| e.to_string())? != *prepared
        {
            return Err(
                "runtime metadata preparation report differs from its consumed bytes".into(),
            );
        }
        let prepared_sha256 = files::hash(&prepared_bytes);
        missing_runtime_path(evidence, "runtime-inner-build-info.json")?;
        missing_runtime_path(evidence, "runtime-metadata-binding.json")?;
        let source_metadata = self.source.join(&inner.relative);
        let permissions = fs::symlink_metadata(&source_metadata)
            .map_err(|e| e.to_string())?
            .permissions();
        files::create(&self.source.join(RUNTIME_METADATA), &inner.bytes)?;
        fs::set_permissions(self.source.join(RUNTIME_METADATA), permissions.clone())
            .map_err(|e| e.to_string())?;
        files::create(
            &evidence.join("runtime-inner-build-info.json"),
            &inner.bytes,
        )?;
        fs::set_permissions(evidence.join("runtime-inner-build-info.json"), permissions)
            .map_err(|e| e.to_string())?;
        let report = json!({"schema":"krds/bootstrap-runtime-metadata@1",
            "source":self.source,"fresh_before_actual_producer":true,
            "guarded_source_sha256":guarded_source_sha256,
            "prepared_report":{"path":evidence.join("bootstrap-prepared.json"),"sha256":prepared_sha256},
            "inner":{"path":source_metadata,"bytes":inner.bytes.len(),"sha256":files::hash(&inner.bytes),"mode":inner.mode},
            "verifier_input":{"path":self.source.join(RUNTIME_METADATA),"bytes":inner.bytes.len(),"sha256":files::hash(&inner.bytes),"mode":inner.mode},
            "retained_bytes":evidence.join("runtime-inner-build-info.json"),
            "executable":inner.executable,"exact_inner_builder_bytes":true,
            "full_runtime_qualification_still_required":true});
        let binding = BoundRuntimeMetadata {
            view: self,
            inner,
            evidence: evidence.to_path_buf(),
            prepared_sha256,
            report,
        };
        files::json(
            &binding.evidence.join("runtime-metadata-binding.json"),
            &binding.report,
        )?;
        binding.validate()?;
        Ok(binding)
    }
}

impl BoundRuntimeMetadata {
    fn validate(&self) -> Result<()> {
        let observed = self.view.inner()?;
        let mut expected_report =
            serde_json::to_vec_pretty(&self.report).map_err(|e| e.to_string())?;
        expected_report.push(b'\n');
        if observed.relative != self.inner.relative
            || observed.bytes != self.inner.bytes
            || observed.mode != self.inner.mode
            || observed.executable != self.inner.executable
            || regular(&self.view.source, RUNTIME_METADATA)? != self.inner.bytes
            || files::mode(&self.view.source.join(RUNTIME_METADATA))? != self.inner.mode
            || regular(&self.evidence, "runtime-inner-build-info.json")? != self.inner.bytes
            || files::mode(&self.evidence.join("runtime-inner-build-info.json"))? != self.inner.mode
            || files::hash(&regular(&self.evidence, "bootstrap-prepared.json")?)
                != self.prepared_sha256
            || regular(&self.evidence, "runtime-metadata-binding.json")? != expected_report
        {
            return Err(
                "runtime metadata or its exact source/report/output binding changed".into(),
            );
        }
        Ok(())
    }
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
        let metadata_view = RuntimeMetadataView::fresh(source)?;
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
        let metadata = metadata_view.bind(
            &prepared,
            &files::hash(&serde_json::to_vec(&before).map_err(|e| e.to_string())?),
            &runner.out,
        )?;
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
        let runtime = platform::qualify_current(source, &runtime, "vercel")?;
        let after = validate_reports(source, &setup)?;
        metadata.validate()?;
        if prepared != after {
            return Err("runtime verifier changed bootstrap telemetry or output anchors".into());
        }
        let archives = files::reserve(&runner.out.join("archives"))?;
        let payload = files::archive(
            &source.join("rust/default-build/.vercel/output"),
            &archives.join("isolated-vercel-output.tar.gz"),
        )?;
        Ok(
            json!({"prepared":prepared,"runtime_metadata":metadata.report,"runtime":runtime,"payload_archive":payload}),
        )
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

#[cfg(test)]
mod tests {
    use super::*;

    // Metadata bookkeeping models use the sealed ELF as an inert fixture.
    // No producer, runtime comparison or actual-host qualification runs here.
    fn runtime_metadata_model(
        source: &Path,
    ) -> (
        RuntimeMetadataView,
        Value,
        std::path::PathBuf,
        std::path::PathBuf,
    ) {
        fs::create_dir_all(source.join("rust/default-build")).unwrap();
        let view = RuntimeMetadataView::fresh(source).unwrap();
        let workspace = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let executable = files::read(&workspace.join(BINARY)).unwrap();
        assert_eq!(files::hash(&executable), BINARY_SHA256);
        files::create(&source.join(RUNTIME_ELF), &executable).unwrap();
        let metadata = source.join(format!(
            "{INNER_RUNS}/run-π-😀/vercel-output/build-info.json"
        ));
        let mut bytes = b"\n\n".to_vec();
        bytes.extend(
            serde_json::to_vec_pretty(&json!({"deployable":true,"bytes":executable.len(),
                "sha256":files::hash(&executable),"private_model":"metadata only"}))
            .unwrap(),
        );
        bytes.extend_from_slice(b"\n\n");
        files::create(&metadata, &bytes).unwrap();
        let evidence = source.with_file_name(format!(
            "{}_evidence",
            source.file_name().unwrap().to_str().unwrap()
        ));
        fs::create_dir(&evidence).unwrap();
        let prepared = json!({"result":{"completed":true,"executable_sha256":files::hash(&executable),
            "payload_directory":source.join("rust/default-build/.vercel/output")},
            "private_model":"metadata only; never production-qualified"});
        files::json(&evidence.join("bootstrap-prepared.json"), &prepared).unwrap();
        (view, prepared, evidence, metadata)
    }

    #[test]
    fn windows_missing_input_diagnostics_retain_native_unicode_and_declared_spelling() {
        let declared = "rust/default-build/Cargo.lock";
        for native in [
            r"\\?\C:\Users\사용자😀\source\rust\default-build\Cargo.lock",
            r"\\?\UNC\서버\자료😀\source\rust\default-build\Cargo.lock",
        ] {
            let original =
                format!("{native}: The system cannot find the file specified. (os error 2)");
            assert!(!original.contains(declared));
            let reported = input_diagnostic(declared, original.clone());
            assert!(reported.starts_with(&original));
            assert!(reported.contains(declared));
            assert!(reported.contains(native));
        }
    }

    #[test]
    fn real_regular_reader_keeps_unicode_file_bytes_and_missing_input_identity() {
        let temporary = tempfile::tempdir().unwrap();
        let root = temporary.path().join("사용자😀");
        let declared = "資料😀/café.json";
        let path = root.join(declared);
        let bytes = b"unchanged private unicode input\n";
        files::create(&path, bytes).unwrap();
        assert_eq!(regular(&root, declared).unwrap(), bytes);
        fs::remove_file(&path).unwrap();
        let error = regular(&root, declared).unwrap_err();
        assert!(error.starts_with(&path.display().to_string()));
        assert!(error.contains(declared));
        assert!(!path.exists());
    }

    #[test]
    fn io_errors_keep_declared_spelling_and_verbatim_native_reader_detail() {
        let temporary = tempfile::tempdir().unwrap();
        let root = temporary.path().join("사용자😀");
        let declared = "資料😀//café.json";
        let path = root.join(declared);
        let native_path = root.join("資料😀").join("café.json");
        assert_ne!(path.as_os_str(), native_path.as_os_str());
        let bytes = b"unchanged declared and native path input\n";
        files::create(&path, bytes).unwrap();
        assert_eq!(regular(&root, declared).unwrap(), bytes);
        fs::remove_file(&path).unwrap();
        let error = regular(&root, declared).unwrap_err();
        eprintln!(
            "{}",
            json!({"declared_input":declared,"declared_path":path,
                "native_read_path":native_path,"error":error,
                "input_bytes_sha256":files::hash(bytes),"input_missing":!path.exists()})
        );
        assert!(error.starts_with(&path.display().to_string()));
        assert!(error.contains(&format!("{}:", native_path.display())));
        assert!(error.contains(declared));
        assert!(!path.exists());
    }

    #[test]
    fn regular_reader_retains_nonordinary_and_escape_refusals_with_input_identity() {
        let temporary = tempfile::tempdir().unwrap();
        let root = temporary.path().join("source");
        let declared = "nested/input.json";
        let path = root.join(declared);
        fs::create_dir_all(&path).unwrap();
        let error = regular(&root, declared).unwrap_err();
        assert!(error.starts_with("bootstrap input must be an ordinary file:"));
        assert!(error.contains(declared));
        fs::remove_dir(&path).unwrap();
        fs::remove_dir(root.join("nested")).unwrap();
        fs::write(root.join("nested"), b"owned parent marker").unwrap();
        let error = regular(&root, declared).unwrap_err();
        assert!(error.starts_with("bootstrap parent must be an ordinary directory:"));
        assert!(error.contains(declared));
        assert_eq!(
            fs::read(root.join("nested")).unwrap(),
            b"owned parent marker"
        );
        let error = regular(&root, "../unowned.json").unwrap_err();
        assert!(error.starts_with("bootstrap qualification path escaped its owned root"));
        assert!(error.contains("../unowned.json"));
    }

    #[test]
    fn exact_inner_metadata_bytes_and_modes_are_bound_before_and_after_runtime_consumption() {
        let temporary = tempfile::tempdir().unwrap();
        let source = temporary.path().join("source😀");
        let (view, prepared, evidence, origin) = runtime_metadata_model(&source);
        let original = fs::read(&origin).unwrap();
        let binding = view
            .bind(&prepared, "private guarded-source model", &evidence)
            .unwrap();
        assert_eq!(fs::read(source.join(RUNTIME_METADATA)).unwrap(), original);
        assert_eq!(
            fs::read(evidence.join("runtime-inner-build-info.json")).unwrap(),
            original
        );
        assert_eq!(
            files::mode(&source.join(RUNTIME_METADATA)).unwrap(),
            files::mode(&origin).unwrap()
        );
        binding.validate().unwrap();
        for path in [
            origin,
            source.join(RUNTIME_METADATA),
            evidence.join("runtime-inner-build-info.json"),
            evidence.join("bootstrap-prepared.json"),
            evidence.join("runtime-metadata-binding.json"),
        ] {
            let bytes = fs::read(&path).unwrap();
            let mut altered = bytes.clone();
            altered.push(b' ');
            fs::write(&path, altered).unwrap();
            assert!(binding.validate().is_err());
            fs::write(&path, bytes).unwrap();
            binding.validate().unwrap();
        }
    }

    #[test]
    fn runtime_metadata_rejects_missing_nondeployable_wrong_or_ambiguous_inner_results() {
        let temporary = tempfile::tempdir().unwrap();
        for case in [
            "missing",
            "nondeployable",
            "wrong_hash",
            "wrong_size",
            "ambiguous",
            "unknown_entry",
            "wrong_prepared",
            "changed_prepared",
            "wrong_elf",
        ] {
            let source = temporary.path().join(case);
            let (view, mut prepared, evidence, origin) = runtime_metadata_model(&source);
            let mut metadata: Value = serde_json::from_slice(&fs::read(&origin).unwrap()).unwrap();
            match case {
                "missing" => fs::remove_file(&origin).unwrap(),
                "nondeployable" | "wrong_hash" | "wrong_size" => {
                    match case {
                        "nondeployable" => metadata["deployable"] = json!(false),
                        "wrong_hash" => metadata["sha256"] = json!("0".repeat(64)),
                        _ => metadata["bytes"] = json!(1),
                    }
                    fs::write(&origin, serde_json::to_vec(&metadata).unwrap()).unwrap();
                }
                "ambiguous" => fs::create_dir(source.join(format!("{INNER_RUNS}/extra"))).unwrap(),
                "unknown_entry" => {
                    fs::write(source.join(format!("{INNER_RUNS}/marker")), b"unknown").unwrap();
                }
                "wrong_prepared" => {
                    prepared["result"]["executable_sha256"] = json!("0".repeat(64));
                }
                "changed_prepared" => {
                    fs::write(evidence.join("bootstrap-prepared.json"), b"{}\n").unwrap();
                }
                _ => fs::write(source.join(RUNTIME_ELF), b"not an ELF").unwrap(),
            }
            assert!(view.bind(&prepared, "private model", &evidence).is_err());
            assert!(!source.join(RUNTIME_METADATA).exists());
            assert!(!evidence.join("runtime-inner-build-info.json").exists());
        }
    }

    #[test]
    fn runtime_metadata_refuses_stale_views_and_collisions_without_changing_existing_bytes() {
        let temporary = tempfile::tempdir().unwrap();
        for (index, collision) in [
            RUNTIME_METADATA,
            "runtime-inner-build-info.json",
            "runtime-metadata-binding.json",
        ]
        .into_iter()
        .enumerate()
        {
            let source = temporary.path().join(format!("case-{index}"));
            let (view, prepared, evidence, _) = runtime_metadata_model(&source);
            let path = if collision == RUNTIME_METADATA {
                source.join(collision)
            } else {
                evidence.join(collision)
            };
            files::create(&path, b"unchanged collision marker").unwrap();
            assert!(view.bind(&prepared, "private model", &evidence).is_err());
            assert_eq!(fs::read(&path).unwrap(), b"unchanged collision marker");
            if collision != RUNTIME_METADATA {
                assert!(!source.join(RUNTIME_METADATA).exists());
            }
        }
        for case in ["metadata", "old_inner"] {
            let source = temporary.path().join(case);
            fs::create_dir_all(source.join("rust/default-build")).unwrap();
            if case == "metadata" {
                files::create(&source.join(RUNTIME_METADATA), b"stale").unwrap();
            } else {
                fs::create_dir_all(source.join(INNER_BUILD_ROOT)).unwrap();
            }
            assert!(RuntimeMetadataView::fresh(&source).is_err());
        }
    }
}
