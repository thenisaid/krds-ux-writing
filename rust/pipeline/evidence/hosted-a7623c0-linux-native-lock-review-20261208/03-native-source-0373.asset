use krds_pipeline::{behavior_diagnostics, files, proofs, runner::Runner, stage};
use serde_json::{Value, json};
use std::{fs, path::Path};

const CLOCK: &[u8] = include_bytes!("../../web-common/tooling/native-rs/src/recording-clock.json");
const COMMON: &str = "rust/web-common/tooling/native-rs";

fn source_model(root: &Path, proof: &str, recorded_root: bool) -> proofs::Slot {
    fs::create_dir_all(root.join(proof)).unwrap();
    let canonical = fs::canonicalize(root).unwrap();
    let directory = root.join(proof);
    let cases = b"{\"fn\":\"fixture\",\"args\":[],\"ok\":null}\n";
    files::create(&directory.join("cases.jsonl"), cases).unwrap();
    let source_root = if recorded_root {
        Path::new(krds_pipeline::ORIGINAL_WORKSPACE)
    } else {
        canonical.as_path()
    };
    files::json(
        &directory.join("rust-anything.json"),
        &json!({
            "schema":"rust-anything/bridge@1","root":source_root,"unit":"fixture.js",
            "language":"ts","kind":"napi","exports":[{"name":"fixture"}]
        }),
    )
    .unwrap();
    for name in ["Cargo.toml", "Cargo.lock", "src/lib.rs", "src/port.rs"] {
        files::create(
            &directory.join(name),
            b"// inert source custody model; never compiled\n",
        )
        .unwrap();
    }
    if proof == COMMON {
        files::create(&root.join(proofs::RECORDING_CLOCK), CLOCK).unwrap();
    }
    let original = proofs::Corpus {
        proof: proof.into(),
        case_path: format!("{proof}/cases.jsonl"),
        cases: 1,
        error_cases: 0,
        case_bytes: cases.len(),
        cases_sha256: files::hash(cases),
        unit: "fixture.js".into(),
        language: "ts".into(),
        kind: "napi".into(),
        exports: vec!["fixture".into()],
    };
    proofs::Slot {
        selected_proof: proof.into(),
        case_path: original.case_path.clone(),
        cases_sha256: original.cases_sha256.clone(),
        cases: 1,
        error_cases: 0,
        required_host: "inert custody model only".into(),
        original,
    }
}

#[test]
fn actual_clock_json_is_staged_and_sealed_by_both_proof_and_global_guard_maps() {
    assert_eq!(CLOCK.len(), 1102);
    assert_eq!(
        files::hash(CLOCK),
        "4cca6fa1220619a367b0a72b41a6e46f200e069c86bdaf030bfa72c102d9fbcb"
    );
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("source");
    let slot = source_model(&source, COMMON, true);
    let selected = stage::inputs(&source).unwrap();
    assert_eq!(selected[proofs::RECORDING_CLOCK]["bytes"], CLOCK.len());
    assert_eq!(
        selected[proofs::RECORDING_CLOCK]["sha256"],
        files::hash(CLOCK)
    );
    let staged = tmp.path().join("staged");
    stage::copy_inputs(&source, &staged).unwrap();
    let staged = fs::canonicalize(staged).unwrap();
    let clock = staged.join(proofs::RECORDING_CLOCK);
    assert_eq!(files::read(&clock).unwrap(), CLOCK);
    let before = proofs::snapshot_proof(&staged, &slot).unwrap();
    let guard_before = stage::guarded(&staged).unwrap();
    assert_eq!(
        before.files[proofs::RECORDING_CLOCK].sha256,
        files::hash(CLOCK)
    );
    assert_eq!(
        guard_before[proofs::RECORDING_CLOCK]["sha256"],
        files::hash(CLOCK)
    );
    fs::write(&clock, b"{\"changed_private_model\":true}\n").unwrap();
    let after = proofs::snapshot_proof(&staged, &slot).unwrap();
    let guard_after = stage::guarded(&staged).unwrap();
    assert_ne!(before, after);
    assert_ne!(guard_before, guard_after);
    assert!(
        proofs::input_changes(&before.files, &after.files).contains_key(proofs::RECORDING_CLOCK)
    );
    assert!(
        proofs::input_changes(&guard_before, &guard_after).contains_key(proofs::RECORDING_CLOCK)
    );
    fs::write(&clock, CLOCK).unwrap();
    assert_eq!(proofs::snapshot_proof(&staged, &slot).unwrap(), before);
    fs::remove_file(&clock).unwrap();
    assert!(
        proofs::snapshot_proof(&staged, &slot)
            .unwrap_err()
            .contains("recording-clock.json")
    );
    assert!(
        !stage::guarded(&staged)
            .unwrap()
            .contains_key(proofs::RECORDING_CLOCK)
    );
    assert_eq!(
        files::read(&source.join(proofs::RECORDING_CLOCK)).unwrap(),
        CLOCK
    );
}

#[cfg(unix)]
#[test]
fn clock_file_and_source_directory_aliases_fail_without_consuming_unowned_json() {
    use std::os::unix::fs::symlink;
    let tmp = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(tmp.path()).unwrap();
    let source = root.join("source");
    let slot = source_model(&source, COMMON, false);
    let outside = root.join("unconsumed.json");
    files::create(&outside, b"unconsumed marker\n").unwrap();
    let clock = source.join(proofs::RECORDING_CLOCK);
    fs::remove_file(&clock).unwrap();
    symlink(&outside, &clock).unwrap();
    assert!(proofs::snapshot_proof(&source, &slot).is_err());
    assert!(stage::guarded(&source).is_err());
    fs::remove_file(&clock).unwrap();
    files::create(&clock, CLOCK).unwrap();
    let src = source.join(COMMON).join("src");
    let saved = root.join("unowned-src");
    fs::rename(&src, &saved).unwrap();
    symlink(&saved, &src).unwrap();
    assert!(proofs::snapshot_proof(&source, &slot).is_err());
    assert!(stage::guarded(&source).is_err());
    assert_eq!(files::read(&outside).unwrap(), b"unconsumed marker\n");
    assert_eq!(
        files::read(&saved.join("recording-clock.json")).unwrap(),
        CLOCK
    );
}

#[test]
fn failed_behavior_diagnostics_keep_the_private_target_and_refuse_a_nonexclusive_view() {
    assert!(behavior_diagnostics::failed_behavior(
        &json!({"checks":[{"name":"behavior","passed":false}]})
    ));
    assert!(!behavior_diagnostics::failed_behavior(
        &json!({"passed":false,"checks":[{"name":"cargo test","passed":false},{"name":"behavior","passed":true}]})
    ));
    let tmp = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(tmp.path()).unwrap();
    let source = root.join("source");
    let slot = source_model(&source, "rust/private-diff-model", false);
    let mut runner = Runner::new(&root.join("output"), None).unwrap();
    let target = runner.out.join("same-failed-gate-target");
    let args = behavior_diagnostics::arguments(&source.join(&slot.selected_proof)).unwrap();
    assert_eq!(
        args,
        vec![
            "diff",
            source.join(&slot.selected_proof).to_str().unwrap(),
            "--json"
        ]
    );
    let before = stage::guarded(&source).unwrap();
    assert!(behavior_diagnostics::capture(
        &source,
        &slot,
        &mut runner,
        &target,
        0
    ));
    assert_eq!(stage::guarded(&source).unwrap(), before);
    assert!(runner.events.is_empty());
    let report: Value =
        serde_json::from_slice(&files::read(&runner.out.join("behavior-diff-1.json")).unwrap())
            .unwrap();
    assert_eq!(report["cargo_target_dir"], json!(target));
    assert_eq!(report["qualification"], false);
    assert_eq!(report["original_failed_gate_unchanged"], true);
    assert_eq!(report["inputs_unchanged"], true);
    assert!(report["process"].is_null());
    assert!(
        report["process_error"]
            .as_str()
            .unwrap()
            .contains("exclusive")
    );
}
