use krds_pipeline::{files, proofs, stage};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

const COERCION_TEST: &str = "rust/web-product/tests/json_coercion.rs";
const COERCION_TEST_BYTES: &[u8] = include_bytes!("../../web-product/tests/json_coercion.rs");
const COERCION_REFERENCE_BYTES: &[u8] =
    include_bytes!("../../verification/product-final/evidence/coercion-reference.json");
const MAC_GATE: &[u8] = include_bytes!("fixtures/9d7d9ab-macos-ci-gate.asset");
const LINUX_GATE: &[u8] = include_bytes!("fixtures/9d7d9ab-linux-ci-gate.asset");
const LINUX_PROFILE_GATE: &[u8] = include_bytes!("fixtures/9d7d9ab-linux-lift-profile-gate.asset");

fn coercion_source(root: &Path) {
    // Copy only the unchanged assertion source and its actual byte-sealed
    // include input. No root-bound program, gate or replay is executed.
    let (relative, expected) = stage::SEALED_COERCION_REFERENCE;
    assert_eq!(files::hash(COERCION_REFERENCE_BYTES), expected);
    files::create(&root.join(COERCION_TEST), COERCION_TEST_BYTES).unwrap();
    files::create(&root.join(relative), COERCION_REFERENCE_BYTES).unwrap();
}

#[test]
fn actual_coercion_staging_preserves_assertion_bytes_and_excludes_other_evidence() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("source");
    coercion_source(&source);
    let excluded = [
        "rust/verification/product-final/evidence/other.json",
        "rust/verification/product-final/evidence/.env",
        "rust/verification/product-final/evidence/.git-credentials",
        "rust/verification/product-final/evidence/node_modules/index.js",
        "rust/verification/product-final/other.json",
        "rust/verification/other/evidence/report.json",
        "rust/pipeline/evidence/unrelated/report.json",
        "rust/.npmrc",
    ];
    for relative in excluded {
        files::create(&source.join(relative), b"excluded marker\n").unwrap();
    }
    let (relative, expected) = stage::SEALED_COERCION_REFERENCE;
    let selected = stage::inputs(&source).unwrap();
    assert_eq!(selected[relative]["sha256"], expected);
    assert_eq!(
        selected[COERCION_TEST]["sha256"],
        files::hash(COERCION_TEST_BYTES)
    );
    for path in excluded {
        assert!(!selected.contains_key(path), "unexpected selection: {path}");
    }
    let output = tmp.path().join("staged");
    let report = stage::copy_inputs(&source, &output).unwrap();
    assert_eq!(report["source_files"][relative]["sha256"], expected);
    assert_eq!(
        files::read(&output.join(relative)).unwrap(),
        COERCION_REFERENCE_BYTES
    );
    assert_eq!(
        files::read(&output.join(COERCION_TEST)).unwrap(),
        COERCION_TEST_BYTES
    );
    for path in excluded {
        assert!(!output.join(path).exists());
    }
    assert!(stage::copy_inputs(&source, &output).is_err());
    assert_eq!(
        files::read(&output.join(relative)).unwrap(),
        COERCION_REFERENCE_BYTES
    );
    assert_eq!(stage::inputs(&source).unwrap(), selected);
}

#[test]
fn coercion_input_rejection_retains_native_and_repository_paths_and_exact_hashes() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("유니코드 source");
    coercion_source(&source);
    let (relative, expected) = stage::SEALED_COERCION_REFERENCE;
    let input = source.join(relative);
    fs::remove_file(&input).unwrap();
    let missing_output = tmp.path().join("missing-output");
    let error = stage::copy_inputs(&source, &missing_output).unwrap_err();
    assert!(error.contains(relative) && error.contains(expected));
    assert!(!missing_output.exists());
    let changed = b"changed private model\n";
    files::create(&input, changed).unwrap();
    let changed_output = tmp.path().join("changed-output");
    let error = stage::copy_inputs(&source, &changed_output).unwrap_err();
    assert!(error.starts_with("sealed staging source input changed:"));
    let native_relative: PathBuf = Path::new(relative).components().collect();
    assert!(error.contains(&native_relative.display().to_string()));
    assert!(error.contains(&format!("repository-relative path {relative}")));
    assert!(error.contains(expected) && error.contains(&files::hash(changed)));
    assert!(!changed_output.exists());
    fs::remove_file(&input).unwrap();
    fs::create_dir(&input).unwrap();
    let directory_output = tmp.path().join("directory-output");
    assert!(
        stage::copy_inputs(&source, &directory_output)
            .unwrap_err()
            .contains("ordinary files and directory parents")
    );
    assert!(!directory_output.exists());
    fs::remove_dir(input).unwrap();
    files::create(&source.join(relative), COERCION_REFERENCE_BYTES).unwrap();
    assert_eq!(
        files::hash(&files::read(&source.join(relative)).unwrap()),
        expected
    );
}

#[cfg(unix)]
#[test]
fn coercion_evidence_exception_refuses_file_and_parent_symlink_substitutions() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("source");
    coercion_source(&source);
    let (relative, _) = stage::SEALED_COERCION_REFERENCE;
    let input = source.join(relative);
    let outside = tmp.path().join("unowned.asset");
    files::create(&outside, b"unowned marker\n").unwrap();
    fs::remove_file(&input).unwrap();
    std::os::unix::fs::symlink(&outside, &input).unwrap();
    let output = tmp.path().join("file-link-output");
    assert!(
        stage::copy_inputs(&source, &output)
            .unwrap_err()
            .contains("source symlink")
    );
    assert!(!output.exists());
    assert_eq!(files::read(&outside).unwrap(), b"unowned marker\n");
    fs::remove_file(&input).unwrap();
    files::create(&input, COERCION_REFERENCE_BYTES).unwrap();
    let evidence = source.join("rust/verification/product-final/evidence");
    let retained = tmp.path().join("unowned-directory");
    fs::rename(&evidence, &retained).unwrap();
    std::os::unix::fs::symlink(&retained, &evidence).unwrap();
    let output = tmp.path().join("parent-link-output");
    assert!(
        stage::copy_inputs(&source, &output)
            .unwrap_err()
            .contains("source symlink")
    );
    assert!(!output.exists());
    assert_eq!(
        files::read(&retained.join("coercion-reference.json")).unwrap(),
        COERCION_REFERENCE_BYTES
    );
}

#[test]
fn exact_both_host_gate_reports_expose_lock_mutation_despite_matching_behavior() {
    for (bytes, expected) in [
        (
            MAC_GATE,
            "15b9c97442dc2999fc797ba21135f82d754491466c36608101194097fa5e6249",
        ),
        (
            LINUX_GATE,
            "b84e958e3bc0f8a5a523e13e9e7beb25e21e2dfc09717a57973d1c034f386db3",
        ),
    ] {
        assert_eq!(files::hash(bytes), expected);
        let report: Value = serde_json::from_slice(bytes).unwrap();
        let before: proofs::ProofInputs =
            serde_json::from_value(report["inputs_before"].clone()).unwrap();
        let after: proofs::ProofInputs =
            serde_json::from_value(report["inputs_after"].clone()).unwrap();
        let changes = proofs::input_changes(&before.files, &after.files);
        assert_eq!(changes.len(), 1);
        let lock = &changes["rust/ci-rs/Cargo.lock"];
        assert_eq!(lock["before_present"], true);
        assert_eq!(lock["after_present"], true);
        assert_eq!(lock["before"]["bytes"], 46331);
        assert_eq!(
            lock["before"]["sha256"],
            "0d72e2180d6233d815ebff5fee948306b0702f1fb8a14478443069b579210b6e"
        );
        assert_eq!(lock["after"]["bytes"], 46340);
        assert_eq!(
            lock["after"]["sha256"],
            "30a0bf79ccbe014140c65168e4b4403b55a3666143d3359c631d34c8446a681f"
        );
        proofs::validate_gate(&report["gate"], 82).unwrap();
        assert_ne!(before, after);
        assert_eq!(report["inputs_unchanged"], false);
        assert_eq!(report["passed"], false);
        assert_eq!(
            proofs::gate_diagnostics(&report["gate"]),
            json!({"failed_checks":[],"missing_checks":[]})
        );
    }
}

#[test]
fn input_change_diagnostics_retain_added_removed_and_unchanged_observations() {
    let before = BTreeMap::from([
        (
            "removed.lock".into(),
            json!({"bytes":1,"sha256":"old","mode":420}),
        ),
        (
            "unchanged.lock".into(),
            json!({"bytes":2,"sha256":"same","mode":420}),
        ),
    ]);
    let after = BTreeMap::from([
        (
            "added.lock".into(),
            json!({"bytes":3,"sha256":"new","mode":420}),
        ),
        ("unchanged.lock".into(), before["unchanged.lock"].clone()),
    ]);
    let changes = proofs::input_changes(&before, &after);
    assert_eq!(changes.len(), 2);
    assert_eq!(changes["removed.lock"]["before"], before["removed.lock"]);
    assert_eq!(changes["removed.lock"]["before_present"], true);
    assert_eq!(changes["removed.lock"]["after_present"], false);
    assert!(changes["removed.lock"]["after"].is_null());
    assert_eq!(changes["added.lock"]["after"], after["added.lock"]);
    assert_eq!(changes["added.lock"]["before_present"], false);
    assert_eq!(changes["added.lock"]["after_present"], true);
    assert!(changes["added.lock"]["before"].is_null());
    assert!(proofs::input_changes(&before, &before).is_empty());
}

#[test]
fn failed_linux_profile_retains_literals_and_missing_coverage_without_qualifying_27_matches() {
    assert_eq!(
        files::hash(LINUX_PROFILE_GATE),
        "c9a6a561252ba4a7c5c54c9cb738be8d17ac947bc95f21902a9f863b3fd82db1"
    );
    let report: Value = serde_json::from_slice(LINUX_PROFILE_GATE).unwrap();
    let gate = &report["gate"];
    let diagnostics = proofs::gate_diagnostics(gate);
    let literals = gate["checks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["name"] == "literals")
        .unwrap();
    assert_eq!(diagnostics["failed_checks"], json!([literals]));
    assert_eq!(diagnostics["missing_checks"], json!(["coverage"]));
    assert!(proofs::validate_gate(gate, 27).is_err());
    assert_eq!(report["inputs_unchanged"], true);
    assert_eq!(report["passed"], false);
    let behavior = gate["checks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["name"] == "behavior")
        .unwrap();
    assert_eq!(behavior["passed"], true);
    assert_eq!(behavior["detail"], "27/27 recorded cases match");
    // Isolate the missing-check rejection in a private validation model.
    let mut missing_coverage = gate.clone();
    missing_coverage["passed"] = json!(true);
    for row in missing_coverage["checks"].as_array_mut().unwrap() {
        row["passed"] = json!(true);
    }
    assert!(
        proofs::validate_gate(&missing_coverage, 27)
            .unwrap_err()
            .contains("omitted a required check")
    );
    assert_eq!(proofs::UNITS, 33);
    assert_eq!(proofs::CASES, 6239);
}
