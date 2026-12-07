use krds_pipeline::{coverage, files};
use serde_json::{Value, json};
use std::path::Path;

const CASES: &[u8] = include_bytes!("../../native-support/proof/switch-linux-rs/cases.jsonl");
const INITIAL_METADATA: &[u8] =
    include_bytes!("../../native-support/proof/switch-linux-rs/recorded-from.json");

fn rows() -> Vec<Value> {
    std::str::from_utf8(CASES)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

fn serialized(rows: &[Value]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for row in rows {
        bytes.extend(serde_json::to_vec(row).unwrap());
        bytes.push(b'\n');
    }
    bytes
}

#[test]
fn count_zero_uses_the_actual_pinned_record_cli_without_json_or_behavior_options() {
    let tmp = tempfile::tempdir().unwrap();
    let directory = tmp.path().join("new-original-capture");
    let inputs = tmp.path().join("sealed-ordered-inputs.jsonl");
    let args = coverage::recorder_arguments(&directory, &inputs).unwrap();
    assert_eq!(
        args,
        vec![
            "record",
            directory.to_str().unwrap(),
            "--count",
            "0",
            "--inputs",
            inputs.to_str().unwrap()
        ]
    );
    assert!(!args.iter().any(|arg| {
        [
            "--json",
            "--pin-clock",
            "--ignore-key-order",
            "--float-tolerance",
        ]
        .contains(&arg.as_str())
    }));
    assert!(!directory.exists());
    assert!(coverage::recorder_arguments(Path::new("fresh"), Path::new("inputs")).is_ok());
}

#[test]
fn recorder_file_facts_preserve_all_frozen_channels_without_inventing_coverage() {
    assert_eq!(
        files::hash(CASES),
        krds_pipeline::proofs::LINUX_CASES_SHA256
    );
    assert_eq!(
        files::hash(INITIAL_METADATA),
        coverage::INITIAL_METADATA_SHA256
    );
    let metadata: Value = serde_json::from_slice(INITIAL_METADATA).unwrap();
    let before = metadata.clone();
    let facts = coverage::recorder_file_report(CASES, &metadata, b"[]\n").unwrap();
    assert_eq!(facts["cases"], 27);
    assert_eq!(facts["returns"], 26);
    assert_eq!(facts["errors"], 1);
    assert_eq!(facts["per_function"], json!({"switchAi":27}));
    assert_eq!(facts["timed_out"], json!([]));
    assert!(facts["coverage"].is_null());
    assert!(facts.get("passed").is_none());
    assert_eq!(metadata, before);
    assert_eq!(
        files::hash(INITIAL_METADATA),
        coverage::INITIAL_METADATA_SHA256
    );
}

#[test]
fn recorder_file_contract_rejects_timeouts_wrong_counts_and_ambiguous_result_channels() {
    let metadata: Value = serde_json::from_slice(INITIAL_METADATA).unwrap();
    for timed_out in [&b"[{}]"[..], b"null", b"{}", b"not JSON"] {
        assert!(coverage::recorder_file_report(CASES, &metadata, timed_out).is_err());
    }
    for kind in [
        "missing",
        "extra",
        "ambiguous",
        "wrong-function",
        "wrong-args",
        "wrong-unit",
        "wrong-metadata-count",
    ] {
        let mut cases = rows();
        let mut meta = metadata.clone();
        match kind {
            "missing" => {
                cases.pop();
            }
            "extra" => cases.push(cases[0].clone()),
            "ambiguous" => {
                let error_index = cases
                    .iter()
                    .position(|row| row.get("error").is_some())
                    .unwrap();
                let return_index = cases
                    .iter()
                    .position(|row| row.get("ok").is_some())
                    .unwrap();
                let error = cases[error_index]
                    .as_object_mut()
                    .unwrap()
                    .remove("error")
                    .unwrap();
                cases[return_index]["error"] = error;
                // Still 26 `ok` fields and one `error`: one row now has both,
                // another has neither. Totals alone cannot qualify this file.
            }
            "wrong-function" => cases[0]["fn"] = json!("other"),
            "wrong-args" => cases[0]["args"] = json!({}),
            "wrong-unit" => meta["unit"] = json!("port.rs"),
            _ => meta["cases"] = json!(26),
        }
        assert!(
            coverage::recorder_file_report(&serialized(&cases), &meta, b"[]").is_err(),
            "accepted {kind}"
        );
    }
    assert!(coverage::recorder_file_report(&CASES[..CASES.len() - 1], &metadata, b"[]").is_err());
}
