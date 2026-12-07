//! Same-view pinned diagnostics after an already failed behavior gate.
use crate::{
    files, proofs,
    runner::{Runner, output_json},
    stage,
};
use serde_json::{Value, json};
use std::path::Path;

pub fn failed_behavior(gate: &Value) -> bool {
    gate["checks"].as_array().is_some_and(|checks| {
        checks
            .iter()
            .any(|check| check["name"] == "behavior" && check["passed"] == false)
    })
}

pub fn arguments(proof: &Path) -> crate::Result<Vec<String>> {
    Ok(vec!["diff".into(), files::p(proof)?, "--json".into()])
}

/// Return source integrity only. A diff failure never upgrades its failed
/// gate and never suppresses another independent gate when sources stay exact.
pub fn capture(
    workspace: &Path,
    slot: &proofs::Slot,
    runner: &mut Runner,
    target: &Path,
    index: usize,
) -> bool {
    let before = proofs::snapshot_proof(workspace, slot);
    let guard_before = stage::guarded(workspace);
    let event_index = runner.events.len();
    let observed = (|| -> crate::Result<_> {
        if workspace != Path::new(crate::ORIGINAL_WORKSPACE) {
            return Err(
                "behavior diagnostics require the already exclusive original-path source view"
                    .into(),
            );
        }
        before.as_ref().map_err(Clone::clone)?;
        guard_before.as_ref().map_err(Clone::clone)?;
        let mut command = runner.command(
            "rust-anything",
            &arguments(&workspace.join(&slot.selected_proof))?,
            workspace,
        )?;
        command
            .env("CARGO_TARGET_DIR", target)
            .env("RUSTUP_TOOLCHAIN", crate::RUST_VERSION);
        runner.observe(
            &format!(
                "retained pinned behavior diff after failed gate {}",
                slot.selected_proof
            ),
            &mut command,
        )
    })();
    let parsed = observed
        .as_ref()
        .map_err(Clone::clone)
        .and_then(output_json);
    let after = proofs::snapshot_proof(workspace, slot);
    let guard_after = stage::guarded(workspace);
    let unchanged = before
        .as_ref()
        .is_ok_and(|before| after.as_ref().is_ok_and(|after| before == after))
        && guard_before
            .as_ref()
            .is_ok_and(|before| guard_after.as_ref().is_ok_and(|after| before == after));
    let report = json!({"schema":"krds/failed-behavior-diagnostic@1","proof":slot.selected_proof,
        "qualification":false,"original_failed_gate_unchanged":true,"cargo_target_dir":target,
        "diff":parsed.as_ref().ok(),"parse_error":parsed.as_ref().err(),"process_error":observed.as_ref().err(),
        "process":runner.events.get(event_index),"inputs_unchanged":unchanged,
        "inputs_before":before.as_ref().ok(),"inputs_after":after.as_ref().ok(),
        "input_error":after.as_ref().err(),"guard_error":guard_after.as_ref().err(),
        "changed_proof_inputs":before.as_ref().ok().zip(after.as_ref().ok()).map(|(before,after)| proofs::input_changes(&before.files,&after.files)),
        "changed_guarded_inputs":guard_before.as_ref().ok().zip(guard_after.as_ref().ok()).map(|(before,after)| proofs::input_changes(before,after))});
    let path = runner.out.join(format!("behavior-diff-{}.json", index + 1));
    match files::json(&path, &report) {
        Ok(()) => crate::diagnostics::emit_owned(
            crate::diagnostics::Kind::BehaviorDiff,
            &path,
            &runner.out,
        ),
        Err(error) => crate::diagnostics::emit_retention_error(&path, &error),
    }
    unchanged
}
