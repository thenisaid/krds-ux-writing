use crate::{
    Result, files, proofs,
    runner::{Runner, output_json},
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
    "native-support/host-profiles",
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
    "upstream-qualification",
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
    let result = crate::reference::original_unit_profile(source, &workspace.root, runner)
        .and_then(|_| gate_workspace(&workspace.root, runner));
    workspace.retain()?;
    result
}

fn gate_workspace(workspace: &Path, runner: &mut Runner) -> Result<Value> {
    // These unchanged proofs can write the absolute roots saved in their
    // recordings. A copied source tree alone does not contain those writes.
    // The hosted Mac/Linux jobs exclusively create the original path.
    record_namespace(workspace, runner, true)?;
    let original = proofs::observe_original(workspace);
    let inventory_validation = original
        .as_ref()
        .map_err(Clone::clone)
        .and_then(proofs::validate_original);
    files::json(
        &runner.out.join("original-proof-inventory-before.json"),
        &json!({
            "inventory":original.as_ref().ok(),"error":inventory_validation.as_ref().err(),
            "matches_frozen_inventory":inventory_validation.is_ok(),
            "inventory_sha256":proofs::INVENTORY_SHA256
        }),
    )?;
    inventory_validation?;
    let original = original?;
    let plan = proofs::prepare_plan(workspace, &original);
    files::json(
        &runner.out.join("proof-plan-before.json"),
        &json!({"plan":plan.as_ref().ok(),"error":plan.as_ref().err()}),
    )?;
    let plan = plan?;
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
    let mut inputs_unchanged = true;
    let mut matched_cases = 0;
    let mut owl_native = None;
    for (index, slot) in plan.slots.iter().enumerate() {
        let crate_path = workspace.join(&slot.selected_proof);
        let cache_key =
            files::hash(format!("{}:{}", plan.selection.platform, slot.selected_proof).as_bytes());
        let target = runner.out.join("proof-targets").join(&cache_key[..16]);
        let needs_native = crate::native_prerequisite::required(slot);
        let native_before = if needs_native {
            if owl_native.is_none() {
                owl_native = Some(crate::native_prerequisite::prepare(workspace, runner));
            }
            owl_native
                .as_ref()
                .expect("native prerequisite initialized")
                .as_ref()
                .map_err(Clone::clone)
                .and_then(|native| native.verify(workspace, runner))
        } else {
            Ok(json!(null))
        };
        let mut command = runner.command(
            "rust-anything",
            &["gate".into(), files::p(&crate_path)?, "--json".into()],
            workspace,
        )?;
        command
            .env("CARGO_TARGET_DIR", &target)
            .env("RUSTUP_TOOLCHAIN", crate::RUST_VERSION);
        // A failed independent gate retains its native process evidence and
        // does not suppress later slots. Changed source inputs stop execution.
        let output = native_before.as_ref().map_err(Clone::clone).and_then(|_| {
            runner.observe(
                &format!("sequential isolated gate {}", slot.selected_proof),
                &mut command,
            )
        });
        let gate = output.as_ref().map_err(Clone::clone).and_then(output_json);
        let validation = output.as_ref().map_err(Clone::clone).and_then(|output| {
            if output.exit_code != Some(0) || output.timed_out {
                return Err(format!(
                    "required native gate process failed: exit {:?}, timeout {}",
                    output.exit_code, output.timed_out
                ));
            }
            let raw = gate.as_ref().map_err(Clone::clone)?;
            if slot.selected_proof == krds_host_profiles::LINUX_PROOF {
                crate::coverage::qualify(workspace, slot, raw, runner, "gate-linux-coverage")
            } else {
                proofs::validate_gate(raw, slot.cases)?;
                Ok(raw.clone())
            }
        });
        let native_after = if needs_native {
            owl_native
                .as_ref()
                .expect("native prerequisite initialized")
                .as_ref()
                .map_err(Clone::clone)
                .and_then(|native| native.verify(workspace, runner))
        } else {
            Ok(json!(null))
        };
        let validation = validation.and_then(|gate| {
            native_after.as_ref().map_err(Clone::clone)?;
            Ok(gate)
        });
        if needs_native {
            let path = runner
                .out
                .join(format!("native-owl-slot-{}.json", index + 1));
            files::json(
                &path,
                &json!({"phase":"before-and-after-proof-consumption","required":true,
                "passed":native_before.is_ok() && native_after.is_ok(),"gate_invocation_attempted":native_before.is_ok(),
                "before":native_before.as_ref().ok(),"after":native_after.as_ref().ok(),
                "error":native_before.as_ref().err().or(native_after.as_ref().err())}),
            )?;
            crate::diagnostics::emit(crate::diagnostics::Kind::NativePrerequisite, &path);
        }
        let observed_inputs = proofs::snapshot_proof(workspace, slot);
        let guarded = stage::guarded(workspace);
        inputs_unchanged = observed_inputs
            .as_ref()
            .is_ok_and(|inputs| inputs == &plan.selected_inputs[index])
            && guarded.as_ref().is_ok_and(|inputs| inputs == &before);
        if needs_native && matches!(owl_native.as_ref(), Some(Ok(_))) {
            inputs_unchanged = inputs_unchanged && native_before.is_ok() && native_after.is_ok();
        }
        let passed = validation.is_ok() && inputs_unchanged;
        if passed {
            matched_cases += slot.cases;
        }
        reports.push(json!({
            "proof":format!("{}/rust-anything.json", slot.selected_proof),
            "original_slot":slot.original, "selected_slot":slot,
            "cases":slot.cases,"cases_sha256":slot.cases_sha256,
            "required_host":slot.required_host,"passed":passed,
            "cargo_target_dir":target, "gate":gate.as_ref().ok(),
            "composite_validation_gate":validation.as_ref().ok(),
            "gate_diagnostics":gate.as_ref().ok().map(proofs::gate_diagnostics),
            "gate_error":validation.as_ref().err(),"process_error":output.as_ref().err(),
            "inputs_before":plan.selected_inputs[index],"inputs_after":observed_inputs.as_ref().ok(),
            "changed_proof_inputs":observed_inputs.as_ref().ok().map(|inputs| {
                proofs::input_changes(&plan.selected_inputs[index].files, &inputs.files)
            }),
            "changed_guarded_inputs":guarded.as_ref().ok().map(|inputs| {
                proofs::input_changes(&before, inputs)
            }),
            "input_error":observed_inputs.as_ref().err(),"guard_error":guarded.as_ref().err(),
            "inputs_unchanged":inputs_unchanged
        }));
        let report_path = runner.out.join(format!("gate-{}.json", reports.len()));
        let report = reports.last().ok_or("missing gate report")?;
        files::json(&report_path, report)?;
        crate::diagnostics::emit(crate::diagnostics::Kind::ProofSlot, &report_path);
        if inputs_unchanged
            && gate
                .as_ref()
                .is_ok_and(crate::behavior_diagnostics::failed_behavior)
        {
            inputs_unchanged =
                crate::behavior_diagnostics::capture(workspace, slot, runner, &target, index);
            if needs_native {
                let native_after_diff = owl_native
                    .as_ref()
                    .expect("native prerequisite initialized")
                    .as_ref()
                    .map_err(Clone::clone)
                    .and_then(|native| native.verify(workspace, runner));
                if matches!(owl_native.as_ref(), Some(Ok(_))) {
                    inputs_unchanged = inputs_unchanged && native_after_diff.is_ok();
                }
                let path = runner
                    .out
                    .join(format!("native-owl-diff-{}.json", index + 1));
                files::json(
                    &path,
                    &json!({"phase":"after-failed-behavior-diagnostics","required":true,
                    "passed":native_after_diff.is_ok(),"after":native_after_diff.as_ref().ok(),"error":native_after_diff.as_ref().err()}),
                )?;
                crate::diagnostics::emit(crate::diagnostics::Kind::NativePrerequisite, &path);
            }
        }
        if passed {
            clear_proof_cache(&runner.out.join("proof-targets"), &target)?;
        }
        files::json(
            &runner
                .out
                .join(format!("gate-cache-{}.json", reports.len())),
            &json!({"cargo_target_dir":target,"removed_after_success":passed,
                "retained":"exact gate report, command output, case count/hash; failed caches are retained"}),
        )?;
        if !inputs_unchanged {
            break;
        }
    }
    let original_after = proofs::observe_original(workspace);
    files::json(
        &runner.out.join("original-proof-inventory-after.json"),
        &json!({
            "inventory":original_after.as_ref().ok(),"error":original_after.as_ref().err(),
            "unchanged":original_after.as_ref().is_ok_and(|after| after == &original)
        }),
    )?;
    let plan_after = original_after
        .as_ref()
        .map_err(Clone::clone)
        .and_then(|inventory| proofs::prepare_plan(workspace, inventory));
    let plan_after_report = json!({
        "plan":plan_after.as_ref().ok(),"error":plan_after.as_ref().err(),
        "unchanged":plan_after.as_ref().is_ok_and(|after| after == &plan)
    });
    let plan_after_path = runner.out.join("proof-plan-after.json");
    files::json(&plan_after_path, &plan_after_report)?;
    crate::diagnostics::emit(crate::diagnostics::Kind::Validation, &plan_after_path);
    let passed = reports.len() == proofs::UNITS
        && matched_cases == proofs::CASES
        && reports.iter().all(|report| report["passed"] == true)
        && inputs_unchanged
        && plan_after.as_ref().is_ok_and(|after| after == &plan);
    let report = json!({
        "schema":"krds/pipeline-gates@1", "passed":passed,"complete":passed,
        "scheduled_units":proofs::UNITS,"scheduled_cases":proofs::CASES,
        "executed_units":reports.len(),"matched_cases":matched_cases,
        "platform":plan.selection.platform,"origin_sha256":plan.selection.origin_sha256,
        "original_inventory_sha256":proofs::INVENTORY_SHA256,"proofs":reports,
        "ordering":"sequential; unique owned Cargo target directory per proof, removed only after successful evidence capture",
        "records_assertions_locks_unchanged":inputs_unchanged,
        "complete_matrix_required":true,"independent_failures_retained":true
    });
    files::json(&runner.out.join("gates.json"), &report)?;
    crate::diagnostics::emit(
        crate::diagnostics::Kind::Validation,
        &runner.out.join("gates.json"),
    );
    if passed {
        Ok(report)
    } else {
        let refusal = reports.iter().find(|report| report["inputs_unchanged"] != true)
            .map(|report| format!(
                "; staged-input guard failed for {}; exact observations and hashes are in its gate report",
                report["proof"].as_str().unwrap_or("unknown proof")
            )).unwrap_or_default();
        Err(format!(
            "required original proof matrix failed: {} of {} slots executed, {matched_cases} of {} cases qualified; all native evidence retained{refusal}",
            reports.len(),
            proofs::UNITS,
            proofs::CASES
        ))
    }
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
