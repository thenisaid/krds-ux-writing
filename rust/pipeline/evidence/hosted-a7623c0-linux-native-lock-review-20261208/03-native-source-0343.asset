//! Bounded job-log views of already retained validation reports.
//! These observations never participate in a qualification decision.

use crate::{files, proofs};
use base64::Engine;
use serde_json::{Value, json};
use std::{io, io::Write, path::Path};

pub const MAX_LINE_BYTES: usize = 32 * 1024;

#[derive(Clone, Copy)]
pub enum Kind {
    ProofSlot,
    CoverageCapture,
    CoverageSummary,
    LiftTool,
    BehaviorDiff,
    CoverageComparison,
    NativePrerequisite,
    Validation,
}

fn fields(report: &Value, names: &[&str]) -> Value {
    let mut selected = serde_json::Map::new();
    for name in names {
        if let Some(value) = report.get(*name) {
            selected.insert((*name).into(), value.clone());
        }
    }
    Value::Object(selected)
}

fn behavior(gate: &Value) -> Vec<Value> {
    gate["checks"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|check| check["name"] == "behavior")
        .cloned()
        .collect()
}

fn capture_summary(report: &Value) -> Value {
    let mut summary = fields(
        report,
        &[
            "number",
            "passed",
            "inputs_unchanged",
            "error",
            "process_error",
            "archive_error",
            "proof_inputs_error",
            "source_guard_error",
            "source_error",
        ],
    );
    if let Some(process) = report.get("process") {
        summary["process"] = fields(
            process,
            &[
                "name",
                "exit_code",
                "signal",
                "timed_out",
                "stdout",
                "stderr",
            ],
        );
    }
    if let Some(validation) = report.get("validation").filter(|value| !value.is_null()) {
        summary["validation"] = fields(
            validation,
            &["comparison", "coverage", "cases_sha256", "metadata_sha256"],
        );
    }
    summary
}

fn summary(kind: Kind, report: &Value) -> Value {
    match kind {
        Kind::ProofSlot => {
            let mut summary = fields(
                report,
                &[
                    "proof",
                    "original_slot",
                    "selected_slot",
                    "cases",
                    "cases_sha256",
                    "required_host",
                    "passed",
                    "inputs_unchanged",
                    "gate_error",
                    "process_error",
                    "input_error",
                    "guard_error",
                    "changed_proof_inputs",
                    "changed_guarded_inputs",
                    "gate_diagnostics",
                ],
            );
            if let Some(gate) = report.get("gate").filter(|value| !value.is_null()) {
                summary["raw_gate_passed"] = gate["passed"].clone();
                summary["raw_behavior_checks"] = json!(behavior(gate));
                if summary.get("gate_diagnostics").is_none() {
                    summary["gate_diagnostics"] = proofs::gate_diagnostics(gate);
                }
            }
            if let Some(gate) = report
                .get("composite_validation_gate")
                .filter(|value| !value.is_null())
            {
                summary["composite_gate_passed"] = gate["passed"].clone();
                summary["composite_gate_diagnostics"] = proofs::gate_diagnostics(gate);
            }
            summary
        }
        Kind::CoverageCapture => capture_summary(report),
        Kind::CoverageSummary => {
            let mut summary = fields(
                report,
                &[
                    "schema",
                    "passed",
                    "programs_unchanged",
                    "case_count",
                    "error_cases",
                    "cases_sha256",
                    "initial_metadata_sha256",
                    "coverage",
                    "gate_qualification",
                ],
            );
            if let Some(captures) = report["captures"].as_array() {
                summary["captures"] =
                    json!(captures.iter().map(capture_summary).collect::<Vec<_>>());
            }
            summary
        }
        Kind::LiftTool => {
            let raw = report.get("report").unwrap_or(report);
            let mut summary = fields(
                raw,
                &[
                    "lifted", "passed", "complete", "error", "errors", "blockers", "blocked",
                    "units", "http", "binary",
                ],
            );
            for name in ["exit_code", "signal", "timed_out", "parse_error"] {
                if let Some(value) = report.get(name) {
                    summary[name] = value.clone();
                }
            }
            for name in ["stdout", "stderr"] {
                if let Some(value) = report.get(name) {
                    summary[name] = fields(value, &["path", "bytes", "sha256"]);
                }
            }
            summary
        }
        Kind::BehaviorDiff => {
            let raw = report.get("diff").unwrap_or(report);
            let mut summary = fields(
                raw,
                &[
                    "passed",
                    "total",
                    "failed",
                    "missing",
                    "accepted",
                    "stale_known",
                    "trend",
                    "groups",
                ],
            );
            if let Some(rows) = raw["mismatches"].as_array() {
                summary["reported_mismatches"] = json!(rows.len());
                summary["first_mismatches"] = json!(&rows[..rows.len().min(3)]);
            }
            for name in [
                "error",
                "parse_error",
                "process_error",
                "process",
                "inputs_unchanged",
                "changed_proof_inputs",
                "changed_guarded_inputs",
                "input_error",
                "guard_error",
            ] {
                if let Some(value) = report.get(name) {
                    summary[name] = value.clone();
                }
            }
            summary
        }
        Kind::CoverageComparison => {
            let mut summary = fields(
                report,
                &[
                    "passed",
                    "cases",
                    "returns",
                    "errors",
                    "raw_case_bytes_match",
                    "frozen_sha256",
                    "captured_sha256",
                ],
            );
            if let Some(rows) = report["rows"].as_array() {
                summary["failed_rows"] = json!(
                    rows.iter()
                        .filter(|row| row["fn_args_match"] != true
                            || row["exact_all_result_channels"] != true)
                        .collect::<Vec<_>>()
                );
            }
            summary
        }
        Kind::NativePrerequisite => fields(
            report,
            &[
                "phase",
                "required",
                "passed",
                "error",
                "build_error",
                "install_error",
                "command",
                "process",
                "source_guard_unchanged",
                "changed_sources",
                "source_guard_error",
                "produced",
                "installed",
                "before",
                "after",
            ],
        ),
        Kind::Validation => fields(
            report,
            &[
                "schema",
                "passed",
                "complete",
                "error",
                "errors",
                "unchanged",
                "source_unchanged",
                "records_assertions_locks_unchanged",
                "scheduled_units",
                "scheduled_cases",
                "executed_units",
                "matched_cases",
                "qualification",
                "retention_error",
            ],
        ),
    }
}

fn prefix(text: &str, maximum: usize) -> &str {
    let mut end = maximum.min(text.len());
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

/// Write one escaped JSON line, bound to the bytes of the full saved report.
/// A truncated view explicitly names its full byte count and hash; it never
/// changes the saved report or manufactures a check, count or error.
pub fn write(writer: &mut impl Write, kind: Kind, report_path: &Path) -> io::Result<()> {
    write_internal(writer, kind, report_path, None)
}

pub fn write_owned(
    writer: &mut impl Write,
    kind: Kind,
    report_path: &Path,
    owned_output: &Path,
) -> io::Result<()> {
    write_internal(writer, kind, report_path, Some(owned_output))
}

fn ordinary_owned(path: &Path, owned_output: &Path) -> Result<(), String> {
    let relative = path
        .strip_prefix(owned_output)
        .map_err(|_| "diagnostic input is outside the caller's owned output")?;
    if !files::safe_relative(relative)
        || std::fs::canonicalize(owned_output).map_err(|error| error.to_string())? != owned_output
    {
        return Err("diagnostic output or relative input path is aliased".into());
    }
    for parent in path.parent().into_iter().flat_map(Path::ancestors) {
        let metadata = std::fs::symlink_metadata(parent).map_err(|error| error.to_string())?;
        if !metadata.is_dir() || metadata.file_type().is_symlink() {
            return Err("diagnostic input parent is not an ordinary owned directory".into());
        }
        if parent == owned_output {
            break;
        }
    }
    let metadata = std::fs::symlink_metadata(path).map_err(|error| error.to_string())?;
    if !metadata.is_file() || metadata.file_type().is_symlink() {
        return Err("diagnostic input is not an ordinary retained file".into());
    }
    Ok(())
}

fn stderr_observation(anchor: &Value, owned_output: &Path) -> Value {
    let result = (|| -> Result<Value, String> {
        let path = Path::new(
            anchor["path"]
                .as_str()
                .ok_or("retained stderr path is missing")?,
        );
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or("retained stderr name is not UTF-8")?;
        let number = name
            .strip_suffix(".stderr")
            .ok_or("diagnostic stream is not numbered stderr")?;
        if path.parent() != Some(owned_output)
            || !(3..=6).contains(&number.len())
            || !number.bytes().all(|byte| byte.is_ascii_digit())
        {
            return Err("diagnostic stderr is outside the caller's owned numbered streams".into());
        }
        ordinary_owned(path, owned_output)?;
        let bytes = files::read(path)?;
        let consumed = files::hash(&bytes);
        if json!(bytes.len()) != anchor["bytes"] || json!(consumed) != anchor["sha256"] {
            return Err(format!(
                "retained stderr seal differs: expected {}, consumed {consumed}",
                anchor["sha256"]
            ));
        }
        let mut observed = json!({"path":path,"bytes":bytes.len(),"sha256":consumed});
        if let Ok(text) = std::str::from_utf8(&bytes) {
            let selected = prefix(text, 4096);
            observed["text_prefix"] = json!(selected);
            observed["truncated"] = json!(selected.len() != text.len());
        } else {
            observed["base64_prefix"] = json!(
                base64::engine::general_purpose::STANDARD.encode(&bytes[..bytes.len().min(4096)])
            );
            observed["truncated"] = json!(bytes.len() > 4096);
        }
        Ok(observed)
    })();
    match result {
        Ok(observed) => observed,
        Err(error) => json!({"error":error,"expected_anchor":anchor}),
    }
}

fn retained_stderr(summary: &mut Value, report: &Value, owned_output: &Path) {
    if report["process"]["stderr"].get("path").is_some() {
        summary["retained_stderr"] = stderr_observation(&report["process"]["stderr"], owned_output);
    }
    if let (Some(selected), Some(captures)) = (
        summary.get_mut("captures").and_then(Value::as_array_mut),
        report["captures"].as_array(),
    ) {
        for (selected, capture) in selected.iter_mut().zip(captures) {
            if capture["process"]["stderr"].get("path").is_some() {
                selected["retained_stderr"] =
                    stderr_observation(&capture["process"]["stderr"], owned_output);
            }
        }
    }
}

fn write_internal(
    writer: &mut impl Write,
    kind: Kind,
    report_path: &Path,
    owned_output: Option<&Path>,
) -> io::Result<()> {
    let raw = owned_output
        .map_or(Ok(()), |root| ordinary_owned(report_path, root))
        .and_then(|()| files::read(report_path));
    let consumed = raw.as_ref().map_err(Clone::clone).and_then(|bytes| {
        serde_json::from_slice::<Value>(bytes).map_err(|error| error.to_string())
    });
    let label = match kind {
        Kind::ProofSlot => "proof-slot",
        Kind::CoverageCapture => "original-coverage-capture",
        Kind::CoverageSummary => "original-coverage-summary",
        Kind::LiftTool => "pinned-app-lift",
        Kind::BehaviorDiff => "failed-behavior-diff",
        Kind::CoverageComparison => "original-coverage-comparison",
        Kind::NativePrerequisite => "native-owl-prerequisite",
        Kind::Validation => "validation-report",
    };
    let selected = consumed.as_ref().ok().map(|report| {
        let mut selected = summary(kind, report);
        if let Some(owned_output) = owned_output {
            retained_stderr(&mut selected, report, owned_output);
        }
        selected
    });
    let line = json!({
        "schema":"krds/pipeline-job-diagnostic@1","kind":label,
        "report_path":report_path.display().to_string(),
        "report_sha256":raw.as_ref().ok().map(|bytes| files::hash(bytes)),
        "report_read_error":raw.as_ref().err(),"report_parse_error":consumed.as_ref().err(),
        "summary":selected,
        "qualification_unchanged":true
    });
    write_line(writer, line, label)
}

fn write_line(writer: &mut impl Write, mut line: Value, label: &str) -> io::Result<()> {
    let full = line.to_string();
    let text = if full.len() < MAX_LINE_BYTES {
        full
    } else {
        // JSON escaping can expand one byte to six. Reserve space for the
        // envelope, and bound the entire line even for unusual report paths.
        line = json!({
            "schema":"krds/pipeline-job-diagnostic@1","kind":label,
            "truncated":true,"full_diagnostic_bytes":full.len(),
            "full_diagnostic_sha256":files::hash(full.as_bytes()),
            "prefix":prefix(&full, (MAX_LINE_BYTES - 1024) / 6),
            "qualification_unchanged":true
        });
        line.to_string()
    };
    writeln!(writer, "{text}")
}

pub(crate) fn emit_retention_error(report_path: &Path, error: &str) {
    let _ = write_line(
        &mut io::stderr().lock(),
        json!({
            "schema":"krds/pipeline-job-diagnostic@1", "kind":"report-retention-error",
            "report_path":report_path,"retention_error":error,"qualification_unchanged":true
        }),
        "report-retention-error",
    );
}

pub fn emit(kind: Kind, report_path: &Path) {
    // A closed job-output stream does not change the original gate result.
    let _ = write(&mut io::stderr().lock(), kind, report_path);
}

pub fn emit_owned(kind: Kind, report_path: &Path, owned_output: &Path) {
    let _ = write_owned(&mut io::stderr().lock(), kind, report_path, owned_output);
}
