use krds_pipeline::{diagnostics, files, proofs};
use serde_json::{Value, json};
use std::{fs, io, path::Path};

const MAC_CI: &[u8] = include_bytes!("fixtures/9d7d9ab-macos-ci-gate.asset");
const LINUX_CI: &[u8] = include_bytes!("fixtures/9d7d9ab-linux-ci-gate.asset");
const LINUX_PROFILE: &[u8] = include_bytes!("fixtures/9d7d9ab-linux-lift-profile-gate.asset");

fn rendered(kind: diagnostics::Kind, bytes: &[u8]) -> (Value, Vec<u8>) {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("retained-report.json");
    fs::write(&path, bytes).unwrap();
    let report: Value = serde_json::from_slice(bytes).unwrap();
    let before = report.clone();
    let mut output = Vec::new();
    diagnostics::write(&mut output, kind, &path).unwrap();
    assert_eq!(report, before);
    assert_eq!(fs::read(&path).unwrap(), bytes);
    assert!(output.len() <= diagnostics::MAX_LINE_BYTES);
    assert_eq!(output.iter().filter(|byte| **byte == b'\n').count(), 1);
    let line: Value = serde_json::from_slice(&output).unwrap();
    assert_eq!(line["qualification_unchanged"], true);
    if line["truncated"] != true {
        assert_eq!(line["report_sha256"], files::hash(bytes));
    }
    (line, output)
}

#[test]
fn actual_both_host_lock_refusals_keep_exact_behavior_and_failed_qualification() {
    for (bytes, expected) in [
        (
            MAC_CI,
            "15b9c97442dc2999fc797ba21135f82d754491466c36608101194097fa5e6249",
        ),
        (
            LINUX_CI,
            "b84e958e3bc0f8a5a523e13e9e7beb25e21e2dfc09717a57973d1c034f386db3",
        ),
    ] {
        assert_eq!(files::hash(bytes), expected);
        let report: Value = serde_json::from_slice(bytes).unwrap();
        let (line, _) = rendered(diagnostics::Kind::ProofSlot, bytes);
        let summary = &line["summary"];
        assert_eq!(summary["passed"], false);
        assert_eq!(summary["inputs_unchanged"], false);
        assert_eq!(summary["cases"], 82);
        assert_eq!(summary["raw_gate_passed"], true);
        assert_eq!(
            summary["raw_behavior_checks"][0]["detail"],
            "82/82 recorded cases match"
        );
        assert_eq!(
            summary["gate_diagnostics"],
            proofs::gate_diagnostics(&report["gate"])
        );
        assert_ne!(report["inputs_before"], report["inputs_after"]);
        assert_eq!(summary["selected_slot"], report["selected_slot"]);
    }
}

#[test]
fn actual_linux_profile_exposes_literal_failure_and_missing_coverage_without_qualification() {
    let report: Value = serde_json::from_slice(LINUX_PROFILE).unwrap();
    let (line, _) = rendered(diagnostics::Kind::ProofSlot, LINUX_PROFILE);
    let summary = &line["summary"];
    assert_eq!(summary["passed"], false);
    assert_eq!(summary["gate_error"], report["gate_error"]);
    assert_eq!(
        summary["raw_behavior_checks"][0]["detail"],
        "27/27 recorded cases match"
    );
    assert_eq!(
        summary["gate_diagnostics"],
        proofs::gate_diagnostics(&report["gate"])
    );
    assert!(
        summary["gate_diagnostics"]["failed_checks"]
            .as_array()
            .unwrap()
            .iter()
            .any(|check| check["name"] == "literals" && check["passed"] == false)
    );
    assert!(
        summary["gate_diagnostics"]["missing_checks"]
            .as_array()
            .unwrap()
            .contains(&json!("coverage"))
    );
    assert!(proofs::validate_gate(&report["gate"], 27).is_err());
}

#[test]
fn changed_input_paths_modes_and_hashes_are_preserved_without_inventing_behavior() {
    let before = "1".repeat(64);
    let after = "2".repeat(64);
    let report = json!({
        "proof":"rust/model/rust-anything.json","passed":false,"inputs_unchanged":false,
        "gate":null,"gate_error":null,"input_error":"sealed ordinary file is missing",
        "guard_error":"namespace refusal",
        "changed_proof_inputs":{"rust/model/Cargo.lock":{
            "before_present":true,"after_present":true,
            "before":{"bytes":42,"mode":420,"sha256":before},
            "after":{"bytes":43,"mode":493,"sha256":after}}},
        "changed_guarded_inputs":{"rust/original.js":{"before_present":true,"after_present":false}}
    });
    let bytes = serde_json::to_vec(&report).unwrap();
    let (line, _) = rendered(diagnostics::Kind::ProofSlot, &bytes);
    let summary = &line["summary"];
    for key in [
        "input_error",
        "guard_error",
        "changed_proof_inputs",
        "changed_guarded_inputs",
    ] {
        assert_eq!(summary[key], report[key]);
    }
    assert!(summary.get("raw_behavior_checks").is_none());
    assert!(summary.get("raw_gate_passed").is_none());
    assert_eq!(summary["passed"], false);
}

#[test]
fn coverage_failures_and_process_seals_are_exact_without_manufactured_totals() {
    let capture = json!({"number":1,"passed":false,"inputs_unchanged":true,
        "error":"fresh original source/case fingerprint differs from the frozen Linux metadata",
        "process_error":null,"archive_error":null,
        "process":{"name":"independent unchanged Linux original coverage run 1",
            "exit_code":0,"timed_out":false,"stdout":{"path":"001.stdout","bytes":77,"sha256":"a".repeat(64)},
            "stderr":{"path":"001.stderr","bytes":0,"sha256":files::hash(b"")}},
        "validation":null});
    let bytes = serde_json::to_vec(&capture).unwrap();
    let (line, _) = rendered(diagnostics::Kind::CoverageCapture, &bytes);
    assert_eq!(line["summary"]["error"], capture["error"]);
    assert_eq!(line["summary"]["process"], capture["process"]);
    assert!(line["summary"].get("validation").is_none());
    let report = json!({"passed":false,"programs_unchanged":true,"case_count":27,
        "error_cases":1,"captures":[capture.clone(),capture],"coverage":null,"gate_qualification":false});
    let (line, _) = rendered(
        diagnostics::Kind::CoverageSummary,
        &serde_json::to_vec(&report).unwrap(),
    );
    assert_eq!(
        line["summary"]["captures"][0]["error"],
        line["summary"]["captures"][1]["error"]
    );
    assert_eq!(line["summary"]["gate_qualification"], false);
    assert_eq!(line["summary"]["coverage"], Value::Null);
    assert!(line["summary"].get("reached").is_none());
}

#[test]
fn pinned_lift_blockers_are_visible_while_raw_stream_payloads_remain_retained_only() {
    let report = json!({"exit_code":1,"timed_out":false,
        "report":{"lifted":false,"blockers":["the front door does not report its fallbacks"],"units":[]},
        "stdout":{"bytes":44,"sha256":"a".repeat(64),"utf8":"raw stream marker","base64":"private-stream-marker"},
        "stderr":{"bytes":33,"sha256":"b".repeat(64),"utf8":"raw stderr marker"}});
    let (line, output) = rendered(
        diagnostics::Kind::LiftTool,
        &serde_json::to_vec(&report).unwrap(),
    );
    assert_eq!(line["summary"]["blockers"], report["report"]["blockers"]);
    assert_eq!(line["summary"]["lifted"], false);
    assert_eq!(line["summary"]["exit_code"], 1);
    assert_eq!(line["summary"]["stdout"]["sha256"], "a".repeat(64));
    let text = String::from_utf8(output).unwrap();
    assert!(
        !text.contains("raw stream marker")
            && !text.contains("private-stream-marker")
            && !text.contains("raw stderr marker")
    );
}

#[test]
fn oversized_unicode_diagnostics_are_one_bounded_line_with_explicit_truncation() {
    let report = json!({"passed":false,"error":format!("실패😀\r\n::error::{}", "한😀\u{0001}".repeat(20000))});
    let (line, output) = rendered(
        diagnostics::Kind::Validation,
        &serde_json::to_vec(&report).unwrap(),
    );
    assert_eq!(line["truncated"], true);
    assert!(line["full_diagnostic_bytes"].as_u64().unwrap() > diagnostics::MAX_LINE_BYTES as u64);
    assert_eq!(line["full_diagnostic_sha256"].as_str().unwrap().len(), 64);
    assert!(line["prefix"].as_str().unwrap().contains("실패😀"));
    assert!(!output.contains(&b'\r') && !output.contains(&1));
}

#[test]
fn missing_report_and_closed_output_never_mutate_the_existing_refusal() {
    struct Closed;
    impl io::Write for Closed {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "closed diagnostic stream",
            ))
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("missing.json");
    let report = json!({"passed":false,"error":"unchanged original refusal"});
    let before = report.clone();
    let mut bytes = Vec::new();
    diagnostics::write(&mut bytes, diagnostics::Kind::Validation, &path).unwrap();
    let line: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(line["report_sha256"], Value::Null);
    assert!(line["report_read_error"].is_string());
    assert!(
        diagnostics::write(&mut Closed, diagnostics::Kind::Validation, Path::new(&path)).is_err()
    );
    assert_eq!(report, before);
    assert!(!path.exists());
}

#[test]
fn diagnostics_consume_saved_bytes_and_refuse_to_invent_a_summary_for_malformed_json() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("actual-report.json");
    let bytes = br#"{"passed":false,"error":"actual saved refusal"}"#;
    fs::write(&path, bytes).unwrap();
    let mut output = Vec::new();
    diagnostics::write(&mut output, diagnostics::Kind::Validation, &path).unwrap();
    let line: Value = serde_json::from_slice(&output).unwrap();
    assert_eq!(line["report_sha256"], files::hash(bytes));
    assert_eq!(line["summary"]["passed"], false);
    assert_eq!(line["summary"]["error"], "actual saved refusal");
    assert_eq!(fs::read(&path).unwrap(), bytes);
    let malformed = b"not a report";
    fs::write(&path, malformed).unwrap();
    output.clear();
    diagnostics::write(&mut output, diagnostics::Kind::Validation, &path).unwrap();
    let line: Value = serde_json::from_slice(&output).unwrap();
    assert_eq!(line["report_sha256"], files::hash(malformed));
    assert!(line["report_parse_error"].is_string());
    assert_eq!(line["summary"], Value::Null);
    assert_eq!(fs::read(&path).unwrap(), malformed);
}
