"""Close complete bounded custody; preserve all earlier failed source epochs."""
import json
import os
from pathlib import Path
import runpy
import stat

globals().update(runpy.run_path(str(Path(__file__).with_name("00-corrected-native-method-common.py"))))
baseline_path = OUT / "01-frozen-corrected-source-originals-and-five-indices.json"
preparation_path = OUT / "02-private-probe-lock-and-full-dependency-graph-custody.json"
build_path = OUT / "03-corrected-source-probe-build-and-binary-custody.json"
execution_path = OUT / "04-actual-corrected-native-method-execution-custody.json"
comparison_path = OUT / "05-corrected-method-comparison-and-scoped-result-qualification.json"
baseline, preparation, build, execution, comparison = [load(path) for path in
    (baseline_path, preparation_path, build_path, execution_path, comparison_path)]
v = Verifier()
current_after = v.rows(baseline["all_407_current_expected_source_rows_before"])
original_after = v.rows(baseline["all_178_original_reference_rows_before"])
upstream_after = v.rows(baseline["all_232_upstream_rows_before"])
indices_after = {name: v.check(row["path"], row) for name, row in baseline["all_five_raw_indices_before"].items()}
inventory_path = absolute(preparation["complete_source_dependency_inventory"]["path"])
v.check(inventory_path, preparation["complete_source_dependency_inventory"])
inventory = load(inventory_path)
source_files_after = v.rows(inventory["all_frozen_source_and_probe_files"])
registry_files_after = v.rows(inventory["all_5618_unchanged_registry_dependency_file_identities"])
for package_id, row in inventory["all_125_exact_registry_package_manifest_and_graph_records"].items():
    assert row["manifest"]["path"] == row["package"]["manifest_path"]
    v.check(row["manifest"]["path"], row["manifest"])
v.rows(baseline["all_19_reused_literal_inputs"])
v.check(baseline["reused_exact_native_input_pack"]["path"], baseline["reused_exact_native_input_pack"])
for row in baseline["actual_pinned_compiler_binary_inputs"].values():
    v.check(row["path"], row)
for row in baseline["retained_compiler_binary_copies"].values():
    v.check(row["path"], row)
v.rows(baseline["resolved_compiler_library_inputs"])
binary = v.check(execution["actual_consumed_executable"]["path"], execution["actual_consumed_executable"])
old_delivery_path = absolute(baseline["old_failed_delivery"]["path"])
old_companion_path = absolute(baseline["old_failed_companion"]["path"])
old_delivery = load(old_delivery_path)
v.check(old_delivery_path, baseline["old_failed_delivery"])
v.check(old_companion_path, baseline["old_failed_companion"])
old_owned_after = [v.check(row["path"], row) for row in old_delivery["complete_new_owned_inventory_before_this_delivery_and_its_runner_streams"]]
old_binary = v.check(old_delivery["actual_consumed_native_executable_after_exact"]["path"], old_delivery["actual_consumed_native_executable_after_exact"])
old_target = [v.check(row["path"], row) for row in old_delivery["dedicated_isolated_target_retained_without_duplicate_materialization"]]
for row in old_delivery["both_previous_10_11_host_control_deliveries_exact"].values():
    v.check(row["path"], row)
for row in old_delivery["both_previous_11_12_skip_diagnostic_deliveries_exact"].values():
    v.check(row["path"], row)
for row in old_delivery["both_previous_36_37_complete_Mac_Linux_browser_deliveries_exact"].values():
    v.check(row["path"], row)
v.check("bootstrap/bootstrap-manifest.json", baseline["unchanged_bootstrap_manifest"])
preservation_table = dump("06-complete-final-corrected-source-and-protected-input-preservation.json", {
    "schema": "krds/complete-corrected-native-method-input-preservation@1",
    "all_407_current_rows_after": current_after, "all_178_original_reference_rows_after": original_after,
    "all_232_upstream_rows_after": upstream_after, "all_five_indices_after": indices_after,
    "all_frozen_source_and_probe_files_after": source_files_after,
    "complete_registry_inventory_rechecked_exact_count": len(registry_files_after),
    "complete_registry_inventory_identity": preparation["complete_source_dependency_inventory"],
    "all_prior_owned_inventory_rechecked_exact_count": len(old_owned_after),
    "prior_owned_inventory_identity": baseline["old_failed_delivery"],
    "complete_old_target_rechecked_exact_count": len(old_target), "old_actual_consumed_binary_after": old_binary,
    "new_actual_consumed_binary_after": binary})
readable_lines = ["# Corrected native method qualification", "",
    "This separate working-source epoch executes the retained 19 literal string-method inputs through actual ApiEngine::scenario for both profiles and both repeats. No Node control, original callback, provider request or primary original-record test is rerun.", "",
    "Consumed port SHA256: " + baseline["working_port_sha256"] + ". Published parent " + HEAD + " remains a separate source version with the older port.", "",
    "Actual calls: 76; repeat pairs: 38. Newly matched constructor pairs: " + str(comparison["resolved_new_epoch_constructor_pairs"]) + "; newly matched Vercel normalized POST/OPTIONS pairs: " + str(comparison["resolved_new_epoch_Vercel_normalization_pairs"]) + ". Remaining mismatches: " + str(len(comparison["all_actual_remaining_mismatches"])) + ".", "",
    "The rejected GET/HEAD variants return an exact typed Err String with TypeError prefix and the retained Node message. Err returns provide no effect vector or physical JavaScript Error object. Accepted controls return complete actual responses/effects; Cloudflare still selects OPTIONS from the raw spelling. PATCH/custom preservation is source bound and agrees with retained Node methods and native output comparisons.", "",
    "All 407 current rows, 178 original/reference rows, 232 upstream files and five raw indices are preserved. Old consumed binaries/targets and the prior 6bf01060 delivery/be7f4234 companion remain unchanged with their eight admission and four Vercel failures still failed. All 24 wire skips, 19 archival limits and missing historical snapshots remain unqualified.", "",
    "The bounded typed-result qualification is " + ("passing" if comparison["bounded_19_string_method_typed_result_qualification_passed"] else "failing") + ". This establishes neither provider dispatch, physical Error/reader/wire identity, KV-bearing runtime behavior nor fresh published-head hosted qualification.", "",
]
readable = emit(OUT / "07-corrected-native-method-qualification.md", "\n".join(readable_lines).encode())
command_ledger = {}
for path in sorted((OUT / "commands").glob("*.json")):
    row = load(path)
    for field in ("stdout", "stderr"):
        v.check(row[field]["path"], row[field])
    if row.get("stdin") is not None:
        v.check(row["stdin"]["path"], row["stdin"])
    command_ledger[path.name] = {"receipt": v.identity(path), "record": row}
build_commands = [row for row in command_ledger.values() if row["record"]["kind"] == "authorized_private_probe_build"]
native_commands = [row for row in command_ledger.values() if row["record"]["kind"] == "authorized_binding_free_native_probe_execution"]
assert len(build_commands) == len(native_commands) == 1
owned_inventory = []
symlinks = []
for directory, names, files in os.walk(OUT, followlinks=False):
    names.sort()
    files.sort()
    for name in names + files:
        path = Path(directory) / name
        info = path.lstat()
        if stat.S_ISLNK(info.st_mode):
            symlinks.append({"path": str(path.relative_to(ROOT)), "mode": info.st_mode & 0o7777, "target": os.readlink(path)})
        elif stat.S_ISREG(info.st_mode):
            owned_inventory.append(v.identity(path))
owned_inventory.sort(key=lambda row: row["path"])
target_inventory = [row for row in owned_inventory if row["path"].startswith(str(TARGET.relative_to(ROOT)) + "/")]
assert target_inventory
v.finish()
owned_seal = dump("06-complete-owned-command-stream-and-dedicated-target-inventory.json", {
    "schema": "krds/complete-corrected-native-method-owned-inventory@1", "files": owned_inventory,
    "symlinks": symlinks, "entries": len(owned_inventory), "bytes": sum(row["bytes"] for row in owned_inventory),
    "complete_completed_commands": command_ledger,
    "dedicated_target_entries": len(target_inventory), "dedicated_target_bytes": sum(row["bytes"] for row in target_inventory),
    "final_06_and_08_command_streams_are_sealed_separately_after_their_completion": True})
report = dump("06-final-bounded-corrected-native-method-delivery.json", {
    "schema": "krds/final-bounded-corrected-native-method-delivery@1", "recorded_utc": utc(),
    "task_id": TASK, "dispatch_id": DISPATCH, "published_parent": HEAD,
    "exact_working_port_sha256": baseline["working_port_sha256"],
    "exact_frozen_source_epoch": seal(baseline_path), "complete_dependency_preparation": seal(preparation_path),
    "actual_build_and_binary_custody": seal(build_path), "actual_execution_custody": seal(execution_path),
    "complete_typed_result_comparison": seal(comparison_path), "readable_report": readable,
    "complete_final_input_preservation": preservation_table, "complete_owned_inventory_and_commands": owned_seal,
    "actual_consumed_binary": binary, "all_76_invocations_and_38_exact_repeat_pairs": True,
    "new_matched_constructor_pairs": comparison["resolved_new_epoch_constructor_pairs"],
    "new_matched_Vercel_normalization_pairs": comparison["resolved_new_epoch_Vercel_normalization_pairs"],
    "remaining_mismatches": comparison["all_actual_remaining_mismatches"],
    "all_407_current_178_original_232_upstream_and_five_indices_preserved": True,
    "old_failed_delivery_and_companion_preserved": {"delivery": baseline["old_failed_delivery"], "companion": baseline["old_failed_companion"]},
    "old_consumed_binary_and_dedicated_target_preserved": {"binary": old_binary, "target_entries": len(old_target)},
    "all_original_eight_admission_four_normalization_and_other_first_refusals_remain_failed": True,
    "all_24_provider_wire_skips_unexecuted": True,
    "all_19_archival_limits_preserved_verbatim_unqualified": old_delivery["all_19_inherited_limits_preserved_verbatim_and_unqualified"],
    "all_current_scope_and_archival_limits": comparison["all_current_scope_clarifications_and_limits"],
    "both_unknown_cause_original_index_refusals_remain_failed": True,
    "bootstrap_manifest_selector_workflow_and_installed_ELF_scope_is_separate": True,
    "actual_Node_original_record_test_provider_or_network_execution_by_reviewer": False,
    "product_source_manifest_assertion_original_corpus_canonical_lock_index_cache_or_configuration_mutated": False,
    "bounded_19_string_method_typed_result_qualification_passed": comparison["bounded_19_string_method_typed_result_qualification_passed"],
    "complete_source_original_input_binary_dependency_and_index_preservation_passed": True,
    "physical_Error_reader_phase_wire_or_new_HEAD_provider_migration_qualified": False,
    "final_delivery_command_and_complete_streams_closed_in_08_companion": True})
print(json.dumps({"final_delivery": report, "readable": readable,
    "bounded_method_qualification_passed": comparison["bounded_19_string_method_typed_result_qualification_passed"],
    "remaining_mismatches": comparison["all_actual_remaining_mismatches"], "all_five_indices_preserved": True,
    "actual_binary": binary, "new_target_entries": len(target_inventory)}))
