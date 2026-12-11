"""Publish a bounded diagnostic result without promoting pending runtime evidence."""
from datetime import datetime, timezone
from pathlib import Path
import hashlib
import json
import stat

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent


def seal(path):
    raw = path.read_bytes()
    return {"bytes": len(raw), "sha256": hashlib.sha256(raw).hexdigest(),
            "mode": stat.S_IMODE(path.stat().st_mode)}


def binding(path):
    return {"path": str(path.relative_to(ROOT)), **seal(path)}


checkpoint_path = OUT / "24-corrected-source-binary-manifest-and-preservation-checkpoint.json"
assert seal(checkpoint_path)["sha256"] == "9f0c492678c4e11976374fd79947f191e5e4b47eb7ba8e95ec6fefae57df854b"
checkpoint = json.loads(checkpoint_path.read_bytes())
assert checkpoint["passed"]
for path, row in checkpoint["source_files"].items():
    assert seal(ROOT / path) == row, path
deadline = json.loads((OUT / "07-four-native-production-deadline-controls-and-executable-custody.json").read_bytes())
skip_path = ROOT / "rust/pipeline/evidence/hosted-4adbd99-provider-skip-coverage-review-20261209/05-all-24-original-provider-skips-and-exact-counterpart-mapping.json"
skip = json.loads(skip_path.read_bytes())
assert skip["review_complete"] and len(skip["all_24_distinct_original_skips"]) == 24
record = {
    "schema": "krds/reviewed-bootstrap-diagnostic-and-native-header-deadline-change@1",
    "recorded_utc": datetime.now(timezone.utc).isoformat(),
    "published_parent": checkpoint["published_parent"],
    "published_parent_run": "https://github.com/thenisaid/krds-ux-writing/actions/runs/48055097531",
    "published_parent_five_complete_jobs_passed": True,
    "actual_external_first_error": {
        "source_head_prefix": "6b8daaf", "deployment": "dpl_FTtjs3Gt7MhNseYFjgpDWpbQE7gy",
        "source": "owner-supplied actual Vercel Build Logs",
        "preceding_command": ["Running \"npm run vercel-build\"",
                              "> krds-rust-vercel-build@0.1.0 vercel-build",
                              "> node bootstrap-loader.mjs ../.."],
        "first_internal_error": "Vercel build bootstrap: Bootstrap byte seal changed: /vercel/path0/vercel.json",
        "outer_error": "Error: [BUILD_UTILS_SPAWN_1] Command \"npm run vercel-build\" exited with 1",
        "failure_boundary": "native input-byte verification before bootstrap tool preparation or Rust compilation",
        "actual_host_config_payload_or_manifest_bytes_obtained": False,
        "which_actual_host_input_changed_or_why_confirmed": False,
    },
    "reviewed_change": {
        "loader": "Print one bounded public-input diagnostic before the original producer. Retain config byte count/SHA256 and reviewed public raw bytes, actual manifest identity and declared config seal, and the separate expected-manifest source anchor. Withhold private, invalid, non-UTF8, oversized and duplicate-key config bytes. Do not read process.env or change native argv, exit propagation or guards.",
        "manifest": "Version only the loader seal in the eleven-input manifest and update the independent pipeline manifest anchor. Preserve all other ten input bytes/seals and the existing ELF.",
        "workflow": "Run disclosure/argv controls plus actual shipped Linux ELF config-mutation refusal and upload its retained execution proof.",
        "native_deadline": "Add the distinct actual Cloudflare pending-header 30000ms control to the existing production-path test, preserving all previous controls, assertions and deadlines.",
    },
    "source_files": checkpoint["source_files"],
    "source_binary_manifest_and_preservation_checkpoint": binding(checkpoint_path),
    "new_fixed_manifest_sha256": "7e727f17249d73fd018ef4e790844951816f0e751ef371d76813f0dc6297dec0",
    "only_changed_manifest_input_seal": "rust/default-build/bootstrap-loader.mjs",
    "other_ten_manifest_input_seals_and_native_ELF_unchanged": True,
    "native_ELF": checkpoint["unchanged_native_ELF"],
    "passing_candidate_commands": checkpoint["passing_corrected_source_commands"],
    "local_Node_controls": {"passed": 9, "failed": 0, "skipped": 1,
                            "skip": "Shipped Linux x64 ELF execution is unavailable on this actual Mac host; the unchanged control is mandatory in the Linux workflow."},
    "normal_input_and_tamper_bootstrap_boundary_tests": {"passed": 7, "failed": 0, "ignored": 0},
    "actual_native_four_deadline_controls": {
        "receipt": binding(OUT / "07-four-native-production-deadline-controls-and-executable-custody.json"),
        "controls": [{key: control[key] for key in ("platform", "configured_deadline_ms", "headers_received", "elapsed_milliseconds")}
                     for control in deadline["controls"]],
        "unchanged_production_source_and_test_bytes_bound_since_actual_execution": True,
        "actual_workerd_header_expiry_qualified_by_these_native_controls": False,
        "fresh_published_head_or_all_current_host_input_equivalence_claimed": False,
    },
    "existing_exact_parent_provider_skip_mapping": {
        "receipt": binding(skip_path), "distinct_original_skips_per_report": 24,
        "actual_fixture_count_per_provider": 253,
        "actual_original_fixture_count": 233, "actual_supplement_count": 20,
        "category_counts": skip["skip_category_counts"],
        "all_24_original_native_facade_rows_in_each_host_full_unit_gate": True,
        "all_skipped_original_provider_wire_counterparts_qualified": False,
        "unexecuted_vendor_fixtures_or_host_construction_controls_not_reclassified_as_passed": True,
        "direct_callback_Node_two_BOM_workerd_one_BOM_and_vendor_dispatch_scopes_distinct": True,
    },
    "previous_exact_parent_fallback_evidence": {
        "lifted_binary_replay": {"passed": 41, "total": 41, "skipped": 0, "original_runtime_fallbacks": 0},
        "official_default_isolated_provider_artifact_originalRuntimeFallbacks": 0,
        "app_original_protected_inputs_unchanged": False,
        "app_qualified_native_protected_inputs_unchanged": True,
        "new_head_full_runtime_fallback_qualification": "pending",
    },
    "preserved_input_and_failure_boundaries": {
        "other_prior_selected_protected_files_unchanged": len(checkpoint["all_other_prior_selected_protected_input_bytes_and_modes_unchanged"]),
        "frozen_upstream_original_blobs_and_modes": 232,
        "original_proof_files": 99, "original_record_count": 6239, "canonical_locks": 67,
        "shared_index": checkpoint["shared_index"],
        "previous_private_publication_index": checkpoint["previous_private_publication_index"],
        "both_indices_preserved_byte_for_byte": True,
        "historical_index_refusals_remain_failed_with_unknown_cause": True,
        "first_compile_and_missing_receipt_failure": binding(OUT / "10-recovered-first-09-compile-and-receipt-failure.json"),
        "first_source_and_actual_shadowed_numeric_disclosure_refusals": binding(OUT / "14-first-source-and-actual-disclosure-refusals.json"),
        "first_owned_checkpoint_count_and_syntax_refusals": [checkpoint["first_expected_input_count_refusal"], checkpoint["first_owned_verifier_syntax_refusal"]],
        "nineteen_prior_archival_limits_and_124_whole_KV_wire_differences_per_host_preserved": True,
        "absent_historical_execution_snapshots_reconstructed_or_retroactively_qualified": False,
    },
    "actual_preview_diagnostic_line_requested_from_owner_yet": False,
    "actual_preview_diagnostic_line_or_provider_input_difference": "pending publication and host evidence",
    "provider_config_account_network_DNS_production_cutover_main_merge_or_original_removal": False,
    "PR_32_remains_draft": True, "whole_migration_complete_or_merge_ready": False,
}
path = OUT / "25-reviewed-diagnostic-and-native-header-deadline-summary.json"
path.open("x").write(json.dumps(record, ensure_ascii=False, indent=2) + "\n")
print(json.dumps({"summary": binding(path), "source_files": len(record["source_files"]),
                  "exact_parent_skip_count": 24, "fresh_head_CI_and_external_preview": "pending"}))
