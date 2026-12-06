use crate::{
    Result, files,
    runner::{Runner, output_json, require_complete},
    stage,
};
use serde_json::{Value, json};
use std::fs;
use std::path::Path;

pub const CORE_CRATES: &[&str] = &[
    "fixture-assets",
    "domain-core",
    "domain",
    "generation-core",
    "http-host",
    "cli",
    "tools-core",
    "quality-core",
    "ci-core",
    "tools",
    "native-support",
    "desktop/diagnostic",
    "package",
    "default-build",
    "web-product/tooling",
    "web-common/tooling/native",
    "web-product",
    "web-common",
    "extension",
    "web",
    "release",
    "pipeline",
];

pub const PLATFORM_CRATES: &[&str] = &["research/platform-runner", "vercel", "cloudflare"];

pub fn run(source: &Path, profile: &str, runner: &mut Runner) -> Result<Value> {
    run_selected(source, profile, None, runner)
}

pub fn selected_crates<'a>(profile: &str, selection: Option<&'a str>) -> Result<Vec<&'a str>> {
    let registered: &[&str] = match profile {
        "core" => CORE_CRATES,
        "platform" => PLATFORM_CRATES,
        "desktop" => &["desktop"],
        _ => return Err(format!("unknown checks profile {profile}")),
    };
    let Some(selection) = selection else {
        return Ok(registered.to_vec());
    };
    let mut crates = Vec::new();
    for name in selection.split(',') {
        if !registered.contains(&name) || crates.contains(&name) {
            return Err(format!(
                "unregistered or duplicate {profile} crate selection: {name}"
            ));
        }
        crates.push(name);
    }
    Ok(crates)
}

pub fn run_selected(
    source: &Path,
    profile: &str,
    selection: Option<&str>,
    runner: &mut Runner,
) -> Result<Value> {
    let crates = selected_crates(profile, selection)?;
    if crates.contains(&"cli") {
        record_namespace(source, runner, false)?;
    }
    if crates.contains(&"domain") || crates.contains(&"native-support") {
        record_namespace(source, runner, true)?;
    }
    let before = stage::guarded(source)?;
    let mut checked = Vec::new();
    for relative in crates {
        let manifest = source.join("rust").join(relative).join("Cargo.toml");
        let lock = manifest.with_file_name("Cargo.lock");
        if !manifest.is_file() || !lock.is_file() {
            return Err(format!(
                "missing real manifest/committed lockfile: {}",
                manifest.display()
            ));
        }
        runner.cargo(
            &format!("fmt {relative}"),
            &manifest,
            &["fmt", "--", "--check"],
            source,
        )?;
        runner.cargo(
            &format!("strict clippy {relative}"),
            &manifest,
            &[
                "clippy",
                "--locked",
                "--all-targets",
                "--",
                "-D",
                "warnings",
            ],
            source,
        )?;
        if relative == "native-support" && std::env::consts::OS == "linux" {
            runner.cargo(
                "native binary for separate original Linux shell characterization",
                &manifest,
                &["build", "--locked", "--bin", "krds-native-support"],
                source,
            )?;
            runner.run(
                "unchanged original Linux shell twice and actual native process diagnostics",
                "node",
                &[
                    files::p(
                        &source.join("rust/native-support/reference/switch-platform-probe.mjs"),
                    )?,
                    files::p(&runner.out.join("cargo-target/debug/krds-native-support"))?,
                    files::p(&runner.out.join("original-switch-platform.json"))?,
                ],
                source,
            )?;
        }
        let tests = runner.cargo(
            &format!("native tests {relative}"),
            &manifest,
            &["test", "--locked"],
            source,
        )?;
        checked.push(json!({
            "crate":relative, "cargo_lock_sha256":files::hash(&files::read(&lock)?),
            "test_stdout_sha256":tests.stdout.sha256
        }));
        if [
            "web",
            "web-product",
            "web-common",
            "extension",
            "cloudflare",
        ]
        .contains(&relative)
        {
            runner.cargo(
                &format!("actual WASM-target clippy {relative}"),
                &manifest,
                &[
                    "clippy",
                    "--locked",
                    "--lib",
                    "--target",
                    "wasm32-unknown-unknown",
                    "--",
                    "-D",
                    "warnings",
                ],
                source,
            )?;
            runner.cargo(
                &format!("actual locked WASM build {relative}"),
                &manifest,
                &[
                    "build",
                    "--locked",
                    "--release",
                    "--lib",
                    "--target",
                    "wasm32-unknown-unknown",
                ],
                source,
            )?;
        }
    }
    if before != stage::guarded(source)? {
        return Err(
            "cargo checks changed a lockfile, source assertion or immutable recording".into(),
        );
    }
    let report = json!({"schema":"krds/pipeline-checks@1","passed":true,
        "profile":profile,"selection":selection,
        "profile_complete":checked.len()==selected_crates(profile,None)?.len(),
        "crates":checked,"source_assertions_and_records_unchanged":true});
    files::json(&runner.out.join("checks.json"), &report)?;
    Ok(report)
}

pub fn gates(source: &Path, runner: &mut Runner) -> Result<Value> {
    gates_at(source, runner, None)
}

pub fn gates_at(source: &Path, runner: &mut Runner, view: Option<&Path>) -> Result<Value> {
    crate::reference::run(source, runner)?;
    let workspace = stage::prepare(source, runner, view)?;
    let result = gate_workspace(&workspace.root, runner);
    workspace.retain()?;
    result
}

fn gate_workspace(workspace: &Path, runner: &mut Runner) -> Result<Value> {
    // These unchanged proofs can write the absolute roots saved in their
    // recordings. A copied source tree alone does not contain those writes.
    // The Linux job creates the original path in its private runner namespace.
    record_namespace(workspace, runner, true)?;
    let before = stage::guarded(workspace)?;
    let version = runner.run(
        "pinned rust-anything version",
        "rust-anything",
        &["--version".into()],
        workspace,
    )?;
    if !version
        .stdout
        .utf8
        .as_deref()
        .unwrap_or("")
        .contains("5.0.2")
    {
        return Err("expected rust-anything 5.0.2".into());
    }
    runner.run(
        "locked original reference dependencies",
        "npm",
        &["ci".into()],
        workspace,
    )?;
    let mut reports = Vec::new();
    let inputs = stage::inputs(workspace)?;
    for relative in inputs.keys().filter(|p| p.ends_with("/rust-anything.json")) {
        let config: Value = serde_json::from_slice(&files::read(&workspace.join(relative))?)
            .map_err(|e| e.to_string())?;
        if config["schema"] != "rust-anything/bridge@1" {
            continue;
        }
        let crate_path = workspace
            .join(relative)
            .parent()
            .ok_or("proof directory missing")?
            .to_owned();
        let case_path = crate_path.join("cases.jsonl");
        let bytes = files::read(&case_path)?;
        let count = bytes
            .split(|b| *b == b'\n')
            .filter(|line| line.iter().any(|b| !b.is_ascii_whitespace()))
            .count();
        if count == 0 || config["exports"].as_array().is_none_or(Vec::is_empty) {
            return Err(format!("empty proof refused: {}", crate_path.display()));
        }
        let cache_key = files::hash(relative.as_bytes());
        let target = runner.out.join("proof-targets").join(&cache_key[..16]);
        let mut command = runner.command(
            "rust-anything",
            &["gate".into(), files::p(&crate_path)?, "--json".into()],
            workspace,
        )?;
        command
            .env("CARGO_TARGET_DIR", &target)
            .env("RUSTUP_TOOLCHAIN", crate::RUST_VERSION);
        let output =
            runner.run_command(&format!("sequential isolated gate {relative}"), command)?;
        let gate = output_json(&output)?;
        require_complete(&gate, relative)?;
        let checks = gate["checks"].as_array().ok_or("gate omitted its checks")?;
        if checks.is_empty() || checks.iter().any(|c| c["passed"] != true) {
            return Err(format!("nonempty passing gate checks required: {relative}"));
        }
        if files::read(&case_path)? != bytes {
            return Err(format!("gate changed immutable recording: {relative}"));
        }
        reports.push(json!({
            "proof":relative, "cases":count, "cases_sha256":files::hash(&bytes),
            "cargo_target_dir":target, "gate":gate
        }));
        files::json(
            &runner.out.join(format!("gate-{}.json", reports.len())),
            reports.last().ok_or("missing gate report")?,
        )?;
        clear_proof_cache(&runner.out.join("proof-targets"), &target)?;
        files::json(
            &runner
                .out
                .join(format!("gate-cache-{}.json", reports.len())),
            &json!({"cargo_target_dir":target,"removed_after_success":true,
                "retained":"exact gate report, command output, case count/hash; failed caches are retained"}),
        )?;
    }
    if reports.is_empty() || before != stage::guarded(workspace)? {
        return Err(
            "proof gates were empty or changed sources, locks, assertions or recordings".into(),
        );
    }
    let report = json!({
        "schema":"krds/pipeline-gates@1", "passed":true, "proofs":reports,
        "ordering":"sequential; unique owned Cargo target directory per proof, removed only after successful evidence capture",
        "records_assertions_locks_unchanged":true
    });
    files::json(&runner.out.join("gates.json"), &report)?;
    Ok(report)
}

/// Refuse tests that could seed an absolute path outside the execution view.
/// This reads the actual immutable inputs; it never relocates their paths.
pub fn fixture_namespace(source: &Path, original_root: bool) -> Result<Value> {
    let source = fs::canonicalize(source).map_err(|e| e.to_string())?;
    let bytes = files::read(&source.join("rust/cli/fixtures/cli-cases.json"))?;
    let recording: Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    let cases = recording["cases"]
        .as_array()
        .filter(|cases| !cases.is_empty())
        .ok_or("CLI namespace preflight requires nonempty recorded cases")?;
    let expected = source.join("rust/cli/fixtures/input");
    for case in cases {
        let cwd = Path::new(
            case["cwd"]
                .as_str()
                .ok_or("CLI namespace preflight requires the unchanged recorded cwd")?,
        );
        if cwd != expected {
            return Err(format!(
                "recorded CLI cwd {} is outside the private execution fixture root {}; refusing to seed or run path-bound tests; use a new ephemeral source view at the recorded absolute root",
                cwd.display(),
                expected.display()
            ));
        }
    }
    if fs::canonicalize(&expected).map_err(|e| e.to_string())? != expected {
        return Err("CLI fixture root resolves through an alias outside its execution view".into());
    }
    if original_root {
        let root_bytes = files::read(&source.join("rust/characterization/source-root.txt"))?;
        let recorded = std::str::from_utf8(&root_bytes).map_err(|e| e.to_string())?;
        if Path::new(recorded.trim_end_matches(['\r', '\n'])) != source {
            return Err(format!(
                "path-bound extractor proofs require the unchanged original root {}; execution view is {}",
                recorded.trim_end(),
                source.display()
            ));
        }
    }
    Ok(json!({"schema":"krds/fixture-namespace@1","passed":true,
        "execution_source":source,"recorded_cli_cases":cases.len(),
        "cli_recording_sha256":files::hash(&bytes),"fixture_root":expected,
        "original_source_root_required":original_root,
        "paths_and_assertions_unchanged":true}))
}

fn record_namespace(source: &Path, runner: &Runner, original_root: bool) -> Result<()> {
    let result = fixture_namespace(source, original_root);
    let report = match &result {
        Ok(report) => report.clone(),
        Err(error) => json!({"schema":"krds/fixture-namespace@1","passed":false,
            "execution_source":source,"error":error,
            "original_source_root_required":original_root,
            "path_bound_test_processes_started":0}),
    };
    let filename = if original_root {
        "fixture-namespace-original-root.json"
    } else {
        "fixture-namespace.json"
    };
    files::json(&runner.out.join(filename), &report)?;
    result.map(|_| ())
}

pub fn clear_proof_cache(base: &Path, target: &Path) -> Result<()> {
    let name = target
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or("invalid proof cache name")?;
    if target.parent() != Some(base)
        || name.len() != 16
        || !name
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err("refusing cleanup outside an owned proof cache".into());
    }
    for path in [base, target] {
        let meta = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
        if !meta.is_dir() || meta.file_type().is_symlink() {
            return Err("refusing proof cache symlink or non-directory".into());
        }
    }
    fs::remove_dir_all(target).map_err(|e| e.to_string())
}

pub fn tool_versions(source: &Path, runner: &mut Runner) -> Result<Value> {
    let mut versions = serde_json::Map::new();
    for (name, program, args, required) in [
        (
            "rustc",
            "rustc",
            vec!["+1.99.1".into(), "-vV".into()],
            "release: 1.99.1",
        ),
        (
            "cargo",
            "cargo",
            vec!["+1.99.1".into(), "--version".into()],
            "cargo 1.99.1 ",
        ),
        (
            "wasm-bindgen",
            "wasm-bindgen",
            vec!["--version".into()],
            "wasm-bindgen 0.2.130",
        ),
    ] {
        let output = runner.run(name, program, &args, source)?;
        let value = output
            .stdout
            .utf8
            .as_deref()
            .ok_or("tool output was not UTF-8")?;
        if !value.contains(required) {
            return Err(format!("wrong pinned tool version for {name}"));
        }
        versions.insert(name.to_owned(), json!(value.trim()));
    }
    files::json(&runner.out.join("versions.json"), &json!(versions))?;
    Ok(json!(versions))
}

pub fn ensure_directory(path: &Path) -> Result<()> {
    fs::create_dir_all(path).map_err(|e| e.to_string())
}
