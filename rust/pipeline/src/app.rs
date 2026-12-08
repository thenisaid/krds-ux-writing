use crate::{
    ORIGINAL_WORKSPACE, Result, files, products, proofs,
    runner::{Runner, output_json},
    stage,
};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    io::Read,
    path::{Component, Path, PathBuf},
};

type Inputs = BTreeMap<String, Value>;

fn source_inputs(source: &Path) -> Result<Inputs> {
    let mut inputs = stage::inputs(source)?;
    inputs.extend(stage::app_inputs(source)?);
    Ok(inputs)
}

fn verifier_inputs(inputs: &Inputs) -> Inputs {
    inputs
        .iter()
        .filter(|(path, _)| {
            path.starts_with("rust/package/")
                || path.starts_with("rust/http-host/")
                || path.starts_with("rust/research/platform-runner/")
                || path.as_str() == "rust/web/host/boot.js"
                || path.as_str() == "rust/web/host/boot.asset"
                || path.as_str() == "rust/app/Cargo.lock"
        })
        .map(|(path, row)| (path.clone(), row.clone()))
        .collect()
}

/// The real nonbridge app unit supplies the native dependency tree to 5.0.2.
/// These observations include the state that the tool intentionally serializes
/// with `lifted: true`; source files in that tree remain protected byte for byte.
pub fn native_lift_inputs(source: &Path) -> Result<Value> {
    let inputs = source_inputs(source)?;
    for path in [
        "rust/app/rust-anything.json",
        "rust/app/src/main.rs",
        "rust/app/src/units/native_host.rs",
        "rust/http-host/Cargo.toml",
        "rust/http-host/src/lib.rs",
        "rust/http-host/src/port.rs",
        "rust/generation-core/Cargo.toml",
        "rust/package/Cargo.toml",
    ] {
        if inputs.get(path).is_none_or(|row| {
            !matches!(row.get("kind").and_then(Value::as_str), None | Some("file"))
                || row["sha256"].as_str().is_none()
        }) {
            return Err(format!(
                "native app lift lacks its ordinary source input: {path}"
            ));
        }
    }
    let state: Value =
        serde_json::from_slice(&files::read(&source.join("rust/app/rust-anything.json"))?)
            .map_err(|error| error.to_string())?;
    let units = state["units"]
        .as_array()
        .ok_or("native app state omitted wired units")?;
    if state["schema"] != "rust-anything/front-door@1"
        || state["kind"] != "http"
        || state["name"] != "krds-server"
        || units.len() != 2
    {
        return Err("native app lift requires the actual two-unit HTTP front door".into());
    }
    for (unit, (name, crate_name, path, switch, routes)) in units.iter().zip([
        (
            "server",
            "server-rs",
            "../server-rs",
            "RUST_ANYTHING_UNIT_SERVER",
            json!(["*"]),
        ),
        (
            "native-host",
            "krds-http-host",
            "../http-host",
            "RUST_ANYTHING_UNIT_NATIVE_HOST",
            json!([]),
        ),
    ]) {
        if unit["name"] != name
            || unit["crate"] != crate_name
            || unit["path"] != path
            || unit["switch"] != switch
            || unit["commands"] != json!([])
            || unit.get("routes").unwrap_or(&json!([])) != &routes
        {
            return Err("native app lift changed or omitted a wired native/server unit".into());
        }
    }
    let inputs: Inputs = inputs
        .into_iter()
        .filter(|(path, _)| {
            path.starts_with("rust/http-host/")
                || path.starts_with("rust/generation-core/")
                || path.starts_with("rust/package/")
                || path == "rust/server-rs/src/shared.rs"
                || path == "rust/server-rs/src/generation-data.json"
                || matches!(
                    path.as_str(),
                    "rust/app/rust-anything.json"
                        | "rust/app/src/main.rs"
                        | "rust/app/src/units/native_host.rs"
                )
        })
        .collect();
    Ok(json!({"state":state,"inputs":inputs}))
}

pub fn validate_native_lift(before: &Value, after: &Value, report: &Value) -> Result<()> {
    let mut expected = before["state"].clone();
    if expected.get("lifted").is_some_and(|value| value != false) {
        return Err("native app lift did not consume an unlifted source state".into());
    }
    expected["lifted"] = json!(true);
    // Exact empty-field omissions from pinned front_door::State/WiredUnit's
    // serializer, not changes to routes, cases or recorded expectations.
    for field in ["routes", "api"] {
        if expected[field].as_array().is_some_and(Vec::is_empty) {
            expected
                .as_object_mut()
                .ok_or("native state is not an object")?
                .remove(field);
        }
    }
    for unit in expected["units"]
        .as_array_mut()
        .ok_or("native state omitted units")?
    {
        for field in ["routes", "kept"] {
            if unit[field].as_array().is_some_and(Vec::is_empty) {
                unit.as_object_mut()
                    .ok_or("native unit is not an object")?
                    .remove(field);
            }
        }
        for field in ["unit", "shadow"] {
            if unit.get(field) == Some(&Value::Null) {
                unit.as_object_mut()
                    .ok_or("native unit is not an object")?
                    .remove(field);
            }
        }
    }
    if after["state"] != expected || report["units"] != json!(["server-rs", "krds-http-host"]) {
        return Err("pinned lift omitted or changed its actual native app state/units".into());
    }
    for (path, row) in before["inputs"]
        .as_object()
        .ok_or("native lift input seals missing")?
    {
        if path.contains("/src/") && after["inputs"].get(path) != Some(row) {
            return Err(format!(
                "pinned lift changed protected native app source: {path}"
            ));
        }
    }
    let checklist = report["checklist"]
        .as_array()
        .ok_or("native lift checklist missing")?;
    // lift::path_dependencies starts from wired units. All four native checks
    // must be present for the host and both of its actual path dependencies.
    for prefix in ["server-rs", "krds-http-host", "generation-core", "package"] {
        for check in ["fmt", "clippy", "cargo test", "unsafe"] {
            let name = format!("{prefix}: {check}");
            let rows: Vec<_> = checklist.iter().filter(|row| row["name"] == name).collect();
            if rows.len() != 1 || rows[0]["mark"] != "pass" {
                return Err(format!(
                    "pinned lift lacks its complete native dependency check: {name}"
                ));
            }
        }
    }
    Ok(())
}

pub fn validate_view(source: &Path, view: &Path) -> Result<()> {
    if view != Path::new(ORIGINAL_WORKSPACE) {
        return Err("app lift requires the unchanged original absolute source-view path".into());
    }
    let source = fs::canonicalize(source).map_err(|e| e.to_string())?;
    if source.starts_with(view) || view.starts_with(&source) {
        return Err("app lift refuses the live source path or an overlapping view".into());
    }
    if fs::symlink_metadata(view).is_ok() {
        return Err("app lift refuses an existing canonical source view".into());
    }
    Ok(())
}

/// Recordings, original tests and the gated port sources remain byte-exact in
/// the tool's copy. Generated proof wrappers are retained for review only.
pub fn protected_inputs(source: &Path) -> Result<Inputs> {
    Ok(source_inputs(source)?
        .into_iter()
        .filter(|(path, _)| {
            path.ends_with("cases.jsonl")
                || path.starts_with("tests/")
                || path.contains("/tests/")
                || path.contains(".test.")
                || path.ends_with("/src/port.rs")
                || path == "rust/server-rs/src/shared.rs"
                || path == "rust/server-rs/src/generation-data.json"
                || path.starts_with("rust/http-host/src/")
                || path.starts_with("rust/generation-core/src/")
                || path.starts_with("rust/package/src/")
                || path == "rust/app/src/main.rs"
                || path == "rust/app/src/units/native_host.rs"
                || path == "rust/web/host/boot.asset"
                || ((path.contains("/reference/")
                    || path.contains("/fixtures/")
                    || path.contains("/characterization/"))
                    && !path.contains("/.rust-anything/")
                    && !path.contains("/file-cases/")
                    && !path.contains("/read-fixtures/")
                    && path.ends_with(".json"))
                || (path.starts_with("rust/app-cases/")
                    && matches!(
                        Path::new(path).extension().and_then(|s| s.to_str()),
                        Some("toml" | "body" | "effects" | "json")
                    ))
        })
        .collect())
}

pub fn verify_protected(source: &Path, expected: &Inputs) -> Result<()> {
    for (relative, row) in expected {
        let path = source.join(relative);
        let metadata = fs::symlink_metadata(&path)
            .map_err(|e| format!("protected input {relative} disappeared: {e}"))?;
        let matches = match row["kind"].as_str() {
            Some("file") | None if metadata.is_file() && !metadata.file_type().is_symlink() => {
                let bytes = files::read(&path)?;
                row["bytes"] == bytes.len()
                    && row["sha256"] == files::hash(&bytes)
                    && row["mode"] == files::mode(&path)?
            }
            Some("directory") if metadata.is_dir() && !metadata.file_type().is_symlink() => {
                row["mode"] == files::mode(&path)?
            }
            Some("reference-fixture-symlink") if metadata.file_type().is_symlink() => {
                row["target"] == files::p(&fs::read_link(&path).map_err(|e| e.to_string())?)?
            }
            _ => false,
        };
        if !matches {
            return Err(format!(
                "app lift changed protected recording/test/port input: {relative}"
            ));
        }
    }
    Ok(())
}

pub fn qualify(report: &Value, http_cases: u64) -> Result<()> {
    if report["lifted"] != true
        || report["blockers"].as_array().is_none_or(|v| !v.is_empty())
        || report["checklist"].as_array().is_none_or(Vec::is_empty)
        || report["units"].as_array().is_none()
        || report["removed"].as_array().is_none()
        || report["binary"].as_str().is_none_or(str::is_empty)
    {
        return Err(
            "pinned app lift did not report a complete successful lift with no blockers".into(),
        );
    }
    let replay = &report["replay"];
    if http_cases == 0
        || replay["total"] != http_cases
        || replay["passed"] != http_cases
        || replay["skipped"] != 0
        || replay["failures"].as_array().is_none_or(|v| !v.is_empty())
    {
        return Err(
            "lifted app replay lacks every unchanged HTTP case with zero failures/skips".into(),
        );
    }
    Ok(())
}

fn app_checks(workspace: &Path, site: &Path, phase: &str, runner: &mut Runner) -> Result<()> {
    let manifest = workspace.join("rust/app/Cargo.toml");
    let target = runner.out.join(format!("app-{phase}-target"));
    for tail in [
        vec!["fmt", "--", "--check"],
        vec![
            "clippy",
            "--locked",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ],
        vec!["test", "--locked"],
    ] {
        let mut args = vec![
            format!("+{}", crate::RUST_VERSION),
            tail[0].into(),
            "--manifest-path".into(),
            files::p(&manifest)?,
        ];
        args.extend(tail[1..].iter().map(|s| (*s).to_owned()));
        let mut command = runner.command("cargo", &args, workspace)?;
        command
            .env("CARGO_TARGET_DIR", &target)
            .env("KRDS_ASSET_ROOT", site);
        runner.run_command(&format!("app {phase} {}", tail[0]), command)?;
    }
    Ok(())
}

/// The isolated lift must consume the Linux counterpart in the same source
/// view, while the separate complete Mac/Linux matrices remain mandatory.
pub fn validate_lift_profile(plan: &proofs::Plan) -> Result<&proofs::Slot> {
    if plan.inventory_sha256 != proofs::INVENTORY_SHA256
        || plan.selection.platform != "linux"
        || plan.gate_processes_started != 0
        || plan.slots != proofs::plan_slots(&plan.original, &plan.verification, &plan.selection)?
    {
        return Err("app lift requires the untouched complete Linux proof plan".into());
    }
    plan.slots
        .iter()
        .find(|slot| {
            slot.original.proof == krds_host_profiles::MAC_PROOF
                && slot.selected_proof == krds_host_profiles::LINUX_PROOF
                && slot.required_host == "linux"
                && slot.cases == 27
                && slot.error_cases == 1
                && slot.cases_sha256 == proofs::LINUX_CASES_SHA256
        })
        .ok_or_else(|| "app lift lacks the complete original Linux counterpart".into())
}

fn lift_profile_gate(workspace: &Path, runner: &mut Runner) -> Result<Value> {
    if std::env::consts::OS != "linux" || workspace != Path::new(ORIGINAL_WORKSPACE) {
        return Err(
            "app profile gate requires the exclusive actual Linux original-path view".into(),
        );
    }
    let prepared = proofs::plan(workspace);
    files::json(
        &runner.out.join("lift-host-proof-plan-before.json"),
        &json!({"plan":prepared.as_ref().ok(),"error":prepared.as_ref().err()}),
    )?;
    let mut plan = prepared?;
    let slot = validate_lift_profile(&plan)?.clone();
    let before = proofs::snapshot_proof(workspace, &slot)?;
    let guarded_before = stage::guarded(workspace)?;
    let target = runner.out.join("lift-linux-profile-target");
    let mut command = runner.command(
        "rust-anything",
        &[
            "gate".into(),
            files::p(&workspace.join(&slot.selected_proof))?,
            "--json".into(),
        ],
        workspace,
    )?;
    command
        .env("CARGO_TARGET_DIR", &target)
        .env("RUSTUP_TOOLCHAIN", crate::RUST_VERSION);
    plan.gate_processes_started = 1;
    let observed = runner.observe(
        "required same-view Linux original profile before app lift",
        &mut command,
    );
    let gate = observed
        .as_ref()
        .map_err(Clone::clone)
        .and_then(output_json);
    let validation = observed.as_ref().map_err(Clone::clone).and_then(|output| {
        if output.exit_code != Some(0) || output.timed_out {
            return Err(format!(
                "app profile gate failed: exit {:?}, timeout {}",
                output.exit_code, output.timed_out
            ));
        }
        crate::coverage::qualify(
            workspace,
            &slot,
            gate.as_ref().map_err(Clone::clone)?,
            runner,
            "lift-linux-coverage",
        )
    });
    let after = proofs::snapshot_proof(workspace, &slot);
    let guarded_after = stage::guarded(workspace);
    let unchanged = after.as_ref().is_ok_and(|inputs| inputs == &before)
        && guarded_after
            .as_ref()
            .is_ok_and(|inputs| inputs == &guarded_before);
    let report = json!({"selected_slot":slot,"complete_inventory_sha256":plan.inventory_sha256,
        "complete_original_slots":plan.original.units,"complete_original_cases":plan.original.cases,
        "gate_processes_started":plan.gate_processes_started,"cargo_target_dir":target,
        "gate":gate.as_ref().ok(),"gate_error":validation.as_ref().err(),
        "composite_validation_gate":validation.as_ref().ok(),
        "gate_diagnostics":gate.as_ref().ok().map(proofs::gate_diagnostics),
        "process_error":observed.as_ref().err(),"inputs_before":before,
        "inputs_after":after.as_ref().ok(),"input_error":after.as_ref().err(),
        "changed_proof_inputs":after.as_ref().ok().map(|inputs| proofs::input_changes(&before.files, &inputs.files)),
        "changed_guarded_inputs":guarded_after.as_ref().ok().map(|inputs| proofs::input_changes(&guarded_before, inputs)),
        "guard_error":guarded_after.as_ref().err(),"inputs_unchanged":unchanged,
        "passed":validation.is_ok() && unchanged,
        "complete_host_matrices_remain_separate_required_checks":true});
    files::json(&runner.out.join("lift-linux-profile-gate.json"), &report)?;
    crate::diagnostics::emit(
        crate::diagnostics::Kind::ProofSlot,
        &runner.out.join("lift-linux-profile-gate.json"),
    );
    files::json(
        &runner.out.join("lift-host-proof-plan-after.json"),
        &json!(plan),
    )?;
    if !unchanged {
        return Err("app profile gate changed sealed source or recording inputs".into());
    }
    validation?;
    Ok(report)
}

fn lift(workspace: &Path, runner: &mut Runner) -> Result<Value> {
    let version = runner.run(
        "exact app-lift infrastructure version",
        "rust-anything",
        &["--version".into()],
        workspace,
    )?;
    if version.stdout.utf8.as_deref().map(str::trim) != Some("rust-anything 5.0.2") {
        return Err("app lift requires rust-anything 5.0.2 exactly".into());
    }
    let native_before = native_lift_inputs(workspace)?;
    files::json(
        &runner.out.join("lift-native-inputs-before.json"),
        &native_before,
    )?;
    let original_native_locks = crate::native_lock_sync::original(workspace)?;
    let protected = original_native_locks.protect(&protected_inputs(workspace)?)?;
    let fixture_custody = crate::lift_fixture_custody::run(workspace, runner)?;
    let proof_plan = proofs::plan(workspace)?;
    let accounting =
        crate::lift_fixture_custody::bridge_accounting(workspace, &proof_plan, &protected)?;
    let cases = accounting.files;
    let count = accounting.records;
    let copied_fixture_records: Vec<_> = fixture_custody.report()["packages"]
        .as_array()
        .ok_or("required fixture custody omitted package reports")?
        .iter()
        .flat_map(|package| {
            package["sources"]["copied_fixture_records"]
                .as_array()
                .into_iter()
                .flatten()
        })
        .cloned()
        .collect();
    let other_guarded_case_files = accounting.other_guarded_case_files;
    let http_cases = protected
        .keys()
        .filter(|p| p.starts_with("rust/app-cases/http/") && p.ends_with(".toml"))
        .count() as u64;
    if cases.len() != proofs::UNITS || count != proofs::CASES || http_cases == 0 {
        return Err("empty app-lift recording evidence refused".into());
    }
    files::json(
        &runner.out.join("lift-protected-inputs.json"),
        &json!({"files":protected,
        "bridge_record_files":cases.len(),"bridge_records":count,"http_cases":http_cases,
        "bridge_inventory_sha256":proof_plan.inventory_sha256,"selected_original_slots":proof_plan.slots,
        "copied_native_fixture_records":copied_fixture_records,
        "other_guarded_case_files":other_guarded_case_files,
        "extra_guarded_files_are_qualified_bridge_cases":false}),
    )?;
    let site_report = products::site(workspace, runner)?;
    let site = PathBuf::from(
        site_report["site"]
            .as_str()
            .ok_or("actual Rust site path missing")?,
    );
    krds_package::verify_site(&site)?;
    files::json(
        &runner.out.join("lift-shared-site-verifier.json"),
        &json!({
            "inputs":verifier_inputs(&source_inputs(workspace)?),
            "actual_site":site,"verified_by_shared_package_library":true
        }),
    )?;
    let manifest_path = runner.out.join("lift-site-manifest.json");
    files::json(&manifest_path, &site_report["files"])?;
    let manifest_sha256 = files::hash(&files::read(&manifest_path)?);
    let anchor = runner.out.join("lift-site.sha256");
    files::create(&anchor, format!("{manifest_sha256}\n").as_bytes())?;
    files::json(
        &runner.out.join("lift-site-input.json"),
        &json!({"asset_root":site,
        "manifest":manifest_path,"manifest_sha256":manifest_sha256,"external_anchor":anchor,
        "site_report_sha256":files::hash(&files::read(&runner.out.join("site.json"))?),
        "policy":"actual integrated Rust WASM and native krds_package assembly from this view; original executable HTML/JS is not an asset-root input"}),
    )?;
    app_checks(workspace, &site, "before-lift", runner)?;
    runner.run(
        "locked app-lift reference dependencies",
        "npm",
        &["ci".into()],
        workspace,
    )?;
    let host_profile_gate = lift_profile_gate(workspace, runner)?;
    verify_protected(workspace, &protected)?;
    let native_lock_custody_before = crate::native_lock_sync::before_lift(
        workspace,
        &original_native_locks,
        &fixture_custody,
        &protected,
        runner,
    )?;
    let mut command = runner.command(
        "rust-anything",
        &[
            "app".into(),
            "lift".into(),
            files::p(workspace)?,
            "--json".into(),
        ],
        workspace,
    )?;
    command
        .env("CARGO_TARGET_DIR", runner.out.join("app-lift-target"))
        .env("RUSTUP_TOOLCHAIN", crate::RUST_VERSION)
        .env("KRDS_ASSET_ROOT", &site);
    let event_index = runner.events.len();
    let output = runner.observe(
        "pinned automated app lift in exclusively owned original-path view",
        &mut command,
    )?;
    let bytes = output.stdout.decode()?;
    files::create(&runner.out.join("lift-report.stdout"), &bytes)?;
    let parsed = output_json(&output);
    if parsed.is_ok() {
        // Preserve the authored JSON bytes as well as the numbered stream.
        files::create(&runner.out.join("lift-report.json"), &bytes)?;
    }
    let observation = json!({"exit_code":output.exit_code,
        "signal":output.signal,"timed_out":output.timed_out,"report":parsed.as_ref().ok(),
        "parse_error":parsed.as_ref().err(),"process":runner.events.get(event_index),
        "stdout":output.stdout,"stderr":output.stderr});
    let observation_path = runner.out.join("lift-tool-observation.json");
    files::json(&observation_path, &observation)?;
    crate::diagnostics::emit_owned(
        crate::diagnostics::Kind::LiftTool,
        &observation_path,
        &runner.out,
    );
    if output.exit_code != Some(0) || output.timed_out {
        verify_protected(workspace, &protected)?;
        return Err(format!(
            "app lift failed with exit {:?}, timeout {}; authored diagnostics retained",
            output.exit_code, output.timed_out
        ));
    }
    let report = parsed?;
    qualify(&report, http_cases)?;
    let fixture_custody_after_lift =
        crate::lift_fixture_custody::after_lift(workspace, &fixture_custody, runner)?;
    let native_lock_custody = crate::native_lock_sync::qualify_after_lift(
        workspace,
        &original_native_locks,
        &native_lock_custody_before,
        &fixture_custody_after_lift,
        runner,
    )?;
    let qualified_native_protected = native_lock_custody.expected_protected_inputs(&protected)?;
    files::json(
        &runner
            .out
            .join("lift-qualified-native-fixture-protected-inputs.json"),
        &json!({"original_protected_inputs":protected,"qualified_fixture_native_inputs":qualified_native_protected,
            "qualification_scope":"two sealed fixture transitions and three independently reviewed actual native lock transitions; every other row is preserved",
            "original_protected_inputs_unchanged":false,"native_lock_transitions":fixture_custody_after_lift.report()["native_lock_transitions"],
            "additional_native_lock_custody":native_lock_custody.report()}),
    )?;
    verify_protected(workspace, &qualified_native_protected)?;
    let native_after = native_lift_inputs(workspace);
    let native_validation = native_after
        .as_ref()
        .map_err(Clone::clone)
        .and_then(|after| validate_native_lift(&native_before, after, &report));
    files::json(
        &runner.out.join("lift-native-inputs-after.json"),
        &json!({
        "before":native_before,"after":native_after.as_ref().ok(),
        "passed":native_validation.is_ok(),"error":native_validation.as_ref().err(),
        "unchanged_native_source_required":true,"native_dependency_checks_required":true}),
    )?;
    native_validation?;
    let binary = PathBuf::from(report["binary"].as_str().ok_or("lift binary omitted")?);
    let binary = if binary.is_absolute() {
        binary
    } else {
        workspace.join(binary)
    };
    let metadata = fs::symlink_metadata(&binary).map_err(|e| e.to_string())?;
    let binary = fs::canonicalize(&binary).map_err(|e| e.to_string())?;
    if metadata.file_type().is_symlink()
        || !metadata.is_file()
        || (!binary.starts_with(workspace) && !binary.starts_with(&runner.out))
        || files::mode(&binary)? & 0o111 == 0
    {
        return Err("lift binary is not an ordinary executable inside owned output".into());
    }
    let mut magic = [0; 4];
    fs::File::open(&binary)
        .map_err(|e| e.to_string())?
        .read_exact(&mut magic)
        .map_err(|e| e.to_string())?;
    if magic != *b"\x7fELF" {
        return Err("actual Linux app-lift binary is not ELF".into());
    }
    app_checks(workspace, &site, "after-lift", runner)?;
    verify_protected(workspace, &qualified_native_protected)?;
    let native_lock_custody_final = native_lock_custody.finish(workspace, runner)?;
    krds_package::verify_site(&site)?;
    if json!(files::tree(&site)?) != site_report["files"]
        || files::anchor(&anchor)? != manifest_sha256
        || files::hash(&files::read(&manifest_path)?) != manifest_sha256
    {
        return Err("app lift or replay changed its independently anchored Rust site".into());
    }
    let delivered = runner.out.join("lifted-binary/krds-server");
    files::copy(&binary, &delivered)?;
    Ok(
        json!({"lift":report,"binary":delivered,"binary_sha256":hash_file(&delivered)?.1,
        "host_profile_gate":host_profile_gate,
        "native_lift_inputs_before":native_before,"native_lift_inputs_after":native_after?,
        "lift_fixture_custody":fixture_custody.report(),
        "lift_fixture_custody_after_lift":fixture_custody_after_lift.report(),
        "native_lock_observations":native_lock_custody.observations(),
        "native_lock_custody":native_lock_custody.report(),
        "native_lock_custody_final":native_lock_custody_final,
        "site_manifest_sha256":manifest_sha256,"original_protected_inputs_unchanged":false,
        "qualified_native_protected_inputs_unchanged":true,
        "bridge_record_files":cases.len(),"bridge_records":count,"http_cases":http_cases,
        "copied_native_fixture_records":copied_fixture_records,
        "other_guarded_case_files":other_guarded_case_files,
        "integration_policy":"reference artifact only; primary selectively reviews production app changes; generated proof bindings/cases/metadata are never integrated automatically"}),
    )
}

fn hash_file(path: &Path) -> Result<(u64, String)> {
    let mut file = fs::File::open(path).map_err(|e| e.to_string())?;
    let mut digest = Sha256::new();
    let mut bytes = 0u64;
    let mut buffer = [0; 65536];
    loop {
        let count = file.read(&mut buffer).map_err(|e| e.to_string())?;
        if count == 0 {
            break;
        }
        bytes += count as u64;
        digest.update(&buffer[..count]);
    }
    if bytes != fs::metadata(path).map_err(|e| e.to_string())?.len() {
        return Err("file changed during streamed artifact hashing".into());
    }
    Ok((bytes, format!("{:x}", digest.finalize())))
}

/// Every ordinary file is hashed, including build outputs. Links are recorded
/// as raw target bytes and never followed; raw Unix file names stay lossless.
pub fn inventory(root: &Path) -> Result<Value> {
    fn visit(root: &Path, at: &Path, rows: &mut Vec<Value>) -> Result<()> {
        let mut entries = fs::read_dir(at)
            .map_err(|e| e.to_string())?
            .collect::<std::io::Result<Vec<_>>>()
            .map_err(|e| e.to_string())?;
        entries.sort_by_key(|e| e.file_name());
        for entry in entries {
            let path = entry.path();
            let relative = path.strip_prefix(root).map_err(|e| e.to_string())?;
            let metadata = fs::symlink_metadata(&path).map_err(|e| e.to_string())?;
            let mut row = json!({"path_base64":STANDARD.encode(relative.as_os_str().as_encoded_bytes()),"path_utf8":relative.to_str()});
            if metadata.file_type().is_symlink() {
                let target = fs::read_link(&path).map_err(|e| e.to_string())?;
                let bytes = target.as_os_str().as_encoded_bytes();
                row["kind"] = json!("symlink");
                row["target_base64"] = json!(STANDARD.encode(bytes));
                row["bytes"] = json!(bytes.len());
                row["sha256"] = json!(files::hash(bytes));
            } else if metadata.is_dir() {
                row["kind"] = json!("directory");
                visit(root, &path, rows)?;
            } else if metadata.is_file() {
                let (bytes, hash) = hash_file(&path)?;
                row["kind"] = json!("file");
                row["bytes"] = json!(bytes);
                row["sha256"] = json!(hash);
            } else {
                return Err(format!("special file in lift output: {}", path.display()));
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                row["mode"] = json!(metadata.permissions().mode() & 0o7777);
            }
            #[cfg(not(unix))]
            {
                row["readonly"] = json!(metadata.permissions().readonly());
            }
            rows.push(row);
        }
        Ok(())
    }
    let metadata = fs::symlink_metadata(root).map_err(|e| e.to_string())?;
    if !metadata.is_dir() || metadata.file_type().is_symlink() {
        return Err("lift inventory root must be an ordinary directory".into());
    }
    let mut rows = Vec::new();
    visit(root, root, &mut rows)?;
    Ok(
        json!({"schema":"krds/pipeline-lift-files@1","root":root,"files":rows,
        "path_encoding":"OsStr encoded bytes; raw bytes on Unix; symlinks never followed"}),
    )
}

fn source_archive_excluded(path: &Path) -> bool {
    let fixture = path.components().any(|c| {
        ["fixtures", "file-cases", "read-fixtures"]
            .iter()
            .any(|s| c.as_os_str() == *s)
    });
    !fixture
        && path.components().any(|c| {
            [
                ".git",
                "node_modules",
                "target",
                "build",
                "dist",
                "pkg",
                ".tools",
                "__pycache__",
            ]
            .iter()
            .any(|s| c.as_os_str() == *s)
        })
}

pub fn archive_copy(root: &Path, output: &Path) -> Result<Value> {
    let root = fs::canonicalize(root).map_err(|e| e.to_string())?;
    if files::future_path(output)?.starts_with(&root) {
        return Err("lift source archive must be outside the owned view".into());
    }
    fs::create_dir_all(output.parent().ok_or("archive parent missing")?)
        .map_err(|e| e.to_string())?;
    let file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output)
        .map_err(|e| e.to_string())?;
    let gzip = flate2::write::GzEncoder::new(file, flate2::Compression::default());
    let mut tar = tar::Builder::new(gzip);
    tar.follow_symlinks(false);
    let mut excluded = Vec::new();
    fn visit(
        root: &Path,
        at: &Path,
        tar: &mut tar::Builder<flate2::write::GzEncoder<fs::File>>,
        excluded: &mut Vec<Value>,
    ) -> Result<()> {
        let mut entries = fs::read_dir(at)
            .map_err(|e| e.to_string())?
            .collect::<std::io::Result<Vec<_>>>()
            .map_err(|e| e.to_string())?;
        entries.sort_by_key(|e| e.file_name());
        for entry in entries {
            let path = entry.path();
            let relative = path.strip_prefix(root).map_err(|e| e.to_string())?;
            if !files::safe_relative(relative) {
                return Err("unsafe lift source archive path".into());
            }
            if source_archive_excluded(relative) {
                excluded.push(json!({"path_base64":STANDARD.encode(relative.as_os_str().as_encoded_bytes()),"reason":"Git/build/dependency cache; complete hashes remain in the full inventory"}));
                continue;
            }
            let metadata = fs::symlink_metadata(&path).map_err(|e| e.to_string())?;
            if metadata.file_type().is_symlink() {
                let target = fs::read_link(&path).map_err(|e| e.to_string())?;
                let mut depth = relative.parent().map_or(0, |p| p.components().count());
                for component in target.components() {
                    match component {
                        Component::Normal(_) => depth += 1,
                        Component::CurDir => {}
                        Component::ParentDir if depth > 0 => depth -= 1,
                        _ => {
                            return Err("escaping lift reference symlink refused in archive".into());
                        }
                    }
                }
            } else if !metadata.is_dir() && !metadata.is_file() {
                return Err("special file in lift source archive".into());
            }
            let mut header = tar::Header::new_gnu();
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                header.set_mode(metadata.permissions().mode() & 0o7777);
            }
            #[cfg(not(unix))]
            header.set_mode(files::mode(&path)?);
            header.set_uid(0);
            header.set_gid(0);
            header.set_mtime(0);
            if metadata.file_type().is_symlink() {
                header.set_entry_type(tar::EntryType::Symlink);
                header.set_size(0);
                tar.append_link(
                    &mut header,
                    relative,
                    fs::read_link(&path).map_err(|e| e.to_string())?,
                )
                .map_err(|e| e.to_string())?;
            } else if metadata.is_dir() {
                header.set_entry_type(tar::EntryType::Directory);
                header.set_size(0);
                tar.append_data(&mut header, relative, std::io::empty())
                    .map_err(|e| e.to_string())?;
            } else {
                header.set_entry_type(tar::EntryType::Regular);
                header.set_size(metadata.len());
                tar.append_data(
                    &mut header,
                    relative,
                    fs::File::open(&path).map_err(|e| e.to_string())?,
                )
                .map_err(|e| e.to_string())?;
            }
            if metadata.is_dir() && !metadata.file_type().is_symlink() {
                visit(root, &path, tar, excluded)?;
            }
        }
        Ok(())
    }
    visit(&root, &root, &mut tar, &mut excluded)?;
    tar.into_inner()
        .map_err(|e| e.to_string())?
        .finish()
        .map_err(|e| e.to_string())?;
    let (bytes, sha256) = hash_file(output)?;
    let report = json!({"schema":"krds/pipeline-lift-source-copy@1","root":root,"archive":output,"bytes":bytes,"sha256":sha256,"excluded":excluded,
        "policy":"complete source and reference copy, including changed proof bindings and unchanged cases; no automatic live integration; cache contents remain hashed in full inventories"});
    files::json(&output.with_extension("gz.json"), &report)?;
    Ok(report)
}

fn capture(workspace: &Path, runner: &Runner) -> Result<Value> {
    let view_files = runner.out.join("lift-view-files.json");
    files::json(&view_files, &inventory(workspace)?)?;
    let archive = archive_copy(
        workspace,
        &runner.out.join("archives/lift-source-copy.tar.gz"),
    )?;
    let report_path = runner.out.join("lift-report.json");
    let mut tool_stage = json!(null);
    if report_path.exists() {
        let report: Value =
            serde_json::from_slice(&files::read(&report_path)?).map_err(|e| e.to_string())?;
        if let Some(path) = report["stage"].as_str() {
            let path = PathBuf::from(path);
            if path.exists() {
                let path = fs::canonicalize(path).map_err(|e| e.to_string())?;
                if !path.starts_with(workspace) && !path.starts_with(&runner.out) {
                    return Err("lift tool stage is outside exclusively owned output".into());
                }
                let stage_files = runner.out.join("lift-tool-stage-files.json");
                files::json(&stage_files, &inventory(&path)?)?;
                tool_stage = json!({"path":path,"files_manifest":stage_files,"files_manifest_sha256":files::hash(&files::read(&stage_files)?),
                    "archive":archive_copy(&path, &runner.out.join("archives/tool-lift-source-copy.tar.gz"))?});
            } else {
                tool_stage = json!({"authored_path":path,"present_after_tool":false});
            }
        }
    }
    Ok(
        json!({"view_files":view_files,"view_files_sha256":files::hash(&files::read(&view_files)?),"source_archive":archive,"tool_stage":tool_stage}),
    )
}

pub fn run(source: &Path, view: &Path, runner: &mut Runner) -> Result<Value> {
    let before = source_inputs(source)?;
    files::json(
        &runner.out.join("app-lift-inputs.json"),
        &json!({"source":source,"inputs":before,
        "app_inputs":stage::app_inputs(source)?,"shared_site_verifier_inputs":verifier_inputs(&before),
        "policy":"read-only inputs; standard product staging still excludes app"}),
    )?;
    let preflight = validate_view(source, view).and_then(|()| {
        if cfg!(target_os = "linux") { Ok(()) } else { Err("app lift requires an ephemeral Linux host; the live Mac canonical path is never used".into()) }
    });
    if let Err(error) = preflight {
        files::json(
            &runner.out.join("app-lift.json"),
            &json!({"schema":"krds/pipeline-app-lift@1","passed":false,"complete":false,"error":error,"processes_started":0,"execution_view":view}),
        )?;
        return Err(error);
    }
    let workspace = match stage::prepare(source, runner, Some(view)) {
        Ok(workspace) => workspace,
        Err(error) => {
            let retained = runner.out.join("workspace");
            let artifacts = if retained.is_dir() {
                capture(&retained, runner)
            } else {
                Ok(json!(null))
            };
            files::json(
                &runner.out.join("app-lift.json"),
                &json!({"schema":"krds/pipeline-app-lift@1","passed":false,"complete":false,"error":error,"artifacts":artifacts.ok(),"retained_view":retained}),
            )?;
            return Err(error);
        }
    };
    let result = stage::copy_app_inputs(source, &workspace.root).and_then(|inputs| {
        files::json(&runner.out.join("app-lift-copy.json"), &inputs)?;
        crate::reference::original_unit_profile(source, &workspace.root, runner)?;
        lift(&workspace.root, runner)
    });
    let artifacts = capture(&workspace.root, runner);
    let unchanged = source_inputs(source).map(|after| after == before);
    let retention = workspace.retain();
    let errors: Vec<_> = [
        result.as_ref().err(),
        artifacts.as_ref().err(),
        unchanged.as_ref().err(),
        retention.as_ref().err(),
    ]
    .into_iter()
    .flatten()
    .cloned()
    .collect();
    let passed = errors.is_empty() && unchanged == Ok(true);
    let output_files = runner.out.join("lift-owned-result-files.json");
    files::json(&output_files, &inventory(&runner.out)?)?;
    let report = json!({"schema":"krds/pipeline-app-lift@1","passed":passed,"complete":passed,
        "lift_result":result.as_ref().ok(),"errors":errors,"source_unchanged":unchanged == Ok(true),
        "execution_view":view,"retained_view":retention.as_ref().ok(),"artifacts":artifacts.as_ref().ok(),
        "all_owned_result_files":output_files,"all_owned_result_files_sha256":files::hash(&files::read(&output_files)?),
        "integration":"reference qualification only; primary reviews/selects production app files; proof rewrites are retained and never applied to live source"});
    files::json(&runner.out.join("app-lift.json"), &report)?;
    crate::diagnostics::emit(
        crate::diagnostics::Kind::Validation,
        &runner.out.join("app-lift.json"),
    );
    if !passed {
        return Err(format!(
            "app lift did not qualify; unchanged source: {unchanged:?}; diagnostics: {errors:?}"
        ));
    }
    Ok(report)
}
