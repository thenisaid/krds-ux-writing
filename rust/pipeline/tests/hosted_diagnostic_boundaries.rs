use base64::{Engine, engine::general_purpose::STANDARD};
use krds_pipeline::{behavior_diagnostics, diagnostics, files, proofs};
use serde_json::{Value, json};
use std::{fs, path::Path};

const MATRIX: &[u8] = include_bytes!("fixtures/a67-linux-gates.asset");
const CAPTURE_FAILURES: &[u8] = include_bytes!("fixtures/a67-linux-capture-failures.asset");

fn rendered(
    root: &Path,
    name: &str,
    kind: diagnostics::Kind,
    report: &Value,
    owned: bool,
) -> Value {
    let path = root.join(name);
    files::json(&path, report).unwrap();
    let before = files::read(&path).unwrap();
    let mut bytes = Vec::new();
    if owned {
        diagnostics::write_owned(&mut bytes, kind, &path, root).unwrap();
    } else {
        diagnostics::write(&mut bytes, kind, &path).unwrap();
    }
    assert_eq!(files::read(&path).unwrap(), before);
    assert!(bytes.len() <= diagnostics::MAX_LINE_BYTES);
    assert_eq!(bytes.iter().filter(|byte| **byte == b'\n').count(), 1);
    let observed: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(observed["qualification_unchanged"], true);
    if observed["truncated"] != true {
        assert_eq!(observed["report_sha256"], files::hash(&before));
    }
    observed
}

#[test]
fn actual_a67_linux_matrix_keeps_all_33_slots_exact_counts_failed_checks_and_raw_behavior_details()
{
    assert_eq!(
        files::hash(MATRIX),
        "575ae0064634bb6b2eb0368065b6ebddb37b95656a998be5691755dd74f90897"
    );
    let report: Value = serde_json::from_slice(MATRIX).unwrap();
    let tmp = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(tmp.path()).unwrap();
    let slots = report["proofs"].as_array().unwrap();
    assert_eq!(slots.len(), 33);
    assert_eq!(
        slots
            .iter()
            .map(|slot| slot["cases"].as_u64().unwrap())
            .sum::<u64>(),
        6239
    );
    assert_eq!(
        slots
            .iter()
            .filter(|slot| slot["passed"] == true)
            .map(|slot| slot["cases"].as_u64().unwrap())
            .sum::<u64>(),
        5190
    );
    let mut behavior_failures = Vec::new();
    for (index, slot) in slots.iter().enumerate() {
        let line = rendered(
            &root,
            &format!("slot-{index}.json"),
            diagnostics::Kind::ProofSlot,
            slot,
            false,
        );
        assert_ne!(line["truncated"], true);
        let summary = &line["summary"];
        assert_eq!(summary["passed"], slot["passed"]);
        assert_eq!(summary["cases"], slot["cases"]);
        assert_eq!(summary["inputs_unchanged"], slot["inputs_unchanged"]);
        assert_eq!(summary["gate_error"], slot["gate_error"]);
        assert_eq!(
            summary["gate_diagnostics"],
            proofs::gate_diagnostics(&slot["gate"])
        );
        let behavior: Vec<_> = slot["gate"]["checks"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|check| check["name"] == "behavior")
            .cloned()
            .collect();
        assert_eq!(summary["raw_behavior_checks"], json!(behavior));
        if behavior_diagnostics::failed_behavior(&slot["gate"]) {
            behavior_failures.push(index + 1);
        }
    }
    assert_eq!(behavior_failures, vec![13, 17, 18, 26]);
    assert_eq!(
        slots[12]["gate"]["checks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|check| check["name"] == "behavior")
            .unwrap()["detail"],
        "3/7 recorded cases match"
    );
    assert!(
        proofs::gate_diagnostics(&slots[19]["gate"])["missing_checks"]
            .as_array()
            .unwrap()
            .contains(&json!("coverage"))
    );
    let totals = rendered(
        &root,
        "matrix.json",
        diagnostics::Kind::Validation,
        &report,
        false,
    );
    for key in [
        "scheduled_units",
        "scheduled_cases",
        "executed_units",
        "matched_cases",
        "passed",
        "records_assertions_locks_unchanged",
    ] {
        assert_eq!(totals["summary"][key], report[key]);
    }
    assert_eq!(totals["summary"]["passed"], false);
}

#[test]
fn all_six_actual_recorder_cli_refusals_expose_sealed_inner_stderr_without_claiming_original_execution()
 {
    assert_eq!(
        files::hash(CAPTURE_FAILURES),
        "abb9974e46540cd545faf568031ad643af0c8e9295e0d9026f6df65a80ce4a18"
    );
    let fixture: Value = serde_json::from_slice(CAPTURE_FAILURES).unwrap();
    let captures = fixture["captures"].as_array().unwrap();
    assert_eq!(captures.len(), 6);
    let tmp = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(tmp.path()).unwrap();
    let mut retained = Vec::new();
    for (index, capture) in captures.iter().enumerate() {
        let mut report = capture["report"].clone();
        assert_eq!(report["process"]["exit_code"], 2);
        assert_eq!(report["passed"], false);
        assert!(report["validation"].is_null());
        for channel in ["stdout", "stderr"] {
            let raw = STANDARD
                .decode(capture["channels"][channel]["base64"].as_str().unwrap())
                .unwrap();
            let source = &capture["channels"][channel]["source"];
            assert_eq!(files::hash(&raw), source["sha256"]);
            assert_eq!(raw.len() as u64, source["bytes"].as_u64().unwrap());
            let path = root.join(format!("{:03}.{channel}", index + 1));
            files::create(&path, &raw).unwrap();
            report["process"][channel]["path"] = json!(path);
        }
        let line = rendered(
            &root,
            &format!("capture-{index}.json"),
            diagnostics::Kind::CoverageCapture,
            &report,
            true,
        );
        assert_eq!(line["summary"]["error"], report["error"]);
        assert_eq!(line["summary"]["process"]["exit_code"], 2);
        assert!(line["summary"].get("validation").is_none());
        assert!(line["summary"].get("captures").is_none());
        let stderr = &line["summary"]["retained_stderr"];
        assert_eq!(stderr["sha256"], report["process"]["stderr"]["sha256"]);
        assert!(
            stderr["text_prefix"]
                .as_str()
                .unwrap()
                .contains("unexpected argument '--json' found")
        );
        assert_eq!(stderr["truncated"], false);
        retained.push(report);
    }
    let report =
        json!({"passed":false,"coverage":null,"gate_qualification":false,"captures":retained});
    let line = rendered(
        &root,
        "summary.json",
        diagnostics::Kind::CoverageSummary,
        &report,
        true,
    );
    assert_eq!(line["summary"]["captures"].as_array().unwrap().len(), 6);
    assert_eq!(line["summary"]["passed"], false);
    assert_eq!(line["summary"]["gate_qualification"], false);
    assert!(line["summary"]["coverage"].is_null());
}

fn stderr_report(path: &Path, bytes: &[u8]) -> Value {
    json!({"passed":false,"error":"original failure remains failed",
        "process":{"exit_code":2,"timed_out":false,
            "stderr":{"path":path,"bytes":bytes.len(),"sha256":files::hash(bytes)}}})
}

#[test]
fn owned_stderr_requires_exact_bytes_hash_and_ordinary_numbered_paths_before_exposing_content() {
    let tmp = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(tmp.path()).unwrap();
    let out = files::reserve(&root.join("output")).unwrap();
    let outside = root.join("001.stderr");
    let secret = b"unconsumed outside marker\n";
    files::create(&outside, secret).unwrap();
    let report = stderr_report(&outside, secret);
    let line = rendered(
        &out,
        "outside.json",
        diagnostics::Kind::CoverageCapture,
        &report,
        true,
    );
    assert!(line["summary"]["retained_stderr"].get("error").is_some());
    assert!(!line.to_string().contains("unconsumed outside marker"));
    let stream = out.join("001.stderr");
    files::create(&stream, b"exact owned failure\n").unwrap();
    for (index, field) in ["bytes", "sha256"].into_iter().enumerate() {
        let mut report = stderr_report(&stream, b"exact owned failure\n");
        report["process"]["stderr"][field] = if field == "bytes" {
            json!(1)
        } else {
            json!("0".repeat(64))
        };
        let line = rendered(
            &out,
            &format!("changed-{index}.json"),
            diagnostics::Kind::CoverageCapture,
            &report,
            true,
        );
        assert!(line["summary"]["retained_stderr"].get("error").is_some());
        assert!(!line.to_string().contains("exact owned failure"));
    }
    let unnumbered = out.join("unowned-name.stderr");
    files::create(&unnumbered, secret).unwrap();
    let line = rendered(
        &out,
        "unnumbered.json",
        diagnostics::Kind::CoverageCapture,
        &stderr_report(&unnumbered, secret),
        true,
    );
    assert!(!line.to_string().contains("unconsumed outside marker"));
    assert_eq!(files::read(&outside).unwrap(), secret);
}

#[cfg(unix)]
#[test]
fn owned_report_and_stderr_aliases_are_refused_without_reading_target_content() {
    use std::os::unix::fs::symlink;
    let tmp = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(tmp.path()).unwrap();
    let out = files::reserve(&root.join("output")).unwrap();
    let outside = root.join("outside.stderr");
    let secret = b"unconsumed alias marker\n";
    files::create(&outside, secret).unwrap();
    let stream = out.join("001.stderr");
    symlink(&outside, &stream).unwrap();
    let line = rendered(
        &out,
        "stderr-alias.json",
        diagnostics::Kind::CoverageCapture,
        &stderr_report(&stream, secret),
        true,
    );
    assert!(line["summary"]["retained_stderr"].get("error").is_some());
    assert!(!line.to_string().contains("unconsumed alias marker"));
    let real_report = root.join("outside.json");
    files::json(&real_report, &json!({"error":"unconsumed report marker"})).unwrap();
    let alias_report = out.join("alias.json");
    symlink(&real_report, &alias_report).unwrap();
    let mut bytes = Vec::new();
    diagnostics::write_owned(
        &mut bytes,
        diagnostics::Kind::Validation,
        &alias_report,
        &out,
    )
    .unwrap();
    let line: Value = serde_json::from_slice(&bytes).unwrap();
    assert!(line["report_read_error"].is_string());
    assert!(!line.to_string().contains("unconsumed report marker"));
    let alias_out = root.join("alias-output");
    symlink(&out, &alias_out).unwrap();
    bytes.clear();
    diagnostics::write_owned(
        &mut bytes,
        diagnostics::Kind::Validation,
        &alias_out.join("stderr-alias.json"),
        &alias_out,
    )
    .unwrap();
    let line: Value = serde_json::from_slice(&bytes).unwrap();
    assert!(line["report_read_error"].is_string());
    assert!(line["summary"].is_null());
    assert_eq!(files::read(&outside).unwrap(), secret);
}

#[test]
fn owned_binary_stderr_and_actual_diff_fields_remain_exact_and_bounded() {
    let tmp = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(tmp.path()).unwrap();
    let stream = root.join("001.stderr");
    let bytes: Vec<_> = (0..10000).map(|index| (index % 256) as u8).collect();
    files::create(&stream, &bytes).unwrap();
    let line = rendered(
        &root,
        "binary-stderr.json",
        diagnostics::Kind::CoverageCapture,
        &stderr_report(&stream, &bytes),
        true,
    );
    let observed = &line["summary"]["retained_stderr"];
    assert_eq!(observed["truncated"], true);
    assert_eq!(
        STANDARD
            .decode(observed["base64_prefix"].as_str().unwrap())
            .unwrap(),
        bytes[..4096]
    );
    assert!(observed.get("text_prefix").is_none());
    let mismatch = json!({"fn":"fixture","args":["서울\r\n\u{1b}[31m"],"expected":{"a":1,"b":2},"actual":{"b":2,"a":1}});
    let raw = json!({"total":7,"passed":3,"failed":4,"missing":[],"mismatches":[mismatch.clone()]});
    let report = json!({"qualification":false,"original_failed_gate_unchanged":true,"diff":raw});
    let line = rendered(
        &root,
        "diff.json",
        diagnostics::Kind::BehaviorDiff,
        &report,
        true,
    );
    assert_eq!(line["summary"]["total"], 7);
    assert_eq!(line["summary"]["passed"], 3);
    assert_eq!(line["summary"]["failed"], 4);
    assert_eq!(line["summary"]["first_mismatches"], json!([mismatch]));
    assert_eq!(line["summary"]["reported_mismatches"], 1);
}
