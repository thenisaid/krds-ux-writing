use krds_pipeline::{coverage, files, proofs, runner::Runner};
use serde_json::{Value, json};
use std::{collections::BTreeMap, path::Path};

const CORPUS: &[u8] = include_bytes!("../../native-support/proof/switch-linux-rs/cases.jsonl");

fn slot() -> proofs::Slot {
    let original = proofs::expected_inventory()
        .unwrap()
        .proofs
        .into_iter()
        .find(|proof| proof.proof == krds_host_profiles::MAC_PROOF)
        .unwrap();
    proofs::Slot {
        original,
        selected_proof: krds_host_profiles::LINUX_PROOF.into(),
        case_path: format!("{}/cases.jsonl", krds_host_profiles::LINUX_PROOF),
        cases: 27,
        error_cases: 1,
        cases_sha256: proofs::LINUX_CASES_SHA256.into(),
        required_host: "linux".into(),
    }
}

fn raw_gate() -> Value {
    json!({"passed":true,"checks":proofs::GATE_CHECKS.iter().filter(|name| **name != "coverage").map(|name| {
        json!({"name":name,"passed":true,"detail":if *name == "behavior" {"27/27 recorded cases match"} else {"private gate policy model"}})
    }).collect::<Vec<_>>()})
}

fn serialize(rows: &[Value]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for row in rows {
        bytes.extend(serde_json::to_vec(row).unwrap());
        bytes.push(b'\n');
    }
    bytes
}

#[test]
fn ordered_input_table_contains_only_all_27_unchanged_fn_args_and_rejects_any_change() {
    assert_eq!(files::hash(CORPUS), proofs::LINUX_CASES_SHA256);
    let bytes = coverage::sealed_inputs(CORPUS).unwrap();
    coverage::validate_inputs(CORPUS, &bytes).unwrap();
    let rows = std::str::from_utf8(&bytes)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(rows.len(), 27);
    assert!(rows.iter().all(|row| row.as_object().unwrap().len() == 2
        && row["fn"] == "switchAi"
        && row["args"].is_array()));
    for kind in ["missing", "extra", "order", "fn", "args", "output"] {
        let mut invalid = rows.clone();
        match kind {
            "missing" => {
                invalid.pop();
            }
            "extra" => invalid.push(rows[0].clone()),
            "order" => invalid.swap(0, 1),
            "fn" => invalid[0]["fn"] = json!("other"),
            "args" => invalid[0]["args"] = json!([]),
            _ => invalid[0]["ok"] = json!(null),
        }
        assert!(
            coverage::validate_inputs(CORPUS, &serialize(&invalid)).is_err(),
            "accepted {kind}"
        );
    }
    assert!(coverage::sealed_inputs(&CORPUS[..CORPUS.len() - 1]).is_err());
    assert_eq!(files::hash(CORPUS), proofs::LINUX_CASES_SHA256);
}

fn change_mode(value: &mut Value) -> bool {
    match value {
        Value::Object(fields) => {
            if let Some(mode) = fields.get_mut("mode") {
                *mode = json!(0);
                return true;
            }
            fields.values_mut().any(change_mode)
        }
        Value::Array(values) => {
            if values.len() == 2 && values[0] == "mode" {
                values[1] = json!(0);
                return true;
            }
            values.iter_mut().any(change_mode)
        }
        _ => false,
    }
}

#[test]
fn captured_cases_require_exact_return_error_file_mode_and_serialized_bytes() {
    let passing = coverage::compare_capture(CORPUS, CORPUS).unwrap();
    assert_eq!(passing["passed"], true);
    assert_eq!(passing["returns"], 26);
    assert_eq!(passing["errors"], 1);
    let original = std::str::from_utf8(CORPUS)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .collect::<Vec<_>>();
    for kind in ["return", "error", "mode", "order", "missing"] {
        let mut rows = original.clone();
        match kind {
            "return" => rows[0]["ok"] = json!({"wrong":"output"}),
            "error" => {
                rows.iter_mut()
                    .find(|row| row.get("error").is_some())
                    .unwrap()["error"] = json!("changed E2BIG message")
            }
            "mode" => assert!(
                rows.iter_mut()
                    .filter_map(|row| row.get_mut("ok"))
                    .any(change_mode)
            ),
            "order" => rows.swap(0, 1),
            _ => {
                rows.pop();
            }
        }
        assert_eq!(
            coverage::compare_capture(CORPUS, &serialize(&rows)).unwrap()["passed"],
            false,
            "accepted {kind}"
        );
    }
    let mut whitespace = b" ".to_vec();
    whitespace.extend(CORPUS);
    let report = coverage::compare_capture(CORPUS, &whitespace).unwrap();
    assert_eq!(report["passed"], false);
    assert_eq!(report["raw_case_bytes_match"], false);
    assert!(
        report["rows"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["exact_all_result_channels"] == true)
    );
}

#[test]
fn only_missing_coverage_on_the_sealed_linux_slot_can_request_independent_execution() {
    let gate = raw_gate();
    let selected = slot();
    assert!(coverage::raw_gate_policy(&gate, &selected).unwrap());
    assert!(proofs::validate_gate(&gate, 27).is_err());
    for kind in [
        "failed",
        "coverage_failed",
        "missing",
        "duplicate",
        "partial",
        "wrong_total",
    ] {
        let mut invalid = gate.clone();
        match kind {
            "failed" => invalid["checks"][0]["passed"] = json!(false),
            "coverage_failed" => invalid["checks"]
                .as_array_mut()
                .unwrap()
                .push(json!({"name":"coverage","passed":false})),
            "missing" => {
                invalid["checks"].as_array_mut().unwrap().remove(0);
            }
            "duplicate" => {
                let first = invalid["checks"][0].clone();
                invalid["checks"].as_array_mut().unwrap().push(first);
            }
            "partial" => {
                invalid["checks"]
                    .as_array_mut()
                    .unwrap()
                    .last_mut()
                    .unwrap()["detail"] = json!("26/27 recorded cases match")
            }
            _ => {
                invalid["checks"]
                    .as_array_mut()
                    .unwrap()
                    .last_mut()
                    .unwrap()["detail"] = json!("27/26 recorded cases match")
            }
        }
        assert!(
            coverage::raw_gate_policy(&invalid, &selected).is_err(),
            "accepted {kind}"
        );
    }
    for kind in ["proof", "original", "hash", "host", "cases", "errors"] {
        let mut invalid = selected.clone();
        match kind {
            "proof" => invalid.selected_proof = krds_host_profiles::MAC_PROOF.into(),
            "original" => invalid.original.proof = "rust/another-proof".into(),
            "hash" => invalid.cases_sha256 = "0".repeat(64),
            "host" => invalid.required_host = "macos".into(),
            "cases" => invalid.cases = 26,
            _ => invalid.error_cases = 0,
        }
        assert!(
            coverage::raw_gate_policy(&gate, &invalid).is_err(),
            "accepted {kind}"
        );
    }
    assert_eq!(proofs::UNITS, 33);
    assert_eq!(proofs::CASES, 6239);
}

fn v8_sources() -> BTreeMap<String, (String, String)> {
    BTreeMap::from([
        (
            "api-switch.js".into(),
            (
                "file:///private-model/api-switch.js".into(),
                "😀\nq\n".into(),
            ),
        ),
        (
            "common.js".into(),
            (
                "file:///private-model/common.js".into(),
                "c\n\nlast\n".into(),
            ),
        ),
    ])
}

fn v8_report() -> Value {
    json!({"result":[
        {"url":"file:///private-model/api-switch.js","functions":[{"ranges":[
            {"startOffset":0,"endOffset":5,"count":1},{"startOffset":0,"endOffset":2,"count":0}]}]},
        {"url":"file:///private-model/common.js","functions":[{"ranges":[
            {"startOffset":0,"endOffset":8,"count":0},{"startOffset":0,"endOffset":1,"count":1}]}]}
    ]})
}

#[test]
fn independent_v8_measurement_uses_utf16_offsets_nested_ranges_and_exact_missed_lines() {
    let measured = coverage::measure(&v8_sources(), &[v8_report()]).unwrap();
    assert_eq!(
        measured,
        json!({"lines":4,"reached":2,"files":[
            {"file":"api-switch.js","lines":2,"reached":1,"missed":"1"},
            {"file":"common.js","lines":2,"reached":1,"missed":"3"}
        ]})
    );
    let mut second = v8_report();
    second["result"][0]["functions"][0]["ranges"]
        .as_array_mut()
        .unwrap()
        .pop();
    let union = coverage::measure(&v8_sources(), &[v8_report(), second]).unwrap();
    assert_eq!(union["reached"], 3);
    assert_eq!(union["files"][0]["missed"], "");
}

#[test]
fn coverage_rejects_missing_transformed_malformed_or_non_original_raw_sources() {
    assert!(coverage::measure(&v8_sources(), &[]).is_err());
    let mut missing = v8_report();
    missing["result"].as_array_mut().unwrap().pop();
    assert!(coverage::measure(&v8_sources(), &[missing]).is_err());
    let mut transformed = v8_report();
    transformed["source-map-cache"] = json!({"file:///private-model/api-switch.js":{}});
    assert!(coverage::measure(&v8_sources(), &[transformed]).is_err());
    let mut malformed = v8_report();
    malformed["result"][0]["functions"][0]["ranges"][0]["count"] = json!(null);
    assert!(coverage::measure(&v8_sources(), &[malformed]).is_err());
    let mut sources = v8_sources();
    sources.insert(
        "port.rs".into(),
        (
            "file:///rust/port.rs".into(),
            "Rust is not an original oracle".into(),
        ),
    );
    assert!(coverage::measure(&sources, &[v8_report()]).is_err());
    let mut empty = v8_sources();
    empty.get_mut("api-switch.js").unwrap().1 = " \n".into();
    assert!(coverage::measure(&empty, &[v8_report()]).is_err());
}

#[test]
fn an_unexecuted_sidecar_and_a_noncanonical_view_never_qualify_a_missing_check() {
    let tmp = tempfile::tempdir().unwrap();
    let mut runner = Runner::new(&tmp.path().join("output"), None).unwrap();
    let source = tmp.path().join("source");
    std::fs::create_dir(&source).unwrap();
    let stale = runner.out.join("fake-coverage/coverage-sidecar.json");
    files::create(&stale, b"unexecuted sidecar marker\n").unwrap();
    assert!(
        coverage::qualify(&source, &slot(), &raw_gate(), &mut runner, "fake-coverage").is_err()
    );
    assert!(runner.events.is_empty());
    assert_eq!(files::read(&stale).unwrap(), b"unexecuted sidecar marker\n");
    assert!(coverage::run(&source, &tmp.path().join("noncanonical-view"), &mut runner).is_err());
    assert!(
        coverage::run(
            Path::new(krds_pipeline::ORIGINAL_WORKSPACE),
            Path::new(krds_pipeline::ORIGINAL_WORKSPACE),
            &mut runner
        )
        .is_err()
    );
    assert!(runner.events.is_empty());
}
