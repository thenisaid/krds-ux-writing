//! Mandatory immutable upstream and current native callback qualification.
use crate::{Result, files, runner::Runner, stage};
use serde_json::{Value, json};
use std::{collections::BTreeMap, path::Path};

const UPSTREAM: &str = "fd6490132f27a103f29da14e9f5c610231de6669";

fn seal(path: &Path) -> Result<Value> {
    let raw = files::read(path)?;
    Ok(json!({"path":files::p(path)?,"bytes":raw.len(),
        "sha256":files::hash(&raw),"mode":files::mode(path)?}))
}

fn source_inputs(source: &Path) -> Result<BTreeMap<String, Value>> {
    stage::inputs(source)?
        .into_iter()
        .filter(|(_, row)| row["bytes"].is_u64())
        .map(|(relative, _)| Ok((relative.clone(), seal(&source.join(relative))?)))
        .collect()
}

pub fn run(source: &Path, runner: &mut Runner) -> Result<Value> {
    if !runner
        .out
        .starts_with(source.join("rust/pipeline/evidence"))
    {
        return Err(
            "upstream gate requires a new owned rust/pipeline/evidence output directory".into(),
        );
    }
    let before = source_inputs(source)?;
    files::json(
        &runner.out.join("upstream-source-before.json"),
        &json!(before),
    )?;
    let result = execute(source, runner, &before);
    let after = source_inputs(source)?;
    files::json(
        &runner.out.join("upstream-source-after.json"),
        &json!(after),
    )?;
    files::json(
        &runner.out.join("upstream-command-events.json"),
        &json!({"schema":"krds/upstream-child-command-events@1","events":runner.events}),
    )?;
    let evidence = crate::upstream_evidence::archive(&runner.out);
    if let Err(error) = &evidence {
        files::json(
            &runner.out.join("upstream-evidence-archive-refusal.json"),
            &json!({"schema":"krds/upstream-evidence-archive-refusal@1","passed":false,
                "error":error,"native_checks_passed":result.is_ok(),"source_inputs_unchanged":before==after}),
        )?;
    }
    let result = result.and_then(|mut value| {
        value["evidence_archive"] = evidence.as_ref().map_err(Clone::clone)?.clone();
        Ok(value)
    });
    let passed = result.is_ok() && before == after;
    let report = json!({"schema":"krds/current-upstream-native-gate@1",
        "upstream":UPSTREAM,"passed":passed,"source_inputs_unchanged":before==after,
        "result":result.as_ref().ok(),"error":result.as_ref().err(),
        "artifact_custody_passed":evidence.is_ok(),"artifact_custody_error":evidence.as_ref().err(),
        "historical_merged_config_and_callback_and_index_refusals_preserved":true,
        "actual_provider_and_host_product_gates_required_separately":true});
    files::json(&runner.out.join("upstream-gate.json"), &report)?;
    result?;
    if !passed {
        return Err("upstream qualification changed a source, lock or immutable input".into());
    }
    Ok(report)
}

fn execute(source: &Path, runner: &mut Runner, before: &BTreeMap<String, Value>) -> Result<Value> {
    let node = runner.run(
        "exact upstream Node infrastructure",
        "node",
        &["--version".into()],
        source,
    )?;
    if node.stdout.decode()? != b"v22.23.5\n" {
        return Err("upstream native gate requires actual Node 22.23.5".into());
    }
    let host_reference = runner.run(
        "twice-recorded actual host original callbacks before native producer",
        "node",
        &[
            files::p(&source.join("rust/upstream-qualification/record-host-reference.mjs"))?,
            "--root".into(),
            files::p(source)?,
            "--out".into(),
            files::p(&runner.out.join("actual-host-callback-reference"))?,
        ],
        source,
    )?;
    let host_reference: Value = serde_json::from_slice(&host_reference.stdout.decode()?)
        .map_err(|error| error.to_string())?;
    let host_anchor = source.join(
        host_reference["anchor"]["path"]
            .as_str()
            .ok_or("actual host reference anchor missing")?,
    );
    let host_anchor_before = seal(&host_anchor)?;
    if host_reference["passed"] != true
        || host_reference["records"] != 1376
        || host_reference["pairs"] != 688
        || !host_anchor.starts_with(&runner.out)
        || ["bytes", "sha256", "mode"]
            .iter()
            .any(|key| host_anchor_before[*key] != host_reference["anchor"][*key])
    {
        return Err("actual host original reference did not qualify before native build".into());
    }
    let host_anchor_hash = host_anchor_before["sha256"]
        .as_str()
        .ok_or("missing frozen host anchor digest")?
        .to_owned();
    files::json(
        &runner
            .out
            .join("upstream-host-reference-before-producer.json"),
        &json!({"schema":"krds/actual-host-reference-before-native-producer@1",
            "anchor":host_anchor_before,"native_producer_started":false,
            "original_records":1376,"equal_pairs":688}),
    )?;
    let manifest = source.join("rust/upstream-qualification/Cargo.toml");
    runner.cargo(
        "upstream pinned formatting",
        &manifest,
        &["fmt", "--", "--check"],
        source,
    )?;
    runner.cargo(
        "upstream strict locked release all-target Clippy",
        &manifest,
        &[
            "clippy",
            "--locked",
            "--release",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ],
        source,
    )?;
    let metadata = runner.cargo(
        "complete locked upstream metadata",
        &manifest,
        &["metadata", "--locked", "--format-version", "1"],
        source,
    )?;
    let resolved: Value =
        serde_json::from_slice(&metadata.stdout.decode()?).map_err(|e| e.to_string())?;
    let root = resolved["resolve"]["root"]
        .as_str()
        .ok_or("missing resolved upstream root")?;
    let packages = resolved["packages"]
        .as_array()
        .ok_or("missing complete upstream packages")?;
    let manifest_name = files::p(&manifest)?;
    if !packages
        .iter()
        .any(|package| package["id"] == root && package["manifest_path"] == manifest_name)
    {
        return Err("resolved upstream root differs from its actual manifest".into());
    }
    let metadata_path = runner.out.join("upstream-complete-locked-metadata.json");
    files::create(&metadata_path, &metadata.stdout.decode()?)?;
    let producer_started_unix_ms = u64::try_from(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|error| error.to_string())?
            .as_millis(),
    )
    .map_err(|error| error.to_string())?;
    let build = runner.cargo(
        "canonical locked release upstream executable",
        &manifest,
        &[
            "build",
            "--locked",
            "--release",
            "--bin",
            "krds-upstream-qualification",
            "--message-format=json",
        ],
        source,
    )?;
    let after_build = source_inputs(source)?;
    let command_path = runner.out.join("upstream-canonical-build-command.json");
    let event = runner
        .events
        .last()
        .ok_or("missing actual upstream build event")?
        .clone();
    files::json(
        &command_path,
        &json!({"schema":"krds/current-canonical-native-build-command@1",
        "actual_command_event":event,"producer_started_unix_ms":producer_started_unix_ms,
        "exit_code":build.exit_code,"timed_out":build.timed_out,
        "input_before":before,"input_after":after_build,"inputs_unchanged":before==&after_build}),
    )?;
    if before != &after_build {
        return Err("canonical upstream build changed its complete inputs".into());
    }
    let artifacts = String::from_utf8(build.stdout.decode()?)
        .map_err(|e| e.to_string())?
        .lines()
        .map(serde_json::from_str::<Value>)
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    let selected = artifacts
        .iter()
        .filter(|artifact| {
            artifact["reason"] == "compiler-artifact"
                && artifact["package_id"] == root
                && artifact["target"]["name"] == "krds-upstream-qualification"
                && artifact["executable"].is_string()
        })
        .collect::<Vec<_>>();
    if selected.len() != 1 {
        return Err("exactly one actual upstream compiler executable is required".into());
    }
    let executable = Path::new(
        selected[0]["executable"]
            .as_str()
            .ok_or("missing actual executable")?,
    );
    if !executable.starts_with(runner.out.join("cargo-target")) {
        return Err("upstream executable is outside its dedicated build target".into());
    }
    let binary = runner.out.join(if cfg!(windows) {
        "upstream-native.exe"
    } else {
        "upstream-native.asset"
    });
    files::copy(executable, &binary)?;
    let binding_path = runner.out.join("upstream-native-build-binding.json");
    files::json(
        &binding_path,
        &json!({"schema":"krds/canonical-native-callback-build-binding@1",
        "probe_protocol":"krds/native-callback-probe@1","upstream":UPSTREAM,"passed":true,
        "native_binary":seal(&binary)?,"actual_build_output_at_copy":seal(executable)?,
        "probe_args":["callbacks"],"probe_source":seal(&source.join("rust/upstream-qualification/src/callback_probe.rs"))?,
        "file_seals":before.values().collect::<Vec<_>>(),"build_command_receipt":seal(&command_path)?,
        "complete_resolved_metadata":seal(&metadata_path)?,"actual_compiler_artifact":selected[0],
        "local_package_identities":packages.iter().filter(|package|package["source"].is_null()).map(|package|&package["id"]).collect::<Vec<_>>(),
        "source_scope":"complete staged source inventory including immutable references, locks, crate-external includes and bootstrap inputs",
        "immutable_executable_selected_before_execution":true,"no_original_callback_runtime_fallback":true}),
    )?;
    let configuration = runner.run(
        "six unchanged immutable upstream deployment controls",
        files::p(&binary)?.as_str(),
        &[
            "reference-config".into(),
            "--source".into(),
            files::p(source)?,
            "--out".into(),
            files::p(&runner.out.join("upstream-six-controls"))?,
        ],
        source,
    )?;
    let configuration: Value =
        serde_json::from_slice(&configuration.stdout.decode()?).map_err(|e| e.to_string())?;
    if configuration["passed"] != true || configuration["source_files"] != 232 {
        return Err("all unchanged upstream deployment controls must qualify".into());
    }
    let controls = runner.run(
        "actual Node JSON reader-lock lifecycle controls",
        "node",
        &[files::p(&source.join(
            "rust/upstream-qualification/tests/fetch-json-lifecycle.mjs",
        ))?],
        source,
    )?;
    let controls_path = runner.out.join("actual-node-json-reader-controls.json");
    files::create(&controls_path, &controls.stdout.decode()?)?;
    let transport_dir = runner.out.join("actual-original-kv-transport");
    runner.run(
        "twice-recorded actual original local KV transport",
        "node",
        &[
            files::p(&source.join("rust/upstream-qualification/qualify-kv-transport.mjs"))?,
            "--root".into(),
            files::p(source)?,
            "--out".into(),
            files::p(&transport_dir)?,
        ],
        source,
    )?;
    let comparison_dir = runner.out.join("native-callbacks");
    let verifier = source.join("rust/upstream-qualification/verify-native-callbacks.mjs");
    let verifier_args = vec![
        files::p(&verifier)?,
        "--root".into(),
        files::p(source)?,
        "--reference".into(),
        files::p(&source.join("rust/upstream-reference/fd64901"))?,
        "--host-reference".into(),
        files::p(&host_anchor)?,
        "--host-reference-sha256".into(),
        host_anchor_hash.clone(),
        "--native".into(),
        files::p(&binary)?,
        "--binding".into(),
        files::p(&binding_path)?,
        "--out".into(),
        files::p(&comparison_dir)?,
        "--host-controls".into(),
        files::p(&controls_path)?,
        "--kv-transport".into(),
        files::p(&transport_dir.join("actual-original-kv-transport-supplement.json"))?,
    ];
    runner.run(
        "all immutable native callbacks with exact counterparts",
        "node",
        &verifier_args,
        source,
    )?;
    let comparison: Value = serde_json::from_slice(&files::read(
        &comparison_dir.join("native-callback-comparison.json"),
    )?)
    .map_err(|e| e.to_string())?;
    if comparison["exact_complete_callback_qualification_passed"] != true
        || comparison["native_records_compared"] != 1376
        || comparison["native_records_fully_passed"] != 1376
        || comparison["missing_counterparts"] != 0
        || comparison["native_process_or_protocol_refusals"] != 0
        || comparison["native_trial_pairs"]
            .as_array()
            .is_none_or(|pairs| {
                pairs.len() != 688
                    || pairs
                        .iter()
                        .any(|pair| pair["complete"] != true || pair["equal"] != true)
            })
    {
        return Err(
            "complete 1376-record callback and 688-repeat qualification is required".into(),
        );
    }
    runner.run(
        "source byte and mode drift refuse before native callbacks",
        "node",
        &[
            files::p(
                &source.join("rust/upstream-qualification/tests/source-inventory-controls.mjs"),
            )?,
            "--root".into(),
            files::p(source)?,
            "--native".into(),
            files::p(&binary)?,
            "--binding".into(),
            files::p(&binding_path)?,
            "--out".into(),
            files::p(&runner.out.join("source-drift-controls"))?,
        ],
        source,
    )?;
    let host_refusals = runner.run(
        "actual host anchor, archived runtime and source drift refuse before callbacks",
        "node",
        &[
            files::p(
                &source.join("rust/upstream-qualification/tests/host-reference-controls.mjs"),
            )?,
            "--root".into(),
            files::p(source)?,
            "--native".into(),
            files::p(&binary)?,
            "--binding".into(),
            files::p(&binding_path)?,
            "--host-reference".into(),
            files::p(&host_anchor)?,
            "--host-reference-sha256".into(),
            host_anchor_hash,
            "--out".into(),
            files::p(&runner.out.join("host-reference-drift-controls"))?,
        ],
        source,
    )?;
    let host_refusals: Value = serde_json::from_slice(&host_refusals.stdout.decode()?)
        .map_err(|error| error.to_string())?;
    if host_refusals["passed"] != true
        || host_refusals["controls"] != 10
        || host_refusals["native_callbacks_executed"] != 0
    {
        return Err("all actual host reference drift controls must refuse before callbacks".into());
    }
    runner.cargo(
        "actual unmodified thirty-second production header and body deadlines",
        &manifest,
        &[
            "test",
            "--locked",
            "--release",
            "--test",
            "production_deadline",
            "--",
            "--nocapture",
        ],
        source,
    )?;
    let installed = runner.run(
        "native CLI installation, exact streams, fallback zero and tamper refusals",
        files::p(&binary)?.as_str(),
        &[
            "npm".into(),
            "--source".into(),
            files::p(source)?,
            "--out".into(),
            files::p(&runner.out.join("native-npm-cli"))?,
            "--build-target".into(),
            files::p(&runner.out.join("cargo-target"))?,
        ],
        source,
    )?;
    let installed: Value =
        serde_json::from_slice(&installed.stdout.decode()?).map_err(|e| e.to_string())?;
    if installed["passed"] != true {
        return Err("native installed CLI qualification failed".into());
    }
    Ok(
        json!({"unchanged_upstream_controls":6,"complete_native_callback_records":1376,"equal_repeat_pairs":688,
        "missing_counterparts":0,"source_byte_and_mode_refusals":true,"actual_production_deadlines":true,
        "actual_host_anchor_runtime_and_source_refusals":10,
        "native_CLI_installation_and_tamper_controls":installed,"native_binary_binding":binding_path,
        "direct_Cloudflare_callbacks_are_separate_from_provider_dispatch":true}),
    )
}
