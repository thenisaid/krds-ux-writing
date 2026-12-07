use krds_pipeline::{files, proofs, stage};
use serde_json::Value;
use std::{collections::BTreeSet, fs, path::Path};

const BUILD_CONFIG: &str = "rust/web-product/tooling/build-check/rust-anything.json";
const BUILD_ROOT: &str = "rust/web-product/tooling/characterization/build";
const INVENTORY: &[u8] = include_bytes!("../proofs/original-inventory.json");

fn source_model(root: &Path) {
    // Read immutable data only. No original program, gate or replay runs.
    let published = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let origin: Value = serde_json::from_slice(
        &files::read(&published.join(krds_host_profiles::ORIGIN_PATH)).unwrap(),
    )
    .unwrap();
    let mut inputs = BTreeSet::from([
        krds_host_profiles::ORIGIN_PATH.to_owned(),
        BUILD_CONFIG.to_owned(),
    ]);
    for (path, _) in stage::SEALED_SOURCE_INPUTS {
        inputs.insert((*path).to_owned());
    }
    for row in origin["sources"].as_array().unwrap() {
        inputs.insert(row["path"].as_str().unwrap().to_owned());
    }
    for field in ["mac", "linux", "capture", "staging", "metadata"] {
        inputs.insert(origin[field]["path"].as_str().unwrap().to_owned());
    }
    inputs.insert(
        origin["metadata"]["source_fingerprint_inherited_from"]
            .as_str()
            .unwrap()
            .to_owned(),
    );
    for relative in inputs {
        files::copy(&published.join(&relative), &root.join(relative)).unwrap();
    }
}

#[test]
fn actual_staged_selection_restores_profile_custody_and_recorded_build_source() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("source");
    source_model(&source);
    let excluded = [
        "rust/pipeline/evidence/unrelated/report.json",
        "rust/pipeline/evidence/hosted-originals-20261207/extra.json",
        "rust/pipeline/evidence/hosted-originals-20261207/.env",
        "rust/pipeline/evidence/hosted-originals-20261207/.git-credentials",
        "rust/pipeline/evidence/hosted-originals-20261207/node_modules/index.js",
        "rust/web-product/tooling/characterization/build/.env.local",
        "rust/web-product/tooling/characterization/build/extra.json",
        "rust/web-product/tooling/characterization/build/target/cache",
        "rust/web-product/tooling/target/cache",
        "rust/other/build/index.ts",
    ];
    for relative in excluded {
        files::create(&source.join(relative), b"excluded input marker\n").unwrap();
    }
    let selected = stage::inputs(&source).unwrap();
    for (path, expected) in stage::SEALED_SOURCE_INPUTS {
        assert_eq!(selected[*path]["sha256"], *expected);
    }
    for path in excluded {
        assert!(
            !selected.contains_key(path),
            "unexpected input selected: {path}"
        );
    }
    assert_eq!(selected[BUILD_ROOT]["kind"], "directory");
    let destination = tmp.path().join("staged");
    let report = stage::copy_inputs(&source, &destination).unwrap();
    for (path, expected) in stage::SEALED_SOURCE_INPUTS {
        assert_eq!(report["source_files"][*path]["sha256"], *expected);
        assert_eq!(
            files::hash(&files::read(&destination.join(path)).unwrap()),
            *expected
        );
    }
    for path in excluded {
        assert!(!destination.join(path).exists());
    }
    let relocated: Value =
        serde_json::from_slice(&files::read(&destination.join(BUILD_CONFIG)).unwrap()).unwrap();
    let original_root = fs::canonicalize(relocated["root"].as_str().unwrap()).unwrap();
    assert_eq!(
        original_root,
        fs::canonicalize(destination.join(BUILD_ROOT)).unwrap()
    );
    assert!(original_root.join("index.ts").is_file());
    assert!(original_root.join("reference.cjs").is_file());
    if matches!(std::env::consts::OS, "macos" | "linux") {
        let custody = krds_host_profiles::verify(&destination).unwrap();
        assert!(custody.passed && custody.fn_args_and_order_match && custody.raw_repeat_matches);
        assert_eq!(custody.case_count, 27);
        assert_eq!(custody.error_cases, 1);
    } else {
        assert!(
            krds_host_profiles::select(&destination, std::env::consts::OS)
                .unwrap_err()
                .contains("unsupported")
        );
    }
    assert!(stage::copy_inputs(&source, &destination).is_err());
    for (path, expected) in stage::SEALED_SOURCE_INPUTS {
        assert_eq!(
            files::hash(&files::read(&destination.join(path)).unwrap()),
            *expected
        );
    }
}

#[test]
fn missing_or_changed_sealed_inputs_fail_before_creating_any_output() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("source");
    source_model(&source);
    for (path, expected) in stage::SEALED_SOURCE_INPUTS {
        let input = source.join(path);
        let bytes = files::read(&input).unwrap();
        fs::remove_file(&input).unwrap();
        let output = tmp.path().join("missing-output");
        let error = stage::copy_inputs(&source, &output).unwrap_err();
        assert!(error.contains(*path) && error.contains(*expected));
        assert!(!output.exists());
        files::create(&input, &bytes).unwrap();
        fs::write(&input, b"altered source model\n").unwrap();
        let output = tmp.path().join("changed-output");
        let error = stage::copy_inputs(&source, &output).unwrap_err();
        assert!(error.contains(*path) && error.contains(*expected));
        assert!(error.contains(&files::hash(b"altered source model\n")));
        assert!(!output.exists());
        fs::write(input, bytes).unwrap();
    }
}

#[test]
fn required_source_paths_refuse_directory_and_symlink_substitutions() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("source");
    source_model(&source);
    let path = stage::SEALED_SOURCE_INPUTS[0].0;
    let input = source.join(path);
    let bytes = files::read(&input).unwrap();
    fs::remove_file(&input).unwrap();
    fs::create_dir(&input).unwrap();
    assert!(
        stage::inputs(&source)
            .unwrap_err()
            .contains("ordinary files")
    );
    fs::remove_dir(&input).unwrap();
    files::create(&input, &bytes).unwrap();
    #[cfg(unix)]
    {
        let outside = tmp.path().join("unowned.asset");
        files::create(&outside, b"unowned marker\n").unwrap();
        fs::remove_file(&input).unwrap();
        std::os::unix::fs::symlink(&outside, &input).unwrap();
        assert!(
            stage::inputs(&source)
                .unwrap_err()
                .contains("source symlink")
        );
        assert_eq!(files::read(&outside).unwrap(), b"unowned marker\n");
        fs::remove_file(&input).unwrap();
        files::create(&input, &bytes).unwrap();
        let evidence = source.join("rust/pipeline/evidence");
        let retained = source.join("rust/pipeline/retained-model");
        fs::rename(&evidence, &retained).unwrap();
        std::os::unix::fs::symlink(&retained, &evidence).unwrap();
        assert!(
            stage::inputs(&source)
                .unwrap_err()
                .contains("source symlink")
        );
    }
}

#[test]
fn byte_seal_rejection_reports_exact_original_and_consumed_checkout_hashes() {
    proofs::verify_inventory_seal(INVENTORY).unwrap();
    let mut converted = Vec::new();
    for byte in INVENTORY {
        if *byte == b'\n' {
            converted.push(b'\r');
        }
        converted.push(*byte);
    }
    let consumed = files::hash(&converted);
    assert_eq!(
        consumed,
        "2531691316f02265c6f880afd82bdbaca9dccb5bc8cc54f4cb3c2d1a8ccc845b"
    );
    let error = proofs::verify_inventory_seal(&converted).unwrap_err();
    assert!(error.starts_with("original inventory seal changed"));
    assert!(error.contains(proofs::INVENTORY_SHA256));
    assert!(error.contains(&consumed));
    assert!(error.contains(&converted.len().to_string()));
    assert_eq!(files::hash(INVENTORY), proofs::INVENTORY_SHA256);
}
