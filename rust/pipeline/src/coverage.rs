//! Same-run original-only coverage, kept separate from every immutable recording.
use crate::{
    Result, app, files, proofs,
    runner::{Runner, require_complete},
    stage,
};
use krds_host_profiles::{LINUX_PROOF, MAC_PROOF};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    process::Command,
};

pub const INITIAL_METADATA_SHA256: &str =
    "1ead5dacacbd6849ff30c5cc8c668fd7d5773806e1caf07f6a8df18cccdb2907";
pub const MANIFEST_SHA256: &str =
    "9b10cd1ca0a70c2f3426af561d360bea42030a6be2fd825d75faaa382232b900";
// Read from the unchanged 5.0.2 src/harness.rs:22-23, not inferred from output.
pub const WORK_DIR: &str = ".rust-anything";
pub const COVERAGE_DIR: &str = "coverage";
// The pinned recorder writes this file even when no input times out.
pub const TIMED_OUT: &str = "timed-out.json";
const REFERENCE: &str = "rust/native-support/reference";
const SOURCE_FILES: &[(&str, &str)] = &[
    (
        "api-switch.js",
        "fa1f736f18616e2c04ded22e616103307b24fd25c7aa39d87aad0f950c658ca9",
    ),
    (
        "common.js",
        "e5bc57212c187b9d86135754ffd53abb1263b25e1444772f743ed63332e59258",
    ),
];

fn require(ok: bool, error: &str) -> Result<()> {
    if ok { Ok(()) } else { Err(error.into()) }
}

fn records(bytes: &[u8]) -> Result<Vec<Value>> {
    require(
        bytes.ends_with(b"\n"),
        "coverage capture corpus lacks its final line end",
    )?;
    bytes[..bytes.len() - 1]
        .split(|byte| *byte == b'\n')
        .map(|line| {
            require(
                !line.is_empty(),
                "coverage capture contains an empty recording line",
            )?;
            serde_json::from_slice(line).map_err(|error| error.to_string())
        })
        .collect()
}

fn frozen(bytes: &[u8]) -> Result<Vec<Value>> {
    require(
        files::hash(bytes) == proofs::LINUX_CASES_SHA256,
        "coverage input corpus differs from the sealed Linux original",
    )?;
    let rows = records(bytes)?;
    require(
        rows.len() == 27
            && rows.iter().filter(|row| row.get("error").is_some()).count() == 1
            && rows.iter().filter(|row| row.get("ok").is_some()).count() == 26,
        "coverage capture requires all 26 original returns and the one original error",
    )?;
    require(
        rows.iter()
            .all(|row| row["fn"] == "switchAi" && row["args"].is_array()),
        "coverage capture input function or arguments changed",
    )?;
    Ok(rows)
}

pub fn sealed_inputs(corpus: &[u8]) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    for row in frozen(corpus)? {
        bytes.extend(
            serde_json::to_vec(&json!({"fn":row["fn"],"args":row["args"]}))
                .map_err(|e| e.to_string())?,
        );
        bytes.push(b'\n');
    }
    Ok(bytes)
}

pub fn validate_inputs(corpus: &[u8], inputs: &[u8]) -> Result<()> {
    require(
        sealed_inputs(corpus)? == inputs,
        "coverage capture omitted, added, reordered or altered the sealed input table",
    )
}

/// The pinned 5.0.2 record subcommand has no JSON-output flag. Its authored
/// stdout remains a stream; fresh recorded files supply the structured facts.
pub fn recorder_arguments(directory: &Path, inputs: &Path) -> Result<Vec<String>> {
    Ok(vec![
        "record".into(),
        files::p(directory)?,
        "--count".into(),
        "0".into(),
        "--inputs".into(),
        files::p(inputs)?,
    ])
}

pub fn recorder_file_report(cases: &[u8], metadata: &Value, timed_out: &[u8]) -> Result<Value> {
    let rows = records(cases)?;
    let returns = rows.iter().filter(|row| row.get("ok").is_some()).count();
    let errors = rows.iter().filter(|row| row.get("error").is_some()).count();
    let timeouts: Value = serde_json::from_slice(timed_out).map_err(|error| error.to_string())?;
    require(
        rows.len() == 27
            && returns == 26
            && errors == 1
            && rows.iter().all(|row| {
                row["fn"] == "switchAi"
                    && row["args"].is_array()
                    && (row.get("ok").is_some() != row.get("error").is_some())
            })
            && metadata["unit"] == "api-switch.js"
            && metadata["cases"] == 27
            && timeouts.as_array().is_some_and(Vec::is_empty),
        "original recorder files omitted, added, timed out or altered the required 27 cases",
    )?;
    Ok(
        json!({"schema":"krds/pinned-recorder-files@1","cases":rows.len(),
        "returns":returns,"errors":errors,"per_function":{"switchAi":rows.len()},
        "timed_out":timeouts,"coverage":metadata["coverage"],
        "stdout_contract":"authored human-readable 5.0.2 record output, retained without JSON interpretation"}),
    )
}

pub fn compare_capture(corpus: &[u8], captured: &[u8]) -> Result<Value> {
    let expected = frozen(corpus)?;
    let actual = records(captured)?;
    let mut rows = Vec::new();
    for (index, original) in expected.iter().enumerate() {
        let observed = actual.get(index);
        let original_bytes = serde_json::to_vec(original).map_err(|e| e.to_string())?;
        let observed_bytes = observed
            .map(serde_json::to_vec)
            .transpose()
            .map_err(|e| e.to_string())?;
        rows.push(json!({"index":index,"fn":original["fn"],
            "fn_args_match":observed.is_some_and(|row| {
                serde_json::to_vec(&json!({"fn":row["fn"],"args":row["args"]})).ok()
                    == serde_json::to_vec(&json!({"fn":original["fn"],"args":original["args"]})).ok()
            }),
            "exact_all_result_channels":observed_bytes.as_ref() == Some(&original_bytes),
            "expected_row_sha256":files::hash(&original_bytes),
            "consumed_row_sha256":observed_bytes.as_ref().map(|bytes| files::hash(bytes))}));
    }
    let returns = actual.iter().filter(|row| row.get("ok").is_some()).count();
    let errors = actual
        .iter()
        .filter(|row| row.get("error").is_some())
        .count();
    let byte_match = corpus == captured;
    let passed = actual.len() == 27
        && returns == 26
        && errors == 1
        && byte_match
        && rows
            .iter()
            .all(|row| row["fn_args_match"] == true && row["exact_all_result_channels"] == true);
    Ok(
        json!({"passed":passed,"cases":actual.len(),"returns":returns,"errors":errors,
        "raw_case_bytes_match":byte_match,"frozen_sha256":files::hash(corpus),
        "captured_sha256":files::hash(captured),"rows":rows}),
    )
}

/// Raw gate policy only. A missing coverage check still needs real execution.
pub fn raw_gate_policy(raw: &Value, slot: &proofs::Slot) -> Result<bool> {
    let expected = proofs::expected_inventory()?
        .proofs
        .into_iter()
        .find(|proof| proof.proof == MAC_PROOF)
        .ok_or("original Mac slot missing from frozen inventory")?;
    require(
        slot.selected_proof == LINUX_PROOF
            && slot.original.proof == MAC_PROOF
            && slot.original == expected
            && slot.case_path == format!("{LINUX_PROOF}/cases.jsonl")
            && slot.cases_sha256 == proofs::LINUX_CASES_SHA256
            && slot.cases == 27
            && slot.error_cases == 1
            && slot.required_host == "linux",
        "independent coverage is only authorized for the sealed Linux counterpart slot",
    )?;
    require_complete(raw, "raw pinned Linux profile gate")?;
    let checks = raw["checks"]
        .as_array()
        .ok_or("raw profile gate omitted checks")?;
    let mut names = BTreeSet::new();
    for check in checks {
        let name = check["name"]
            .as_str()
            .ok_or("raw profile check name missing")?;
        require(
            names.insert(name) && check["passed"] == true,
            "independent coverage cannot override a duplicate or failing raw gate check",
        )?;
    }
    let missing = proofs::GATE_CHECKS
        .iter()
        .copied()
        .filter(|name| !names.contains(name))
        .collect::<Vec<_>>();
    require(
        missing.is_empty() || missing == ["coverage"],
        "raw profile gate omitted another mandatory check",
    )?;
    let behavior = checks
        .iter()
        .find(|check| check["name"] == "behavior")
        .ok_or("raw profile gate omitted behavior")?;
    require(
        behavior["detail"] == "27/27 recorded cases match",
        "raw profile gate did not match all 27 original cases",
    )?;
    Ok(!missing.is_empty())
}

/// Independently reproduce 5.0.2's UTF-16 V8-offset line measurement.
/// Sources map file names to their exact file URL and unchanged original text.
pub fn measure(sources: &BTreeMap<String, (String, String)>, reports: &[Value]) -> Result<Value> {
    require(
        sources.keys().map(String::as_str).collect::<BTreeSet<_>>()
            == BTreeSet::from(["api-switch.js", "common.js"])
            && !reports.is_empty(),
        "coverage must contain both unchanged original sources and raw V8 reports",
    )?;
    let mut files = Vec::new();
    let (mut total, mut reached) = (0usize, 0usize);
    for (name, (url, text)) in sources {
        let units = text.encode_utf16().count();
        let mut ran = vec![false; units];
        let mut seen = false;
        for report in reports {
            require(
                !report["source-map-cache"]
                    .as_object()
                    .is_some_and(|cache| cache.contains_key(url)),
                "coverage offsets refer to a transformed original source",
            )?;
            let scripts = report["result"]
                .as_array()
                .ok_or("raw V8 coverage omitted its result array")?;
            for script in scripts.iter().filter(|script| script["url"] == *url) {
                seen = true;
                let mut counts = vec![0u64; units];
                let functions = script["functions"]
                    .as_array()
                    .ok_or("raw V8 source functions missing")?;
                for function in functions {
                    let ranges = function["ranges"]
                        .as_array()
                        .ok_or("raw V8 function ranges missing")?;
                    for range in ranges {
                        let start = usize::try_from(
                            range["startOffset"]
                                .as_u64()
                                .ok_or("raw V8 start offset missing")?,
                        )
                        .map_err(|e| e.to_string())?;
                        let end = usize::try_from(
                            range["endOffset"]
                                .as_u64()
                                .ok_or("raw V8 end offset missing")?,
                        )
                        .map_err(|e| e.to_string())?
                        .min(units);
                        let count = range["count"]
                            .as_u64()
                            .ok_or("raw V8 execution count missing")?;
                        if start < end {
                            counts[start..end].fill(count);
                        }
                    }
                }
                for (hit, count) in ran.iter_mut().zip(counts) {
                    *hit |= count > 0;
                }
            }
        }
        require(
            seen,
            "raw V8 coverage did not observe an unchanged original source",
        )?;
        let (mut line, mut code, mut hit, mut offset) = (1usize, false, false, 0usize);
        let mut code_lines = Vec::new();
        for character in text.chars() {
            if character == '\n' {
                if code {
                    code_lines.push((line, hit));
                }
                line += 1;
                code = false;
                hit = false;
            } else if !character.is_whitespace() {
                code = true;
                hit |= ran.get(offset).copied().unwrap_or(false);
            }
            offset += character.len_utf16();
        }
        if code {
            code_lines.push((line, hit));
        }
        let file_reached = code_lines.iter().filter(|(_, hit)| *hit).count();
        require(
            !code_lines.is_empty() && file_reached <= code_lines.len(),
            "invalid original coverage line totals",
        )?;
        let mut missed: Vec<(usize, usize)> = Vec::new();
        for (line, _) in code_lines.iter().filter(|(_, hit)| !hit) {
            match missed.last_mut() {
                Some((_, end)) if *end + 1 == *line => *end = *line,
                _ => missed.push((*line, *line)),
            }
        }
        let missed = missed
            .iter()
            .map(|(start, end)| {
                if start == end {
                    start.to_string()
                } else {
                    format!("{start}-{end}")
                }
            })
            .collect::<Vec<_>>()
            .join(", ");
        total += code_lines.len();
        reached += file_reached;
        files.push(
            json!({"file":name,"lines":code_lines.len(),"reached":file_reached,"missed":missed}),
        );
    }
    require(
        total > 0 && reached <= total,
        "invalid total original coverage",
    )?;
    Ok(json!({"lines":total,"reached":reached,"files":files}))
}

fn regular(path: &Path) -> Result<Vec<u8>> {
    let metadata =
        fs::symlink_metadata(path).map_err(|error| format!("{}: {error}", path.display()))?;
    require(
        metadata.is_file() && !metadata.file_type().is_symlink(),
        "coverage evidence requires an ordinary file",
    )?;
    require(
        path.is_absolute() && fs::canonicalize(path).map_err(|error| error.to_string())? == path,
        "coverage evidence path aliases another filesystem input",
    )?;
    files::read(path)
}

fn source_seals(workspace: &Path) -> Result<Value> {
    let mut files = BTreeMap::new();
    for (name, expected) in SOURCE_FILES {
        let path = workspace.join(REFERENCE).join(name);
        let bytes = regular(&path)?;
        require(
            crate::files::hash(&bytes) == *expected && crate::files::mode(&path)? == 0o644,
            "coverage original source bytes, hash or mode changed",
        )?;
        files.insert(
            *name,
            json!({"path":path,"bytes":bytes.len(),"sha256":expected,"mode":0o644}),
        );
    }
    let metadata = workspace.join(LINUX_PROOF).join("recorded-from.json");
    require(
        crate::files::hash(&regular(&metadata)?) == INITIAL_METADATA_SHA256,
        "initial Linux metadata changed before independent original coverage",
    )?;
    Ok(json!(files))
}

fn resolve(runner: &Runner, program: &str, workspace: &Path) -> Result<PathBuf> {
    let command = runner.command(program, &[], workspace)?;
    let paths = command
        .get_envs()
        .find(|(key, _)| *key == std::ffi::OsStr::new("PATH"))
        .and_then(|(_, value)| value)
        .ok_or("pinned command PATH missing")?;
    for directory in std::env::split_paths(paths) {
        let path = directory.join(program);
        if path.is_file() {
            return fs::canonicalize(path).map_err(|error| error.to_string());
        }
    }
    Err(format!("pinned {program} program is unavailable"))
}

fn pinned_command(
    runner: &Runner,
    program: &Path,
    args: &[String],
    node: &Path,
    workspace: &Path,
) -> Result<Command> {
    let mut command = runner.command(&files::p(program)?, args, workspace)?;
    let prior = command
        .get_envs()
        .find(|(key, _)| *key == std::ffi::OsStr::new("PATH"))
        .and_then(|(_, value)| value)
        .map(|value| value.to_owned())
        .ok_or("pinned PATH missing")?;
    let mut paths = vec![
        node.parent()
            .ok_or("pinned Node parent missing")?
            .to_path_buf(),
    ];
    paths.extend(std::env::split_paths(&prior));
    command.env(
        "PATH",
        std::env::join_paths(paths).map_err(|error| error.to_string())?,
    );
    Ok(command)
}

struct ExecutedCoverage {
    workspace: PathBuf,
    output: PathBuf,
    sidecar: PathBuf,
    sha256: String,
    value: Value,
    events: Vec<(usize, Value)>,
}

fn capture(workspace: &Path, runner: &mut Runner, label: &str) -> Result<ExecutedCoverage> {
    require(
        std::env::consts::OS == "linux"
            && std::env::consts::ARCH == "x86_64"
            && workspace == Path::new(crate::ORIGINAL_WORKSPACE),
        "original coverage requires the exclusive actual Linux canonical view",
    )?;
    let root = files::reserve(&runner.out.join(label))?;
    let prepared = proofs::plan(workspace)?;
    require(
        prepared.selection.proof == LINUX_PROOF,
        "coverage capture selected another host profile",
    )?;
    let source_before = source_seals(workspace)?;
    let guarded_before = stage::guarded(workspace)?;
    files::json(&root.join("proof-inputs-before.json"), &json!(prepared))?;
    let corpus = regular(&workspace.join(&prepared.selection.case_path))?;
    let inputs = sealed_inputs(&corpus)?;
    let inputs_path = root.join("ordered-inputs.jsonl");
    files::create(&inputs_path, &inputs)?;
    let manifest_bytes = regular(&workspace.join(LINUX_PROOF).join("rust-anything.json"))?;
    require(
        files::hash(&manifest_bytes) == MANIFEST_SHA256,
        "original Linux recorder manifest seal changed",
    )?;
    let manifest: Value =
        serde_json::from_slice(&manifest_bytes).map_err(|error| error.to_string())?;
    require(
        manifest["root"] == json!(workspace.join(REFERENCE))
            && manifest["unit"] == "api-switch.js"
            && manifest["exports"]
                .as_array()
                .is_some_and(|exports| exports.len() == 1 && exports[0]["name"] == "switchAi")
            && manifest["classes"].as_array().is_some_and(Vec::is_empty),
        "coverage recorder manifest does not select the unchanged original export/root",
    )?;
    let initial: Value = serde_json::from_slice(&regular(
        &workspace.join(LINUX_PROOF).join("recorded-from.json"),
    )?)
    .map_err(|error| error.to_string())?;
    let node = resolve(runner, "node", workspace)?;
    let tool = resolve(runner, "rust-anything", workspace)?;
    let node_before = files::hash(&regular(&node)?);
    let tool_before = files::hash(&regular(&tool)?);
    files::json(
        &root.join("tool-identities-before.json"),
        &json!({
        "node":{"path":node,"required_version":"22.23.5","sha256":node_before},
        "recorder":{"path":tool,"required_version":"5.0.2","sha256":tool_before},
        "original_source_seals":source_before,"frozen_cases_sha256":proofs::LINUX_CASES_SHA256,
        "manifest_sha256":MANIFEST_SHA256,"initial_metadata_sha256":INITIAL_METADATA_SHA256}),
    )?;
    let version_start = runner.events.len();
    let version = pinned_command(runner, &node, &["--version".into()], &node, workspace)?;
    let version = runner.run_command("coverage pinned actual Node 22.23.5", version)?;
    require(
        version.stdout.utf8.as_deref().map(str::trim) == Some("v22.23.5"),
        "coverage Node pin differs",
    )?;
    let version = pinned_command(runner, &tool, &["--version".into()], &node, workspace)?;
    let version = runner.run_command("coverage pinned actual Rust recorder 5.0.2", version)?;
    require(
        version.stdout.utf8.as_deref().map(str::trim) == Some("rust-anything 5.0.2"),
        "coverage recorder pin differs",
    )?;
    let version_processes = runner.events[version_start..].to_vec();
    let archives = files::reserve(&root.join("archives"))?;
    let captures = files::reserve(&root.join("captures"))?;
    let mut results = Vec::new();
    let mut successful_events = Vec::new();
    for number in 1..=2 {
        let directory = files::reserve(&captures.join(format!("run-{number}")))?;
        files::create(&directory.join("rust-anything.json"), &manifest_bytes)?;
        require(
            !directory.join("cases.jsonl").exists()
                && !directory.join("recorded-from.json").exists(),
            "fresh original capture already contains recorded outputs",
        )?;
        let args = recorder_arguments(&directory, &inputs_path)?;
        let mut command = pinned_command(runner, &tool, &args, &node, workspace)?;
        let event_index = runner.events.len();
        let observed = runner.observe(
            &format!("independent unchanged Linux original coverage run {number}"),
            &mut command,
        );
        let validation = (|| -> Result<Value> {
            let observed = observed.as_ref().map_err(Clone::clone)?;
            require(
                observed.exit_code == Some(0) && !observed.timed_out,
                "original coverage recorder did not complete successfully",
            )?;
            let captured = regular(&directory.join("cases.jsonl"))?;
            let comparison = compare_capture(&corpus, &captured)?;
            files::json(&root.join(format!("comparison-{number}.json")), &comparison)?;
            crate::diagnostics::emit(
                crate::diagnostics::Kind::CoverageComparison,
                &root.join(format!("comparison-{number}.json")),
            );
            let metadata_bytes = regular(&directory.join("recorded-from.json"))?;
            let metadata: Value =
                serde_json::from_slice(&metadata_bytes).map_err(|error| error.to_string())?;
            let timeouts_path = directory.join(WORK_DIR).join(TIMED_OUT);
            let timeouts_bytes = regular(&timeouts_path)?;
            let file_report = recorder_file_report(&captured, &metadata, &timeouts_bytes)?;
            let raw_dir = directory.join(WORK_DIR).join(COVERAGE_DIR);
            require(
                fs::symlink_metadata(&raw_dir)
                    .is_ok_and(|metadata| metadata.is_dir() && !metadata.file_type().is_symlink()),
                "raw V8 coverage is missing or aliased",
            )?;
            let mut raw_paths = fs::read_dir(&raw_dir)
                .map_err(|error| error.to_string())?
                .map(|entry| {
                    entry
                        .map(|entry| entry.path())
                        .map_err(|error| error.to_string())
                })
                .collect::<Result<Vec<_>>>()?;
            raw_paths.sort();
            let mut raw = Vec::new();
            let mut raw_hashes = Vec::new();
            for path in raw_paths {
                require(
                    path.extension()
                        .is_some_and(|extension| extension == "json"),
                    "unexpected raw V8 report input",
                )?;
                let bytes = regular(&path)?;
                raw.push(serde_json::from_slice(&bytes).map_err(|error| error.to_string())?);
                raw_hashes.push(json!({"path":path,"bytes":bytes.len(),"sha256":files::hash(&bytes),"mode":files::mode(&path)?}));
            }
            let mut sources = BTreeMap::new();
            for (name, _) in SOURCE_FILES {
                let path = fs::canonicalize(workspace.join(REFERENCE).join(name))
                    .map_err(|error| error.to_string())?;
                sources.insert(
                    (*name).to_owned(),
                    (
                        format!("file://{}", files::p(&path)?),
                        String::from_utf8(regular(&path)?).map_err(|error| error.to_string())?,
                    ),
                );
            }
            let measured = measure(&sources, &raw)?;
            require(
                metadata["unit"] == "api-switch.js"
                    && metadata["files"] == initial["files"]
                    && metadata["fingerprint"] == initial["fingerprint"]
                    && metadata["cases"] == 27
                    && metadata["cases_hash"] == initial["cases_hash"],
                "fresh original source/case fingerprint differs from the frozen Linux metadata",
            )?;
            require(
                metadata["coverage"] == measured && file_report["coverage"] == measured,
                "independently measured V8 coverage differs from recorder files or fresh metadata",
            )?;
            validate_inputs(&corpus, &regular(&inputs_path)?)?;
            require(
                comparison["passed"] == true,
                "fresh original case bytes or result channels differ from the frozen Linux corpus",
            )?;
            Ok(
                json!({"recorder_file_report":file_report,"comparison":comparison,"coverage":measured,
                "cases_path":directory.join("cases.jsonl"),"cases_sha256":files::hash(&captured),
                "cases_mode":files::mode(&directory.join("cases.jsonl"))?,
                "metadata_path":directory.join("recorded-from.json"),"metadata":metadata,
                "metadata_sha256":files::hash(&metadata_bytes),
                "metadata_mode":files::mode(&directory.join("recorded-from.json"))?,
                "timeouts_path":timeouts_path,"timeouts_sha256":files::hash(&timeouts_bytes),
                "timeouts_mode":files::mode(&timeouts_path)?,
                "manifest_path":directory.join("rust-anything.json"),"manifest_sha256":MANIFEST_SHA256,
                "raw_v8_directory":raw_dir,"raw_v8_reports":raw_hashes}),
            )
        })();
        if validation.is_ok() {
            successful_events.push((
                event_index,
                runner
                    .events
                    .get(event_index)
                    .ok_or("coverage process event missing")?
                    .clone(),
            ));
        }
        let archive = files::archive(
            &directory,
            &archives.join(format!("original-run-{number}.tar.gz")),
        );
        let guarded_after = stage::guarded(workspace);
        let sources_after = source_seals(workspace);
        let plan_after = proofs::plan(workspace);
        let unchanged = guarded_after
            .as_ref()
            .is_ok_and(|after| *after == guarded_before)
            && sources_after
                .as_ref()
                .is_ok_and(|after| *after == source_before)
            && plan_after.as_ref().is_ok_and(|after| *after == prepared);
        let process = runner.events.get(event_index);
        let process_sha256 = process
            .map(serde_json::to_vec)
            .transpose()
            .map_err(|error| error.to_string())?
            .map(|bytes| files::hash(&bytes));
        let report = json!({"number":number,"command":{"program":tool,"argv":args,"node":node},
            "process":process,"process_sha256":process_sha256,
            "event_index":event_index,"validation":validation.as_ref().ok(),"error":validation.as_ref().err(),
            "process_error":observed.as_ref().err(),"archive":archive.as_ref().ok(),"archive_error":archive.as_ref().err(),
            "proof_inputs_after":plan_after.as_ref().ok(),"proof_inputs_error":plan_after.as_ref().err(),
            "source_guard_error":guarded_after.as_ref().err(),"sources_after":sources_after.as_ref().ok(),
            "source_error":sources_after.as_ref().err(),"inputs_unchanged":unchanged,
            "passed":validation.is_ok() && archive.is_ok() && unchanged});
        files::json(&root.join(format!("capture-{number}.json")), &report)?;
        crate::diagnostics::emit_owned(
            crate::diagnostics::Kind::CoverageCapture,
            &root.join(format!("capture-{number}.json")),
            &runner.out,
        );
        results.push(report);
        if !unchanged {
            break;
        }
    }
    let programs_unchanged = files::hash(&regular(&node)?) == node_before
        && files::hash(&regular(&tool)?) == tool_before;
    let passed = results.len() == 2
        && results.iter().all(|result| result["passed"] == true)
        && results[0]["validation"]["coverage"] == results[1]["validation"]["coverage"]
        && results[0]["validation"]["cases_sha256"] == results[1]["validation"]["cases_sha256"]
        && results[0]["validation"]["metadata_sha256"]
            == results[1]["validation"]["metadata_sha256"]
        && programs_unchanged;
    let report = json!({"schema":"krds/executed-original-linux-coverage@1","passed":passed,
        "host":"linux","arch":"x86_64","execution_view":workspace,"runner_output":runner.out,
        "origin_sha256":proofs::ORIGIN_SHA256,"inventory_sha256":proofs::INVENTORY_SHA256,
        "original_slots":proofs::UNITS,"original_cases":proofs::CASES,
        "cases_sha256":proofs::LINUX_CASES_SHA256,"case_count":27,"error_cases":1,
        "initial_metadata_sha256":INITIAL_METADATA_SHA256,"source_seals":source_before,
        "inputs_path":inputs_path,"inputs_sha256":files::hash(&inputs),"inputs_mode":files::mode(&inputs_path)?,
        "manifest_sha256":files::hash(&manifest_bytes),
        "node":{"path":node,"version":"22.23.5","sha256":node_before},
        "recorder":{"path":tool,"version":"5.0.2","sha256":tool_before},
        "version_processes":version_processes,
        "programs_unchanged":programs_unchanged,"captures":results,
        "coverage":results.first().and_then(|result| result["validation"].get("coverage")),
        "original_metadata_cases_and_assertions_replaced":false,"gate_qualification":false});
    files::json(&root.join("capture-report.json"), &report)?;
    crate::diagnostics::emit_owned(
        crate::diagnostics::Kind::CoverageSummary,
        &root.join("capture-report.json"),
        &runner.out,
    );
    require(
        passed,
        "independent original Linux coverage did not qualify; all captures, streams and first failures retained",
    )?;
    let sidecar = root.join("coverage-sidecar.json");
    files::json(&sidecar, &report)?;
    let sha256 = files::hash(&regular(&sidecar)?);
    Ok(ExecutedCoverage {
        workspace: workspace.to_path_buf(),
        output: runner.out.clone(),
        sidecar,
        sha256,
        value: report,
        events: successful_events,
    })
}

impl ExecutedCoverage {
    fn validate(&self, workspace: &Path, runner: &Runner) -> Result<()> {
        require(
            self.workspace == workspace
                && self.output == runner.out
                && self.sidecar.starts_with(&runner.out)
                && self.events.len() == 2
                && self
                    .events
                    .iter()
                    .map(|(index, _)| index)
                    .collect::<BTreeSet<_>>()
                    .len()
                    == 2,
            "coverage sidecar is stale, unexecuted or from another source view/run",
        )?;
        require(
            files::hash(&regular(&self.sidecar)?) == self.sha256,
            "executed coverage sidecar bytes changed",
        )?;
        let consumed: Value =
            serde_json::from_slice(&regular(&self.sidecar)?).map_err(|error| error.to_string())?;
        require(
            consumed == self.value
                && self.value["passed"] == true
                && self.value["schema"] == "krds/executed-original-linux-coverage@1"
                && self.value["host"] == "linux"
                && self.value["arch"] == "x86_64"
                && self.value["execution_view"] == json!(workspace)
                && self.value["runner_output"] == json!(runner.out)
                && self.value["origin_sha256"] == proofs::ORIGIN_SHA256
                && self.value["inventory_sha256"] == proofs::INVENTORY_SHA256
                && self.value["cases_sha256"] == proofs::LINUX_CASES_SHA256
                && self.value["original_slots"] == proofs::UNITS
                && self.value["original_cases"] == proofs::CASES
                && self.value["case_count"] == 27
                && self.value["error_cases"] == 1
                && self.value["initial_metadata_sha256"] == INITIAL_METADATA_SHA256
                && self.value["manifest_sha256"] == MANIFEST_SHA256
                && self.value["programs_unchanged"] == true,
            "coverage sidecar omitted or altered its execution/profile/custody identity",
        )?;
        require(
            source_seals(workspace)? == self.value["source_seals"],
            "executed coverage source custody changed",
        )?;
        require(
            files::hash(&regular(&workspace.join(LINUX_PROOF).join("cases.jsonl"))?)
                == proofs::LINUX_CASES_SHA256,
            "executed coverage consumed corpus changed",
        )?;
        require(
            files::hash(&regular(
                &workspace.join(LINUX_PROOF).join("rust-anything.json"),
            )?) == MANIFEST_SHA256,
            "executed original recorder manifest changed",
        )?;
        for (name, version) in [("node", "22.23.5"), ("recorder", "5.0.2")] {
            let identity = &self.value[name];
            let path = Path::new(
                identity["path"]
                    .as_str()
                    .ok_or("executed tool path missing")?,
            );
            require(
                identity["version"] == version
                    && files::hash(&regular(path)?) == identity["sha256"],
                "executed coverage tool or Node identity changed",
            )?;
        }
        let inputs_path = self.value["inputs_path"]
            .as_str()
            .ok_or("executed coverage input path missing")?;
        require(
            files::hash(&regular(Path::new(inputs_path))?) == self.value["inputs_sha256"]
                && json!(files::mode(Path::new(inputs_path))?) == self.value["inputs_mode"],
            "executed ordered input bytes changed",
        )?;
        let captures = self.value["captures"]
            .as_array()
            .ok_or("executed captures missing")?;
        require(
            captures.len() == 2 && captures.iter().all(|capture| capture["passed"] == true),
            "coverage sidecar omitted or failed an original repetition",
        )?;
        for capture in captures {
            let validation = &capture["validation"];
            for (path_field, hash_field, mode_field) in [
                ("cases_path", "cases_sha256", "cases_mode"),
                ("metadata_path", "metadata_sha256", "metadata_mode"),
                ("timeouts_path", "timeouts_sha256", "timeouts_mode"),
            ] {
                let path = validation[path_field]
                    .as_str()
                    .ok_or("executed capture path missing")?;
                require(
                    files::hash(&regular(Path::new(path))?) == validation[hash_field]
                        && json!(files::mode(Path::new(path))?) == validation[mode_field],
                    "executed fresh case or metadata bytes/modes changed",
                )?;
            }
            let manifest_path = Path::new(
                validation["manifest_path"]
                    .as_str()
                    .ok_or("executed capture manifest missing")?,
            );
            require(
                files::hash(&regular(manifest_path)?) == MANIFEST_SHA256,
                "executed capture manifest changed",
            )?;
            let raw_reports = validation["raw_v8_reports"]
                .as_array()
                .ok_or("executed raw V8 reports missing")?;
            let raw_directory = Path::new(
                validation["raw_v8_directory"]
                    .as_str()
                    .ok_or("executed raw V8 directory missing")?,
            );
            require(
                fs::symlink_metadata(raw_directory)
                    .is_ok_and(|metadata| metadata.is_dir() && !metadata.file_type().is_symlink()),
                "executed raw V8 directory is missing or aliased",
            )?;
            let actual_paths = fs::read_dir(raw_directory)
                .map_err(|error| error.to_string())?
                .map(|entry| {
                    entry
                        .map(|entry| entry.path())
                        .map_err(|error| error.to_string())
                })
                .collect::<Result<BTreeSet<_>>>()?;
            let expected_paths = raw_reports
                .iter()
                .map(|raw| {
                    raw["path"]
                        .as_str()
                        .map(PathBuf::from)
                        .ok_or_else(|| "raw V8 evidence path missing".to_owned())
                })
                .collect::<Result<BTreeSet<_>>>()?;
            require(
                !expected_paths.is_empty()
                    && expected_paths.len() == raw_reports.len()
                    && actual_paths == expected_paths,
                "executed raw V8 inventory is missing, duplicated or changed",
            )?;
            for raw in raw_reports {
                let path = Path::new(raw["path"].as_str().ok_or("raw V8 evidence path missing")?);
                require(
                    files::hash(&regular(path)?) == raw["sha256"]
                        && files::mode(path)?
                            == raw["mode"].as_u64().ok_or("raw V8 evidence mode missing")? as u32,
                    "executed raw V8 bytes or modes changed",
                )?;
            }
        }
        for (index, expected) in &self.events {
            let event = runner
                .events
                .get(*index)
                .ok_or("executed coverage command is absent from this run")?;
            require(
                event == expected && event["exit_code"] == 0 && event["timed_out"] == false,
                "coverage sidecar command did not execute successfully in this run",
            )?;
            let capture = captures
                .iter()
                .find(|capture| capture["event_index"] == *index)
                .ok_or("coverage sidecar did not bind an executed original process")?;
            require(
                capture["process"] == *event
                    && capture["process_sha256"]
                        == files::hash(
                            &serde_json::to_vec(event).map_err(|error| error.to_string())?,
                        ),
                "coverage sidecar changed its original process identity or command/stream hashes",
            )?;
            let directory = Path::new(validation_capture_path(capture)?)
                .parent()
                .ok_or("executed capture directory missing")?;
            require(
                event["program"] == self.value["recorder"]["path"]
                    && event["args"]
                        == json!(recorder_arguments(directory, Path::new(inputs_path))?),
                "executed original recorder command differs from the pinned count-zero CLI contract",
            )?;
            for name in ["stdout", "stderr"] {
                let path = event[name]["path"]
                    .as_str()
                    .ok_or("coverage process stream path missing")?;
                require(
                    files::hash(&regular(Path::new(path))?) == event[name]["sha256"],
                    "executed coverage process stream changed",
                )?;
            }
        }
        Ok(())
    }
}

fn validation_capture_path(capture: &Value) -> Result<&str> {
    capture["validation"]["cases_path"]
        .as_str()
        .ok_or_else(|| "executed case path missing".into())
}

pub fn qualify(
    workspace: &Path,
    slot: &proofs::Slot,
    raw: &Value,
    runner: &mut Runner,
    label: &str,
) -> Result<Value> {
    let missing = raw_gate_policy(raw, slot)?;
    let evidence = capture(workspace, runner, label)?;
    evidence.validate(workspace, runner)?;
    let binding = json!({"path":evidence.sidecar,"sha256":evidence.sha256,
        "same_run_original_processes":2,"cases_sha256":proofs::LINUX_CASES_SHA256,
        "origin_sha256":proofs::ORIGIN_SHA256,"inventory_sha256":proofs::INVENTORY_SHA256,
        "initial_metadata_sha256":INITIAL_METADATA_SHA256,"manifest_sha256":MANIFEST_SHA256,
        "node":evidence.value["node"],"recorder":evidence.value["recorder"],
        "version_processes":evidence.value["version_processes"],
        "sources":evidence.value["source_seals"],"inputs_sha256":evidence.value["inputs_sha256"],
        "captures":evidence.value["captures"],"coverage":evidence.value["coverage"]});
    let mut composite = raw.clone();
    if missing {
        composite["checks"].as_array_mut().ok_or("raw gate checks missing")?.push(json!({
            "name":"coverage","passed":true,
            "detail":format!("separate same-run unchanged Linux original coverage: {} of {} lines; sidecar {} SHA-256 {}",
                evidence.value["coverage"]["reached"],evidence.value["coverage"]["lines"],
                evidence.sidecar.display(),evidence.sha256),"evidence":binding}));
    }
    composite["independent_original_coverage"] = binding;
    proofs::validate_gate(&composite, slot.cases)?;
    files::json(
        &runner.out.join(label).join("composite-gate.json"),
        &json!({
        "schema":"krds/composite-linux-proof-gate@1","passed":true,"raw_gate":raw,
        "composite_gate":composite,"original_metadata_unchanged":true}),
    )?;
    Ok(composite)
}

pub fn run(source: &Path, view: &Path, runner: &mut Runner) -> Result<Value> {
    app::validate_view(source, view)?;
    require(
        std::env::consts::OS == "linux" && std::env::consts::ARCH == "x86_64",
        "independent original coverage requires actual Linux x86-64",
    )?;
    let workspace = stage::prepare(source, runner, Some(view))?;
    let captured = capture(&workspace.root, runner, "original-linux-coverage");
    let retained = workspace.retain();
    let report = json!({"schema":"krds/original-linux-coverage-diagnostic@1",
        "passed":captured.is_ok() && retained.is_ok(),"qualification":false,"gate_processes_started":0,
        "sidecar":captured.as_ref().ok().map(|captured| json!({"path":captured.sidecar,"sha256":captured.sha256})),
        "error":captured.as_ref().err(),"retained_view":retained.as_ref().ok(),"retention_error":retained.as_ref().err(),
        "original_metadata_replaced":false,"both_complete_host_matrices_and_app_lift_remain_required":true});
    files::json(&runner.out.join("original-coverage.json"), &report)?;
    crate::diagnostics::emit(
        crate::diagnostics::Kind::Validation,
        &runner.out.join("original-coverage.json"),
    );
    captured?;
    retained?;
    Ok(report)
}

#[cfg(test)]
mod receipt_controls {
    use super::*;

    // This is a private file/journal integrity model. It never invokes an
    // original, creates the canonical view or obtains a qualification token.
    fn model() -> (tempfile::TempDir, ExecutedCoverage, Runner) {
        let temp = tempfile::tempdir().unwrap();
        let base = fs::canonicalize(temp.path()).unwrap();
        let workspace = files::reserve(&base.join("private-source-model")).unwrap();
        for (name, bytes) in [
            (
                "api-switch.js",
                include_bytes!("../../native-support/reference/api-switch.js").as_slice(),
            ),
            (
                "common.js",
                include_bytes!("../../native-support/reference/common.js").as_slice(),
            ),
        ] {
            files::create(&workspace.join(REFERENCE).join(name), bytes).unwrap();
        }
        let corpus = include_bytes!("../../native-support/proof/switch-linux-rs/cases.jsonl");
        let metadata =
            include_bytes!("../../native-support/proof/switch-linux-rs/recorded-from.json");
        let manifest =
            include_bytes!("../../native-support/proof/switch-linux-rs/rust-anything.json");
        for (name, bytes) in [
            ("cases.jsonl", corpus.as_slice()),
            ("recorded-from.json", metadata.as_slice()),
            ("rust-anything.json", manifest.as_slice()),
        ] {
            files::create(&workspace.join(LINUX_PROOF).join(name), bytes).unwrap();
        }
        let mut runner = Runner::new(&base.join("private-output-model"), None).unwrap();
        let root = files::reserve(&runner.out.join("receipt-model")).unwrap();
        let inputs = root.join("ordered-inputs.jsonl");
        files::create(&inputs, &sealed_inputs(corpus).unwrap()).unwrap();
        let tool = root.join("tool-identity-marker");
        files::create(
            &tool,
            b"private receipt model, never an executed original\n",
        )
        .unwrap();
        let mut captures = Vec::new();
        for index in 0..2 {
            let directory = files::reserve(&root.join(format!("capture-model-{index}"))).unwrap();
            for (name, bytes) in [
                ("cases.jsonl", corpus.as_slice()),
                ("recorded-from.json", metadata.as_slice()),
                ("rust-anything.json", manifest.as_slice()),
            ] {
                files::create(&directory.join(name), bytes).unwrap();
            }
            let raw_directory =
                files::reserve(&directory.join(WORK_DIR).join(COVERAGE_DIR)).unwrap();
            let raw = raw_directory.join("private-model.json");
            files::create(&raw, b"{\"private_integrity_model_only\":true}\n").unwrap();
            let timeouts = directory.join(WORK_DIR).join(TIMED_OUT);
            files::create(&timeouts, b"[]").unwrap();
            let stdout = root.join(format!("model-{index}.stdout"));
            let stderr = root.join(format!("model-{index}.stderr"));
            files::create(&stdout, b"private journal control\n").unwrap();
            files::create(&stderr, b"").unwrap();
            let event = json!({"name":"private original-process receipt model only","exit_code":0,"timed_out":false,
                "program":tool,"args":recorder_arguments(&directory, &inputs).unwrap(),
                "stdout":{"path":stdout,"sha256":files::hash(&files::read(&stdout).unwrap())},
                "stderr":{"path":stderr,"sha256":files::hash(b"")}});
            captures.push(json!({"passed":true,"event_index":index,"process":event,
                "process_sha256":files::hash(&serde_json::to_vec(&event).unwrap()),"validation":{
                    "cases_path":directory.join("cases.jsonl"),"cases_sha256":files::hash(corpus),"cases_mode":files::mode(&directory.join("cases.jsonl")).unwrap(),
                    "metadata_path":directory.join("recorded-from.json"),"metadata_sha256":files::hash(metadata),"metadata_mode":files::mode(&directory.join("recorded-from.json")).unwrap(),
                    "timeouts_path":timeouts,"timeouts_sha256":files::hash(b"[]"),"timeouts_mode":files::mode(&timeouts).unwrap(),
                    "manifest_path":directory.join("rust-anything.json"),"raw_v8_directory":raw_directory,
                    "raw_v8_reports":[{"path":raw,"sha256":files::hash(&files::read(&raw).unwrap()),"mode":files::mode(&raw).unwrap()}]
                }}));
            runner.events.push(event);
        }
        let value = json!({"schema":"krds/executed-original-linux-coverage@1","passed":true,
            "host":"linux","arch":"x86_64","execution_view":workspace,"runner_output":runner.out,
            "origin_sha256":proofs::ORIGIN_SHA256,"inventory_sha256":proofs::INVENTORY_SHA256,
            "original_slots":proofs::UNITS,"original_cases":proofs::CASES,
            "cases_sha256":proofs::LINUX_CASES_SHA256,"case_count":27,"error_cases":1,
            "initial_metadata_sha256":INITIAL_METADATA_SHA256,"manifest_sha256":MANIFEST_SHA256,
            "source_seals":source_seals(&workspace).unwrap(),"programs_unchanged":true,
            "node":{"path":tool,"version":"22.23.5","sha256":files::hash(&files::read(&tool).unwrap())},
            "recorder":{"path":tool,"version":"5.0.2","sha256":files::hash(&files::read(&tool).unwrap())},
            "inputs_path":inputs,"inputs_sha256":files::hash(&files::read(&inputs).unwrap()),"inputs_mode":files::mode(&inputs).unwrap(),
            "captures":captures});
        let sidecar = root.join("coverage-sidecar.json");
        files::json(&sidecar, &value).unwrap();
        let sha256 = files::hash(&files::read(&sidecar).unwrap());
        let events = runner.events.iter().cloned().enumerate().collect();
        let model = ExecutedCoverage {
            workspace,
            output: runner.out.clone(),
            sidecar,
            sha256,
            value,
            events,
        };
        (temp, model, runner)
    }

    #[test]
    fn private_receipt_controls_reject_stale_partial_altered_or_unexecuted_coverage() {
        for kind in [
            "stale",
            "unexecuted",
            "partial",
            "other_host",
            "wrong_case",
            "sidecar",
            "source",
            "tool",
            "inputs",
            "cases",
            "metadata",
            "raw",
            "extra_raw",
            "stream",
            "command",
        ] {
            let (_temp, mut evidence, mut runner) = model();
            evidence.validate(&evidence.workspace, &runner).unwrap();
            match kind {
                "stale" => evidence.output = runner.out.join("other-run"),
                "unexecuted" => runner.events.clear(),
                "partial" | "other_host" | "wrong_case" => {
                    match kind {
                        "partial" => {
                            evidence.value["captures"].as_array_mut().unwrap().pop();
                        }
                        "other_host" => evidence.value["host"] = json!("macos"),
                        _ => evidence.value["cases_sha256"] = json!("0".repeat(64)),
                    }
                    fs::write(
                        &evidence.sidecar,
                        serde_json::to_vec(&evidence.value).unwrap(),
                    )
                    .unwrap();
                    evidence.sha256 = files::hash(&files::read(&evidence.sidecar).unwrap());
                }
                "sidecar" => fs::write(&evidence.sidecar, b"changed receipt bytes\n").unwrap(),
                "source" => fs::write(
                    evidence.workspace.join(REFERENCE).join("common.js"),
                    b"changed original model\n",
                )
                .unwrap(),
                "tool" => fs::write(
                    evidence.value["node"]["path"].as_str().unwrap(),
                    b"changed tool marker\n",
                )
                .unwrap(),
                "inputs" => fs::write(
                    evidence.value["inputs_path"].as_str().unwrap(),
                    b"changed table\n",
                )
                .unwrap(),
                "cases" | "metadata" | "raw" => {
                    let validation = &evidence.value["captures"][0]["validation"];
                    let path = match kind {
                        "cases" => validation["cases_path"].as_str().unwrap(),
                        "metadata" => validation["metadata_path"].as_str().unwrap(),
                        _ => validation["raw_v8_reports"][0]["path"].as_str().unwrap(),
                    };
                    fs::write(path, b"changed retained file\n").unwrap();
                }
                "extra_raw" => files::create(
                    &PathBuf::from(
                        evidence.value["captures"][0]["validation"]["raw_v8_directory"]
                            .as_str()
                            .unwrap(),
                    )
                    .join("extra.json"),
                    b"{}\n",
                )
                .unwrap(),
                "stream" => fs::write(
                    runner.events[0]["stdout"]["path"].as_str().unwrap(),
                    b"changed stream\n",
                )
                .unwrap(),
                _ => runner.events[0]["args"] = json!(["changed command"]),
            }
            assert!(
                evidence.validate(&evidence.workspace, &runner).is_err(),
                "accepted {kind}"
            );
            assert_ne!(evidence.workspace, Path::new(crate::ORIGINAL_WORKSPACE));
        }
    }
}
