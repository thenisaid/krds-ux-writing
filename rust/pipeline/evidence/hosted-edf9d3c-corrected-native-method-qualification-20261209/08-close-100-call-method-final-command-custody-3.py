"""Close the completed final audit and recheck custody without execution."""
import json
from pathlib import Path
import runpy

globals().update(runpy.run_path(str(Path(__file__).with_name("00-corrected-native-method-common-3.py"))))
delivery_path = OUT / "06-final-bounded-corrected-native-method-delivery.json"
delivery = load(delivery_path)
assert delivery["complete_source_original_input_binary_dependency_and_index_preservation_passed"]
assert delivery["bounded_25_string_and_array_method_typed_result_qualification_passed"]
assert (delivery["actual_calls"], delivery["exact_repeat_pairs"], delivery["literal_inputs"]) == (100, 50, 25)
assert delivery["remaining_mismatches"] == []
wrapper_path = OUT / "06-3-final-corrected-100-call-method-delivery-runner-custody.json"
wrapper = load(wrapper_path)
cmd = wrapper["actual_audit_command"]
assert cmd["exit_code"] == 0 and not cmd["timeout"]
v = Verifier()
for field in ("source_before", "source_after", "runner_source", "common_source"):
    v.check(wrapper[field]["path"], wrapper[field])
v.check(cmd["receipt"]["path"], cmd["receipt"])
for field in ("stdout", "stderr"):
    v.check(cmd[field]["path"], cmd[field])
stdout = json.loads(absolute(cmd["stdout"]["path"]).read_bytes())
v.check(delivery_path, stdout["final_delivery"])
v.check(delivery["readable_report"]["path"], delivery["readable_report"])
baseline_path = absolute(delivery["exact_frozen_source_epoch"]["path"])
v.check(baseline_path, delivery["exact_frozen_source_epoch"])
baseline = load(baseline_path)
table_path = absolute(delivery["complete_final_input_preservation"]["path"])
v.check(table_path, delivery["complete_final_input_preservation"])
table = load(table_path)
current = current_preservation(baseline, v)
v.check(PIPELINE_PATH, current["actual_live_pipeline_source_observed"])
assert equal(current["actual_live_pipeline_source_observed"],
    table["all_407_frozen_rows_and_one_separate_live_pipeline_epoch"]["actual_live_pipeline_source_observed"])
v.rows(table["all_178_original_reference_rows_after"])
v.rows(table["all_232_upstream_rows_after"])
v.rows(table["all_25_literal_inputs_after"])
v.rows(table["all_frozen_source_and_probe_files_after"])
for row in table["all_five_indices_after"].values():
    v.check(row["path"], row)
registry_inventory_path = absolute(table["complete_registry_inventory_identity"]["path"])
v.check(registry_inventory_path, table["complete_registry_inventory_identity"])
registry = load(registry_inventory_path)
v.rows(registry["all_5618_unchanged_registry_dependency_file_identities"])
for row in registry["all_125_exact_registry_package_manifest_and_graph_records"].values():
    v.check(row["manifest"]["path"], row["manifest"])
for row in baseline["actual_pinned_compiler_binary_inputs"].values():
    v.check(row["path"], row)
for row in baseline["retained_compiler_binary_copies"].values():
    v.check(row["path"], row)
v.rows(baseline["resolved_compiler_library_inputs"])
v.check("rust/default-build/bootstrap/bootstrap-manifest.json", baseline["unchanged_bootstrap_manifest"])
v.check(delivery["actual_consumed_binary"]["path"], delivery["actual_consumed_binary"])
docs = delivery["separate_current_documentation_epoch_outside_407_selected_rows"]
v.check(docs["exact_primary_before_after_receipt"]["path"], docs["exact_primary_before_after_receipt"])
for row in docs["files"].values():
    for key in ("earlier_prepared_current_candidate", "exact_reviewed_applied_candidate", "actual_current_document"):
        v.check(row[key]["path"], row[key])
    raw = row["retained_current_raw_copy_before_after"]["immutable_copy"]
    v.check(raw["path"], raw)
    assert not row["later_live_equality_to_primary_before_identity"]
    assert row["outside_the_407_selected_input_rows_and_native_probe_sources"]
for key in ("delivery", "companion"):
    row = delivery["old_failed_delivery_and_companion_preserved"][key]
    v.check(row["path"], row)
old = load(absolute(delivery["old_failed_delivery_and_companion_preserved"]["delivery"]["path"]))
for row in old["complete_new_owned_inventory_before_this_delivery_and_its_runner_streams"]:
    v.check(row["path"], row)
for row in old["dedicated_isolated_target_retained_without_duplicate_materialization"]:
    v.check(row["path"], row)
v.check(delivery["old_consumed_binary_and_dedicated_target_preserved"]["binary"]["path"],
    delivery["old_consumed_binary_and_dedicated_target_preserved"]["binary"])
for row in table["all_own_first_refusals_preserved_failed"].values():
    v.check(row["path"], row)
v.check(table["f77_source_only_refusal_preserved_failed"]["receipt"]["path"],
    table["f77_source_only_refusal_preserved_failed"]["receipt"])
v.check(table["f77_source_only_refusal_preserved_failed"]["source_asset"]["path"],
    table["f77_source_only_refusal_preserved_failed"]["source_asset"])
for row in table["all_previous_first_failure_raw_assets_rechecked_exact"].values():
    v.check(row["path"], row)
owned_path = absolute(delivery["complete_owned_inventory_and_commands"]["path"])
v.check(owned_path, delivery["complete_owned_inventory_and_commands"])
owned = load(owned_path)
for row in owned["files"]:
    v.check(row["path"], row)
target_prefix = owned["private_target_path"] + "/"
target = [row for row in owned["files"] if row["path"].startswith(target_prefix)]
assert len(target) == owned["dedicated_target_entries"]
assert sum(row["bytes"] for row in target) == owned["dedicated_target_bytes"]
assert owned["private_target_not_for_publication"]
assert not absolute(delivery["actual_consumed_binary"]["path"]).is_relative_to(TARGET)
for key in ("actual_build_and_binary_custody", "actual_execution_custody", "complete_typed_result_comparison"):
    v.check(delivery[key]["path"], delivery[key])
v.finish()
report = dump("08-final-corrected-method-command-and-preservation-custody.json", {
    "schema": "krds/final-corrected-native-method-command-companion@2", "recorded_utc": utc(),
    "task_id": TASK, "dispatch_id": DISPATCH, "exact_final_delivery": seal(delivery_path),
    "complete_actual_final_audit_command_and_streams": cmd,
    "final_audit_source_and_runner_before_after": wrapper,
    "exact_preservation_table": delivery["complete_final_input_preservation"],
    "exact_complete_owned_commands_streams_and_private_target_inventory": delivery["complete_owned_inventory_and_commands"],
    "all_407_frozen_rows_with_one_authorized_live_pipeline_epoch_still_exact": True,
    "two_separate_current_documentation_epochs_outside_selected_rows_and_probe_sources": docs,
    "all_406_other_live_178_original_232_upstream_25_literals_5618_dependencies_and_five_indices_still_exact": True,
    "actual_consumed_binary_and_both_old_deliveries_binary_and_target_still_exact": True,
    "all_first_refusals_and_two_unknown_original_index_causes_preserved_failed": True,
    "all_original_24_wire_skips_19_archival_limits_and_missing_snapshots_remain_unqualified": True,
    "bounded_method_qualification_passed": True, "actual_calls": 100, "exact_repeat_pairs": 50,
    "remaining_mismatches": [], "private_target_entries": len(target),
    "private_target_bytes": sum(row["bytes"] for row in target),
    "private_target_not_for_publication": True,
    "consumed_executable_frozen_source_dependency_and_complete_stream_custody_outside_private_target": True,
    "no_native_Node_original_test_provider_build_network_cache_or_index_operation_performed_by_this_companion": True,
    "this_08_command_source_and_complete_streams_are_separately_recorded_by_the_runner": True,
    "physical_Error_reader_phase_wire_fresh_HEAD_provider_or_whole_migration_qualified": False,
    "final_read_only_source_original_and_index_custody_complete": True})
print(json.dumps({"companion": report, "final_delivery": seal(delivery_path),
    "bounded_method_qualification_passed": True, "actual_calls": 100, "exact_repeat_pairs": 50,
    "remaining_mismatches": [], "final_preservation_passed": True,
    "private_target_not_for_publication": True}))
