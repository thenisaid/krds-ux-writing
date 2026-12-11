use krds_pipeline::{files, proofs, stage};
use serde_json::json;
use std::{
    fs,
    path::{Path, PathBuf},
};

const TEST_SOURCE: &[u8] =
    include_bytes!("../../native-support/proof/switch-linux-rs/tests/profile/port_tests.rs");
const PROOF: &str = "rust/private-test-source-model";

fn source_model(root: &Path, recorded_workspace: bool) -> proofs::Slot {
    fs::create_dir_all(root.join(PROOF)).unwrap();
    let root = fs::canonicalize(root).unwrap();
    let directory = root.join(PROOF);
    let cases = b"{\"fn\":\"fixture\",\"args\":[],\"ok\":null}\n";
    files::create(&directory.join("cases.jsonl"), cases).unwrap();
    let configured_root = if recorded_workspace {
        Path::new(krds_pipeline::ORIGINAL_WORKSPACE)
    } else {
        &root
    };
    files::json(&directory.join("rust-anything.json"), &json!({
        "schema":"rust-anything/bridge@1","root":configured_root,"unit":"fixture.js","language":"ts","kind":"napi",
        "exports":[{"name":"fixture"}]
    })).unwrap();
    for path in ["Cargo.toml", "Cargo.lock", "src/lib.rs", "src/port.rs"] {
        files::create(&directory.join(path), b"private source model\n").unwrap();
    }
    files::create(&directory.join("tests/profile/port_tests.rs"), TEST_SOURCE).unwrap();
    let original = proofs::Corpus {
        proof: PROOF.into(),
        case_path: format!("{PROOF}/cases.jsonl"),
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
        selected_proof: PROOF.into(),
        case_path: original.case_path.clone(),
        cases_sha256: original.cases_sha256.clone(),
        cases: 1,
        error_cases: 0,
        required_host: "private input-custody model only".into(),
        original,
    }
}

#[test]
fn actual_staged_nested_test_sources_are_sealed_and_any_change_is_visible_to_gate_guards() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("source");
    let slot = source_model(&source, true);
    let staged = tmp.path().join("staged");
    stage::copy_inputs(&source, &staged).unwrap();
    let staged = fs::canonicalize(staged).unwrap();
    let before = proofs::snapshot_proof(&staged, &slot).unwrap();
    let key = before
        .files
        .keys()
        .find(|key| key.replace('\\', "/") == format!("{PROOF}/tests/profile/port_tests.rs"))
        .unwrap()
        .clone();
    assert_eq!(before.files[&key].sha256, files::hash(TEST_SOURCE));
    assert_eq!(before.files[&key].bytes, TEST_SOURCE.len());
    let path = staged.join(PROOF).join("tests/profile/port_tests.rs");
    fs::write(&path, b"changed private test model\n").unwrap();
    let changed = proofs::snapshot_proof(&staged, &slot).unwrap();
    assert_ne!(before, changed);
    assert_eq!(
        proofs::input_changes(&before.files, &changed.files)[&key]["after"]["sha256"],
        files::hash(b"changed private test model\n")
    );
    fs::write(&path, TEST_SOURCE).unwrap();
    assert_eq!(proofs::snapshot_proof(&staged, &slot).unwrap(), before);
    fs::remove_file(path).unwrap();
    let missing = proofs::snapshot_proof(&staged, &slot).unwrap();
    assert_ne!(before, missing);
    assert_eq!(
        proofs::input_changes(&before.files, &missing.files)[&key]["after_present"],
        false
    );
    files::create(
        &staged.join(PROOF).join("tests/profile/port_tests.rs"),
        TEST_SOURCE,
    )
    .unwrap();
    let added_path = PathBuf::from(PROOF).join("tests/deeper/added.rs");
    files::create(&staged.join(&added_path), b"new private source model\n").unwrap();
    let added = proofs::snapshot_proof(&staged, &slot).unwrap();
    assert_ne!(before, added);
    assert_eq!(proofs::input_changes(&before.files, &added.files).len(), 1);
    assert_eq!(
        files::read(&source.join(PROOF).join("tests/profile/port_tests.rs")).unwrap(),
        TEST_SOURCE
    );
}

#[cfg(unix)]
#[test]
fn nested_test_input_tree_refuses_file_and_directory_aliases_without_reading_unowned_bytes() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("source");
    let slot = source_model(&source, false);
    let source = fs::canonicalize(source).unwrap();
    let outside = tmp.path().join("unowned.rs");
    files::create(&outside, b"unowned marker\n").unwrap();
    let test = source.join(PROOF).join("tests/profile/port_tests.rs");
    fs::remove_file(&test).unwrap();
    std::os::unix::fs::symlink(&outside, &test).unwrap();
    assert!(
        proofs::snapshot_proof(&source, &slot)
            .unwrap_err()
            .contains("aliases")
    );
    assert_eq!(files::read(&outside).unwrap(), b"unowned marker\n");
    fs::remove_file(&test).unwrap();
    files::create(&test, TEST_SOURCE).unwrap();
    let tests = source.join(PROOF).join("tests");
    let retained = tmp.path().join("unowned-directory");
    fs::rename(&tests, &retained).unwrap();
    std::os::unix::fs::symlink(&retained, &tests).unwrap();
    assert!(
        proofs::snapshot_proof(&source, &slot)
            .unwrap_err()
            .contains("aliases")
    );
    fs::remove_file(&tests).unwrap();
    files::create(&tests, b"not an ordinary test directory\n").unwrap();
    assert!(
        proofs::snapshot_proof(&source, &slot)
            .unwrap_err()
            .contains("non-directory")
    );
    assert_eq!(
        files::read(&retained.join("profile/port_tests.rs")).unwrap(),
        TEST_SOURCE
    );
}
