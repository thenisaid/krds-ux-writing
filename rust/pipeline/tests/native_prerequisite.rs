use krds_pipeline::{files, native_prerequisite as native, proofs, runner::Runner};
use serde_json::json;
use std::{fs, path::Path};

const CONTRACT_INPUTS: &[(&str, &[u8])] = &[
    (
        native::MANIFEST,
        include_bytes!("../../native-support/Cargo.toml"),
    ),
    (
        "rust/native-support/Cargo.lock",
        include_bytes!("../../native-support/Cargo.lock"),
    ),
    (
        "rust/native-support/proof/owl-error-rs/src/port.rs",
        include_bytes!("../../native-support/proof/owl-error-rs/src/port.rs"),
    ),
    (
        "rust/native-support/proof/owl-json-rs/src/port.rs",
        include_bytes!("../../native-support/proof/owl-json-rs/src/port.rs"),
    ),
    (
        "rust/native-support/reference/native-owl-json.rs",
        include_bytes!("../../native-support/reference/native-owl-json.rs"),
    ),
];

fn contract_model(root: &Path) {
    for (name, bytes) in CONTRACT_INPUTS {
        files::create(&root.join(name), bytes).unwrap();
    }
    files::create(
        &root.join("rust/native-support/src/inert-model.rs"),
        b"// input custody model; never compiled\n",
    )
    .unwrap();
}

#[test]
fn owl_prerequisite_matches_only_the_two_actual_process_ports_and_refuses_source_contract_changes()
{
    let inventory = proofs::expected_inventory().unwrap();
    let required: Vec<_> = inventory
        .proofs
        .iter()
        .filter(|corpus| {
            native::required(&proofs::Slot {
                original: (*corpus).clone(),
                selected_proof: corpus.proof.clone(),
                case_path: corpus.case_path.clone(),
                cases_sha256: corpus.cases_sha256.clone(),
                cases: corpus.cases,
                error_cases: corpus.error_cases,
                required_host: "source model".into(),
            })
        })
        .map(|corpus| corpus.proof.as_str())
        .collect();
    assert_eq!(required, native::OWL_PROOFS);
    let tmp = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(tmp.path()).unwrap();
    contract_model(&root);
    let before = native::source_inputs(&root).unwrap();
    assert!(before.contains_key("rust/native-support/src/inert-model.rs"));
    for (name, bytes) in CONTRACT_INPUTS {
        let path = root.join(name);
        fs::remove_file(&path).unwrap();
        assert!(
            native::source_inputs(&root).is_err(),
            "accepted missing {name}"
        );
        files::create(&path, bytes).unwrap();
        if *name != "rust/native-support/Cargo.lock" {
            fs::write(&path, b"changed source contract\n").unwrap();
            let error = native::source_inputs(&root).unwrap_err();
            assert!(
                error.contains(name) && error.contains("expected SHA-256"),
                "{error}"
            );
            fs::write(path, bytes).unwrap();
        }
    }
    assert_eq!(native::source_inputs(&root).unwrap(), before);
}

#[test]
fn native_build_pins_the_declared_binary_locked_toolchain_and_owned_target_without_running_in_live_source()
 {
    let tmp = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(tmp.path()).unwrap();
    let mut runner = Runner::new(&root.join("output"), None).unwrap();
    let target = runner.out.join("unique-native-target");
    let args = native::build_arguments(&root, &target).unwrap();
    assert_eq!(
        args,
        vec![
            "+1.99.1",
            "build",
            "--locked",
            "--release",
            "--manifest-path",
            root.join(native::MANIFEST).to_str().unwrap(),
            "--bin",
            "krds-native-support",
            "--target-dir",
            target.to_str().unwrap()
        ]
    );
    assert!(native::prepare(&root, &mut runner).is_err());
    assert!(runner.events.is_empty());
    assert!(!root.join(native::INSTALLED).exists());
    assert!(!runner.out.join("owl-native-prerequisite").exists());
}

#[test]
fn exact_inert_byte_copy_preserves_identity_and_refuses_a_changed_produced_file_before_output() {
    let tmp = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(tmp.path()).unwrap();
    contract_model(&root);
    let produced = root.join("inert-produced.model");
    let bytes = b"inert byte-custody model; never executed or qualified\n";
    files::create(&produced, bytes).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&produced, fs::Permissions::from_mode(0o751)).unwrap();
    }
    let expected = native::identity(&produced).unwrap();
    fs::write(&produced, b"changed private model\n").unwrap();
    assert!(native::install(&root, &produced, &expected).is_err());
    assert!(!root.join("rust/native-support/target").exists());
    fs::write(&produced, bytes).unwrap();
    let installed = native::install(&root, &produced, &expected).unwrap();
    assert_eq!(installed["path"], json!(root.join(native::INSTALLED)));
    for field in ["bytes", "sha256", "mode"] {
        assert_eq!(installed[field], expected[field]);
    }
    assert_eq!(files::read(&root.join(native::INSTALLED)).unwrap(), bytes);
    assert_eq!(native::identity(&produced).unwrap(), expected);
    assert!(native::native_image(bytes, std::env::consts::OS, std::env::consts::ARCH).is_err());
    assert!(native::install(&root, &produced, &expected).is_err());
    fs::write(root.join(native::INSTALLED), b"changed installed model\n").unwrap();
    assert_ne!(
        native::identity(&root.join(native::INSTALLED)).unwrap(),
        installed
    );
}

#[cfg(unix)]
#[test]
fn native_source_and_output_aliases_modes_and_unknown_target_collisions_are_refused() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let tmp = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(tmp.path()).unwrap();
    contract_model(&root);
    let produced = root.join("inert-produced.model");
    files::create(&produced, b"private inert model\n").unwrap();
    fs::set_permissions(&produced, fs::Permissions::from_mode(0o751)).unwrap();
    let expected = native::identity(&produced).unwrap();
    fs::set_permissions(&produced, fs::Permissions::from_mode(0o750)).unwrap();
    assert!(native::install(&root, &produced, &expected).is_err());
    fs::set_permissions(&produced, fs::Permissions::from_mode(0o751)).unwrap();
    let outside = root.join("outside-owned-marker");
    files::create(&outside, b"unconsumed marker\n").unwrap();
    let manifest = root.join(native::MANIFEST);
    let saved = files::read(&manifest).unwrap();
    fs::remove_file(&manifest).unwrap();
    symlink(&outside, &manifest).unwrap();
    assert!(native::source_inputs(&root).is_err());
    assert!(native::install(&root, &produced, &expected).is_err());
    fs::remove_file(&manifest).unwrap();
    files::create(&manifest, &saved).unwrap();
    let target = root.join("rust/native-support/target");
    symlink(&outside, &target).unwrap();
    assert!(native::install(&root, &produced, &expected).is_err());
    assert_eq!(files::read(&outside).unwrap(), b"unconsumed marker\n");
    fs::remove_file(&target).unwrap();
    fs::create_dir(&target).unwrap();
    files::create(&target.join("unknown"), b"existing output marker\n").unwrap();
    assert!(native::install(&root, &produced, &expected).is_err());
    assert_eq!(
        files::read(&target.join("unknown")).unwrap(),
        b"existing output marker\n"
    );
    let alias = root.join("aliased-produced.model");
    symlink(&produced, &alias).unwrap();
    assert!(native::identity(&alias).is_err());
}

#[test]
fn native_image_identity_rejects_wrong_architecture_scripts_and_other_platforms() {
    for (host, arch, magic, machine) in [
        ("linux", "x86_64", b"\x7fELF\x02\x01".as_slice(), [62, 0]),
        ("linux", "aarch64", b"\x7fELF\x02\x01".as_slice(), [183, 0]),
    ] {
        let mut header = vec![0; 64];
        header[..magic.len()].copy_from_slice(magic);
        header[18..20].copy_from_slice(&machine);
        assert!(native::native_image(&header, host, arch).is_ok());
        assert!(native::native_image(&header, host, "i686").is_err());
        assert!(native::native_image(&header, "macos", arch).is_err());
        assert!(native::native_image(&header[..20], host, arch).is_err());
    }
    for bytes in [b"#!/bin/sh\nexit 0\n".as_slice(), b"\0asm\x01\0\0\0", b"MZ"] {
        assert!(native::native_image(bytes, std::env::consts::OS, std::env::consts::ARCH).is_err());
    }
}
