use krds_host_profiles::{LINUX_PROOF, MAC_PROOF, Selection, Verification};
use krds_pipeline::{app, proofs};
use std::collections::BTreeMap;

fn model(platform: &str) -> proofs::Plan {
    // Scheduling model only. No original program, source view or gate runs.
    let original = proofs::expected_inventory().unwrap();
    let mac_hash = original
        .proofs
        .iter()
        .find(|proof| proof.proof == MAC_PROOF)
        .unwrap()
        .cases_sha256
        .clone();
    let verification = Verification {
        passed: true,
        mac_cases_sha256: mac_hash.clone(),
        linux_cases_sha256: proofs::LINUX_CASES_SHA256.into(),
        original_capture_sha256: proofs::CAPTURE_SHA256.into(),
        origin_sha256: proofs::ORIGIN_SHA256.into(),
        case_count: 27,
        ok_cases: 26,
        error_cases: 1,
        raw_repeat_matches: true,
        fn_args_and_order_match: true,
        expectations_from_original_only: true,
    };
    let proof = if platform == "macos" {
        MAC_PROOF
    } else {
        LINUX_PROOF
    };
    let selection = Selection {
        platform: platform.into(),
        proof: proof.into(),
        case_path: format!("{proof}/cases.jsonl"),
        cases_sha256: if platform == "macos" {
            mac_hash
        } else {
            proofs::LINUX_CASES_SHA256.into()
        },
        case_count: 27,
        error_cases: 1,
        origin_sha256: proofs::ORIGIN_SHA256.into(),
    };
    let slots = proofs::plan_slots(&original, &verification, &selection).unwrap();
    proofs::Plan {
        inventory_sha256: proofs::INVENTORY_SHA256.into(),
        original,
        verification,
        selection,
        slots,
        original_inputs: Vec::new(),
        selected_inputs: Vec::new(),
        counterpart_inputs: proofs::ProofInputs {
            proof: LINUX_PROOF.into(),
            files: BTreeMap::new(),
        },
        counterpart_required_host: "linux".into(),
        gate_processes_started: 0,
    }
}

#[test]
fn lift_selects_all_27_linux_cases_without_replacing_the_complete_original_matrix() {
    let plan = model("linux");
    let slot = app::validate_lift_profile(&plan).unwrap();
    assert_eq!(slot.original.proof, MAC_PROOF);
    assert_eq!(slot.selected_proof, LINUX_PROOF);
    assert_eq!(slot.cases, 27);
    assert_eq!(slot.error_cases, 1);
    assert_eq!(slot.cases_sha256, proofs::LINUX_CASES_SHA256);
    assert_eq!(plan.slots.len(), 33);
    assert_eq!(
        plan.slots.iter().map(|slot| slot.cases).sum::<usize>(),
        6239
    );
    assert_eq!(plan.gate_processes_started, 0);
    for (original, selected) in plan.original.proofs.iter().zip(&plan.slots) {
        assert_eq!(&selected.original, original);
        if original.proof != MAC_PROOF {
            assert_eq!(selected.selected_proof, original.proof);
            assert_eq!(selected.cases_sha256, original.cases_sha256);
        }
    }
}

#[test]
fn lift_refuses_mac_incomplete_unsealed_or_different_scheduled_inputs() {
    assert!(app::validate_lift_profile(&model("macos")).is_err());
    let plan = model("linux");
    let mut rejected = Vec::new();
    let mut missing = plan.clone();
    missing.slots.pop();
    rejected.push(missing);
    let mut changed = plan.clone();
    changed.inventory_sha256 = "0".repeat(64);
    rejected.push(changed);
    let mut changed = plan.clone();
    changed.verification.fn_args_and_order_match = false;
    rejected.push(changed);
    let mut changed = plan.clone();
    changed.verification.raw_repeat_matches = false;
    rejected.push(changed);
    let mut changed = plan.clone();
    changed.verification.expectations_from_original_only = false;
    rejected.push(changed);
    let mut changed = plan.clone();
    changed.selection.error_cases = 0;
    rejected.push(changed);
    let mut changed = plan.clone();
    changed.gate_processes_started = 1;
    rejected.push(changed);
    let index = plan
        .slots
        .iter()
        .position(|slot| slot.original.proof == MAC_PROOF)
        .unwrap();
    for field in ["proof", "cases", "error", "hash"] {
        let mut changed = plan.clone();
        match field {
            "proof" => changed.slots[index].selected_proof = MAC_PROOF.into(),
            "cases" => changed.slots[index].cases = 26,
            "error" => changed.slots[index].error_cases = 0,
            _ => changed.slots[index].cases_sha256 = changed.verification.mac_cases_sha256.clone(),
        }
        rejected.push(changed);
    }
    for changed in rejected {
        assert!(app::validate_lift_profile(&changed).is_err());
    }
}
