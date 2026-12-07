use krds_host_profiles::{LINUX_PROOF, MAC_PROOF, Selection, Verification};
use krds_pipeline::{files, proofs};
use serde_json::{Value, json};
use std::fs;

fn verified() -> Verification {
    let original = proofs::expected_inventory().unwrap();
    Verification {
        passed: true,
        mac_cases_sha256: original
            .proofs
            .iter()
            .find(|p| p.proof == MAC_PROOF)
            .unwrap()
            .cases_sha256
            .clone(),
        linux_cases_sha256: proofs::LINUX_CASES_SHA256.into(),
        original_capture_sha256: proofs::CAPTURE_SHA256.into(),
        origin_sha256: proofs::ORIGIN_SHA256.into(),
        case_count: 27,
        ok_cases: 26,
        error_cases: 1,
        raw_repeat_matches: true,
        fn_args_and_order_match: true,
        expectations_from_original_only: true,
    }
}

fn selection(platform: &str) -> Selection {
    let verified = verified();
    let (proof, hash) = if platform == "macos" {
        (MAC_PROOF, verified.mac_cases_sha256)
    } else {
        (LINUX_PROOF, verified.linux_cases_sha256)
    };
    Selection {
        platform: platform.into(),
        proof: proof.into(),
        case_path: format!("{proof}/cases.jsonl"),
        cases_sha256: hash,
        case_count: 27,
        error_cases: 1,
        origin_sha256: proofs::ORIGIN_SHA256.into(),
    }
}

#[test]
fn both_profile_schedules_keep_every_original_slot_and_all_6239_cases() {
    let original = proofs::expected_inventory().unwrap();
    for platform in ["macos", "linux"] {
        // Scheduling models only; no legacy function or cross-host gate runs.
        let selected = selection(platform);
        let slots = proofs::plan_slots(&original, &verified(), &selected).unwrap();
        assert_eq!(slots.len(), 33);
        assert_eq!(slots.iter().map(|s| s.cases).sum::<usize>(), 6239);
        let mut replacements = 0;
        for (old, slot) in original.proofs.iter().zip(&slots) {
            assert_eq!(&slot.original, old);
            assert_eq!(slot.cases, old.cases);
            assert_eq!(slot.error_cases, old.error_cases);
            if old.proof == MAC_PROOF {
                assert_eq!(slot.selected_proof, selected.proof);
                assert_eq!(slot.case_path, selected.case_path);
                assert_eq!(slot.cases_sha256, selected.cases_sha256);
                assert_eq!(slot.cases, 27);
                assert_eq!(slot.error_cases, 1);
                assert_eq!(slot.required_host, platform);
                replacements += usize::from(slot.selected_proof != old.proof);
            } else {
                assert_eq!(slot.selected_proof, old.proof);
                assert_eq!(slot.case_path, old.case_path);
                assert_eq!(slot.cases_sha256, old.cases_sha256);
            }
        }
        assert_eq!(replacements, usize::from(platform == "linux"));
    }
}

#[test]
fn original_inventory_rejects_missing_extra_duplicate_changed_or_supplemental_slots() {
    let original = proofs::expected_inventory().unwrap();
    let mut missing = original.clone();
    missing.proofs.pop();
    assert!(proofs::validate_original(&missing).is_err());
    let mut extra = original.clone();
    extra.proofs.push(original.proofs[0].clone());
    assert!(proofs::validate_original(&extra).is_err());
    let mut duplicate = original.clone();
    duplicate.proofs[1].proof = duplicate.proofs[0].proof.clone();
    duplicate.proofs[1].case_path = duplicate.proofs[0].case_path.clone();
    assert!(proofs::validate_original(&duplicate).is_err());
    for field in ["hash", "count", "source"] {
        let mut changed = original.clone();
        match field {
            "hash" => changed.proofs[0].cases_sha256 = "0".repeat(64),
            "count" => changed.proofs[0].cases -= 1,
            _ => changed.proofs[0].unit = "different-original.js".into(),
        }
        assert!(proofs::validate_original(&changed).is_err());
    }
    let switch = original
        .proofs
        .iter()
        .find(|p| p.proof == MAC_PROOF)
        .unwrap()
        .clone();
    let mut supplemental = original;
    supplemental.proofs = vec![switch];
    supplemental.units = 1;
    supplemental.cases = 27;
    assert!(proofs::validate_original(&supplemental).is_err());
}

#[test]
fn selection_rejects_wrong_proof_hash_profile_count_and_lost_original_custody() {
    let original = proofs::expected_inventory().unwrap();
    for field in [
        "proof", "path", "hash", "count", "error", "origin", "platform",
    ] {
        let mut selected = selection("linux");
        match field {
            "proof" => selected.proof = MAC_PROOF.into(),
            "path" => selected.case_path = format!("{MAC_PROOF}/cases.jsonl"),
            "hash" => selected.cases_sha256 = "0".repeat(64),
            "count" => selected.case_count = 26,
            "error" => selected.error_cases = 0,
            "origin" => selected.origin_sha256 = "0".repeat(64),
            _ => selected.platform = "windows".into(),
        }
        assert!(proofs::plan_slots(&original, &verified(), &selected).is_err());
    }
    for field in ["capture", "linux", "repeat", "args", "oracle", "error"] {
        let mut custody = verified();
        match field {
            "capture" => custody.original_capture_sha256 = "0".repeat(64),
            "linux" => custody.linux_cases_sha256 = "0".repeat(64),
            "repeat" => custody.raw_repeat_matches = false,
            "args" => custody.fn_args_and_order_match = false,
            "oracle" => custody.expectations_from_original_only = false,
            _ => custody.error_cases = 0,
        }
        assert!(proofs::plan_slots(&original, &custody, &selection("linux")).is_err());
    }
}

#[test]
fn actual_host_api_refuses_wrong_os_before_reading_any_profile_input() {
    let tmp = tempfile::tempdir().unwrap();
    let absent = tmp.path().join("absent-source");
    assert!(
        krds_host_profiles::select(&absent, "windows")
            .unwrap_err()
            .contains("unsupported")
    );
    let other = if std::env::consts::OS == "linux" {
        "macos"
    } else {
        "linux"
    };
    assert!(
        krds_host_profiles::select(&absent, other)
            .unwrap_err()
            .contains("execution OS")
    );
    assert!(!absent.exists());
}

#[test]
fn read_only_plan_retains_incomplete_inventory_rejection_without_executing_a_proof() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("incomplete-source");
    let out = tmp.path().join("plan-report");
    fs::create_dir(&source).unwrap();
    let error = krds_pipeline::cli::run(&[
        "proof-plan".into(),
        "--source".into(),
        source.to_str().unwrap().into(),
        "--out".into(),
        out.to_str().unwrap().into(),
    ])
    .unwrap_err();
    assert!(error.contains("33-unit/6239-case"));
    let observed: Value =
        serde_json::from_slice(&files::read(&out.join("original-proof-inventory.json")).unwrap())
            .unwrap();
    assert_eq!(observed["inventory"]["units"], 0);
    assert_eq!(observed["inventory"]["cases"], 0);
    let report: Value =
        serde_json::from_slice(&files::read(&out.join("proof-plan.json")).unwrap()).unwrap();
    assert_eq!(report["qualification"], false);
    assert_eq!(report["gate_processes_started"], 0);
    assert!(report["plan"].is_null());
    assert_eq!(report["error"], error);
    assert!(!out.join("commands.json").exists());
    assert_eq!(fs::read_dir(source).unwrap().count(), 0);
}

fn gate(cases: usize) -> Value {
    json!({"passed":true,"checks":proofs::GATE_CHECKS.iter().map(|name| {
        json!({"name":name,"passed":true,"detail":if *name == "behavior" {
            format!("{cases}/{cases} recorded cases match")
        } else { "pinned check passes in this validation model".into() }})
    }).collect::<Vec<_>>()})
}

#[test]
fn gate_validation_requires_every_check_and_every_selected_record() {
    let passing = gate(27);
    proofs::validate_gate(&passing, 27).unwrap();
    assert!(proofs::validate_gate(&passing, 6239).is_err());
    for field in [
        "missing",
        "duplicate",
        "failed",
        "incomplete",
        "subset",
        "total",
    ] {
        let mut invalid = passing.clone();
        match field {
            "missing" => {
                invalid["checks"].as_array_mut().unwrap().remove(0);
            }
            "duplicate" => {
                let first = invalid["checks"][0].clone();
                invalid["checks"].as_array_mut().unwrap().push(first);
            }
            "failed" => invalid["checks"][0]["passed"] = json!(false),
            "incomplete" => invalid["complete"] = json!(false),
            "subset" => {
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
        assert!(proofs::validate_gate(&invalid, 27).is_err());
    }
}

#[test]
fn selected_source_snapshot_rejects_missing_inputs_case_changes_and_aliases() {
    let tmp = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(tmp.path()).unwrap();
    let proof = "rust/private-input-model";
    let directory = root.join(proof);
    fs::create_dir_all(directory.join("src")).unwrap();
    let bytes = b"{\"fn\":\"fixture\",\"args\":[],\"ok\":null}\n";
    files::create(&directory.join("cases.jsonl"), bytes).unwrap();
    files::json(&directory.join("rust-anything.json"), &json!({
        "schema":"rust-anything/bridge@1","root":root,"unit":"fixture.js","language":"ts","kind":"napi",
        "exports":[{"name":"fixture"}]
    })).unwrap();
    for path in ["Cargo.toml", "Cargo.lock", "src/lib.rs", "src/port.rs"] {
        files::create(&directory.join(path), b"owned source metadata model\n").unwrap();
    }
    let original = proofs::Corpus {
        proof: proof.into(),
        case_path: format!("{proof}/cases.jsonl"),
        cases: 1,
        error_cases: 0,
        case_bytes: bytes.len(),
        cases_sha256: files::hash(bytes),
        unit: "fixture.js".into(),
        language: "ts".into(),
        kind: "napi".into(),
        exports: vec!["fixture".into()],
    };
    let slot = proofs::Slot {
        original: original.clone(),
        selected_proof: proof.into(),
        case_path: original.case_path.clone(),
        cases_sha256: original.cases_sha256.clone(),
        cases: 1,
        error_cases: 0,
        required_host: "metadata model only".into(),
    };
    let before = proofs::snapshot_proof(&root, &slot).unwrap();
    fs::remove_file(directory.join("cases.jsonl")).unwrap();
    assert!(proofs::snapshot_proof(&root, &slot).is_err());
    files::create(&directory.join("cases.jsonl"), bytes).unwrap();
    fs::write(
        directory.join("cases.jsonl"),
        b"{\"fn\":\"fixture\",\"args\":[1],\"ok\":null}\n",
    )
    .unwrap();
    assert!(proofs::snapshot_proof(&root, &slot).is_err());
    fs::write(directory.join("cases.jsonl"), bytes).unwrap();
    fs::remove_file(directory.join("src/port.rs")).unwrap();
    assert!(proofs::snapshot_proof(&root, &slot).is_err());
    files::create(
        &directory.join("src/port.rs"),
        b"owned source metadata model\n",
    )
    .unwrap();
    assert_eq!(proofs::snapshot_proof(&root, &slot).unwrap(), before);
    #[cfg(unix)]
    {
        let outside = root.join("outside-case.asset");
        files::create(&outside, bytes).unwrap();
        fs::remove_file(directory.join("cases.jsonl")).unwrap();
        std::os::unix::fs::symlink(&outside, directory.join("cases.jsonl")).unwrap();
        assert!(proofs::snapshot_proof(&root, &slot).is_err());
        assert_eq!(fs::read(&outside).unwrap(), bytes);
    }
}
