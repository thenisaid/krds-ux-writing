"""Seal this completed source epoch; do not execute a runtime or build."""
import json
import os
from pathlib import Path
import runpy
import stat

globals().update(runpy.run_path(str(Path(__file__).with_name("00-corrected-native-method-common-3.py"))))
baseline_path = OUT / "01-frozen-corrected-source-originals-and-five-indices.json"
preparation_path = OUT / "02-private-probe-lock-and-full-dependency-graph-custody.json"
build_path = OUT / "03-corrected-source-probe-build-and-binary-custody.json"
execution_path = OUT / "04-actual-corrected-native-method-execution-custody.json"
comparison_path = OUT / "05-corrected-method-comparison-and-scoped-result-qualification.json"
baseline, preparation, build, execution, comparison = [load(path) for path in
    (baseline_path, preparation_path, build_path, execution_path, comparison_path)]
assert baseline["source_epoch_frozen_and_initial_preservation_passed"]
assert preparation["preparation_and_complete_source_dependency_custody_passed"]
assert build["build_passed"] and execution["actual_native_execution_completed"]
assert comparison["bounded_25_string_and_array_method_typed_result_qualification_passed"]
assert comparison["all_actual_remaining_mismatches"] == []
assert (comparison["resolved_new_epoch_constructor_pairs"], comparison["new_array_constructor_pairs_matched"],
    comparison["resolved_new_epoch_Vercel_normalization_pairs"]) == (8, 6, 4)
assert (comparison["actual_rejecting_Err_calls_with_no_returned_effect_vector"],
    comparison["actual_accepted_Ok_calls_with_complete_empty_effect_vectors"]) == (28, 72)

v = Verifier()
for path in (baseline_path, preparation_path, build_path, execution_path, comparison_path):
    v.identity(path)
current_after = current_preservation(baseline, v)
v.check(PIPELINE_PATH, current_after["actual_live_pipeline_source_observed"])
original_after = v.rows(baseline["all_178_original_reference_rows_before"])
upstream_after = v.rows(baseline["all_232_upstream_rows_before"])
indices_after = {name: v.check(row["path"], row)
    for name, row in baseline["all_five_raw_indices_before"].items()}
assert len(original_after) == 178 and len(upstream_after) == 232 and len(indices_after) == 5
inventory_path = absolute(preparation["complete_source_dependency_inventory"]["path"])
v.check(inventory_path, preparation["complete_source_dependency_inventory"])
inventory = load(inventory_path)
source_files_after = v.rows(inventory["all_frozen_source_and_probe_files"])
registry_files_after = v.rows(inventory["all_5618_unchanged_registry_dependency_file_identities"])
assert len(registry_files_after) == 5618
for package_id, row in inventory["all_125_exact_registry_package_manifest_and_graph_records"].items():
    assert row["manifest"]["path"] == row["package"]["manifest_path"]
    v.check(row["manifest"]["path"], row["manifest"])
assert len(inventory["all_125_exact_registry_package_manifest_and_graph_records"]) == 125
assert len(inventory["actual_complete_dependency_graph"]["packages"]) == 128
literal_after = v.rows(baseline["all_25_literal_input_identities"])
assert len(literal_after) == 25
v.rows(baseline["all_19_reused_literal_inputs"])
for key in ("reused_exact_native_input_pack", "actual_25_case_native_input_pack",
    "retained_array_Node_stdout", "retained_array_Node_stderr"):
    v.check(baseline[key]["path"], baseline[key])
for field in ("actual_Node_and_libnode_and_control_sources_before", "actual_Node_and_libnode_and_control_sources_after"):
    for path, row in baseline["retained_array_Node_actual_source_and_tool_before_after"][field].items():
        v.check(path, row)
for row in baseline["actual_pinned_compiler_binary_inputs"].values():
    v.check(row["path"], row)
for row in baseline["retained_compiler_binary_copies"].values():
    v.check(row["path"], row)
v.rows(baseline["resolved_compiler_library_inputs"])
binary = v.check(execution["actual_consumed_executable"]["path"], execution["actual_consumed_executable"])
assert not absolute(binary["path"]).is_relative_to(TARGET)
assert binary["sha256"] == "66d74253200d866674134707194b260295562b73b0e64ad967b9c330dcf38c07"

source_bindings = baseline["all_38_exact_source_bindings"]
assert len(source_bindings) == 38
unchanged_bindings = 0
working_bindings = 0
for path, binding in source_bindings.items():
    assert binding["published_parent"] == HEAD
    assert binding["parent_tree"] == baseline["published_parent_tree"]
    if "working_source" in binding:
        working_bindings += 1
        v.check(binding["parent_exact_source"]["path"], binding["parent_exact_source"])
        row = binding["working_source"]["immutable_copy"]
        v.check(row["path"], row)
        v.check(binding["exact_diff"]["path"], binding["exact_diff"])
    else:
        unchanged_bindings += 1
        assert binding["consumed_source_scope"] == "unchanged exact published-parent source"
        assert equal(binding["frozen_exact_source"], binding["current_exact_source"])
        v.check(binding["frozen_exact_source"]["path"], binding["frozen_exact_source"])
        v.check(binding["current_exact_source"]["path"], binding["current_exact_source"])
assert (unchanged_bindings, working_bindings) == (35, 3)
test_import = b"use serde_json::Value;"
test_import_expansion = b"use serde_json::{Value, json};"
test_checks = {}
for path in ("rust/generation-core/tests/json_records.rs", "rust/generation-core/tests/shipped/src/json_records.rs"):
    binding = source_bindings[path]
    parent = absolute(binding["parent_exact_source"]["path"]).read_bytes()
    working = absolute(binding["working_source"]["immutable_copy"]["path"]).read_bytes()
    assert parent.count(test_import) == 1
    projected = parent.replace(test_import, test_import_expansion, 1)
    assert working.startswith(projected)
    assert working.count(b"#[test]") - parent.count(b"#[test]") == 5
    test_checks[path] = {"parent": binding["parent_exact_source"],
        "current_frozen_copy": binding["working_source"]["immutable_copy"],
        "only_one_exact_import_expansion_then_five_appended_tests": True,
        "every_original_test_body_and_assertion_remains_byte_identical": True,
        "test_execution_by_this_review": False}
port_row = source_bindings["rust/server-rs/src/port.rs"]["working_source"]["immutable_copy"]
port = absolute(port_row["path"]).read_text()
start = port.index("        for request in requests {")
end = port.index("\nfn web_headers", start)
scenario = port[start:end]
ordered_source = [
    'let raw_method = get(request, "method");',
    'let method = fallback_text(&raw_method, "POST");',
    'let raw_method_is_string = js::string_units(&raw_method).is_some();',
    'let omit_body = raw_method_is_string && matches!(method.as_str(), "GET" | "HEAD");',
    'let headers = web_headers(&raw_headers)?;',
    'let normalized_method = ["DELETE", "GET", "HEAD", "OPTIONS", "POST", "PUT"]',
    'if matches!(normalized_method, "GET" | "HEAD") && !omit_body',
    'let dispatch_method = match platform',
    'let eligible = dispatch_method != "OPTIONS"',
    'effects.push(',
    'let answer = match prepare(',
]
positions = [scenario.index(text) for text in ordered_source]
assert positions == sorted(positions) and len(set(positions)) == len(positions)
assert '&& (platform != Platform::Vercel || dispatch_method == "POST")' in scenario
assert 'Platform::Cloudflare if raw_method_is_string && method == "OPTIONS" => "OPTIONS",' in scenario
source_order = {"exact_frozen_port": port_row,
    "ordered_exact_source_fragments": [{"text": text, "offset_in_frozen_scenario": index}
        for text, index in zip(ordered_source, positions)],
    "raw_string_omission_precedes_headers_then_six_method_normalization_then_body_guard": True,
    "rejection_precedes_KV_effect_push_and_prepare_by_source_order": True,
    "Vercel_eligibility_uses_normalized_dispatch_method": True,
    "Cloudflare_callback_selects_OPTIONS_only_for_raw_exact_string_OPTIONS": True,
    "internal_phase_reader_effect_trace_observed": False,
    "actual_KV_bearing_input_executed": False}
v.check("rust/default-build/bootstrap/bootstrap-manifest.json", baseline["unchanged_bootstrap_manifest"])

old_delivery_path = absolute(baseline["old_failed_delivery"]["path"])
old_companion_path = absolute(baseline["old_failed_companion"]["path"])
v.check(old_delivery_path, baseline["old_failed_delivery"])
v.check(old_companion_path, baseline["old_failed_companion"])
old_delivery, old_companion = load(old_delivery_path), load(old_companion_path)
old_owned_after = [v.check(row["path"], row)
    for row in old_delivery["complete_new_owned_inventory_before_this_delivery_and_its_runner_streams"]]
old_binary = v.check(old_delivery["actual_consumed_native_executable_after_exact"]["path"],
    old_delivery["actual_consumed_native_executable_after_exact"])
old_target = [v.check(row["path"], row)
    for row in old_delivery["dedicated_isolated_target_retained_without_duplicate_materialization"]]
prior_host_after = [v.check(row["path"], row)
    for row in old_delivery["previous_complete_host_control_owned_inventory_after_exact"]]
prior_skip_after = v.rows(old_delivery["all_459_previous_skip_review_files_exact"])
old_first_failures = v.rows(old_delivery["retained_first_failure_receipt_and_raw_asset_identities_after_exact"])
old_source_epoch_scopes = {}
for table_name in ("all_actual_Node_source_tools_literal_inputs_and_binary_snapshots_after_exact",
    "all_actual_native_sources_inputs_and_consumed_binary_after_exact"):
    for name, row in old_delivery[table_name].items():
        path = absolute(row["path"])
        relative = str(path.relative_to(ROOT)) if path.is_relative_to(ROOT) else str(path)
        if relative in source_bindings and not equal(row, baseline["all_407_current_expected_source_rows_before"].get(relative, row)):
            historical_copy = source_bindings[relative]["parent_exact_source"]
            assert equal(historical_copy, row)
            actual = v.check(historical_copy["path"], historical_copy)
            old_source_epoch_scopes[relative] = {"historical_live_observation": row,
                "unchanged_historical_frozen_copy": actual,
                "live_source_transition_belongs_only_to_new_method_epoch": True}
        elif relative == PIPELINE_PATH:
            historical_copy = baseline["private_pipeline_source_before_primary_guard_edit"]["immutable_copy"]
            assert equal(historical_copy, row)
            actual = v.check(historical_copy["path"], historical_copy)
            old_source_epoch_scopes[relative] = {"historical_live_observation": row,
                "unchanged_historical_frozen_copy": actual,
                "live_source_transition_belongs_only_to_separate_primary_pipeline_epoch": True}
        else:
            v.check(path, row)
for value in old_delivery["both_original_facade_source_and_constructor_fragment_snapshots_after_exact"].values():
    for row in value.values():
        v.check(row["path"], row)
prior_deliveries = {}
for key in ("both_previous_10_11_host_control_deliveries_exact", "both_previous_11_12_skip_diagnostic_deliveries_exact",
    "both_previous_36_37_complete_Mac_Linux_browser_deliveries_exact"):
    prior_deliveries[key] = {name: v.check(row["path"], row) for name, row in old_delivery[key].items()}

def owned_identity_leaves(value):
    if isinstance(value, dict):
        if all(key in value for key in ("path", "bytes", "sha256", "mode")):
            path = absolute(value["path"])
            assert path.is_relative_to(ROOT / "rust/pipeline/evidence"), str(path)
            v.check(path, value)
        else:
            for child in value.values():
                owned_identity_leaves(child)
    elif isinstance(value, list):
        for child in value:
            owned_identity_leaves(child)

for key in ("actual_completed_final_delivery_command", "actual_final_delivery_audit_and_runner_source_before_after",
    "all_completed_final_command_source_receipt_and_full_streams"):
    owned_identity_leaves(old_companion[key])
own_first_failures = {key: baseline[key] for key in (
    "first_test_source_prefix_refusal_preserved_failed", "second_wrong_manifest_root_refusal_preserved_failed",
    "third_existing_input_pack_write_refusal_preserved_failed")}
own_first_failures.update({
    "stale_19_case_audit_after_actual_25_case_success": execution["first_stale_case_count_refusal_preserved_failed"],
    "read_only_null_Node_state_inspection": v.identity(OUT / "05a-first-read-only-Node-state-inspection-refusal.json"),
    "resumed_orca_check_unsupported_from_argument": v.identity(OUT / "00-first-resumed-orca-check-unsupported-from-refusal.json"),
    "first_final_unchanged_source_binding_schema_refusal": v.identity(OUT / "06a-first-final-unchanged-source-binding-schema-refusal.json")})
for row in own_first_failures.values():
    v.check(row["path"], row)
f77 = baseline["f77_source_only_refusal"]
for row in (f77["receipt"], f77["source_asset"]):
    v.check(row["path"], row)
for key in ("actual_original_900_and_four_new_tests_command", "actual_additional_Node_12_observations_6_pairs"):
    row = f77["record"][key]
    v.check(row["path"], row)
applied_path = ROOT / "rust/pipeline/evidence/hosted-edf9d3c-platform-input-pin-repair-20261209/11-applied-reviewed-platform-source-after-helper-freeze.json"
applied_identity = v.identity(applied_path)
applied = load(applied_path)
assert applied["passed"] and equal(applied["source_after"], current_after["authorized_pipeline_candidate_identity"])
assert current_after["live_pipeline_equals_exact_separately_authorized_candidate"]
docs_path = applied_path.with_name("27-applied-current-handoff-docs-and-historical-preservation.json")
docs_receipt = v.identity(docs_path)
assert docs_receipt["sha256"] == "c9118323d06c5e657c2b55c5f65d48f40d2f92e122549dbf37dc3332c491baed"
docs = load(docs_path)
assert docs["passed"] and not docs["runtime_reexecution"]
assert set(docs["files"]) == {"rust/HANDOFF.md", "rust/MAP.md"}
doc_epochs = {}
for path, row in docs["files"].items():
    assert path not in baseline["all_407_current_expected_source_rows_before"]
    assert path not in baseline["all_178_original_reference_rows_before"]
    name = Path(path).name
    intermediate_path = docs_path.with_name("20-current-" + name + ".asset")
    prepared_path = docs_path.with_name("27-reviewed-current-" + name + ".asset")
    intermediate = v.check(intermediate_path, row["reviewed_candidate"])
    prepared = v.check(prepared_path, row["after"])
    live = v.check(path, row["after"])
    retained = snapshot(path, OUT / "separate-current-doc-epoch" / (path + ".asset"), row["after"])
    assert not equal(row["before"], live)
    doc_epochs[path] = {"primary_reported_before_identity": row["before"],
        "earlier_prepared_current_candidate": intermediate, "exact_reviewed_applied_candidate": prepared,
        "actual_current_document": live, "retained_current_raw_copy_before_after": retained,
        "outside_the_407_selected_input_rows_and_native_probe_sources": True,
        "later_live_equality_to_primary_before_identity": False,
        "historical_suffix_unchanged_claim_retained_from_primary_receipt": row["historical_suffix_unchanged"],
        "physical_before_copy_reconstructed": False, "doc_or_native_runtime_execution_by_reviewer": False}
doc_epoch = {"exact_primary_before_after_receipt": docs_receipt, "files": doc_epochs,
    "documentation_epoch_separate_from_method_freeze_and_pipeline_pin_transition": True,
    "no_claim_that_current_docs_were_consumed_by_native_probe": True}
assert len(old_delivery["all_19_inherited_limits_preserved_verbatim_and_unqualified"]) == 19
assert len(old_delivery["all_24_original_provider_skip_requirements_remain_unexecuted"]) == 24
assert all(row["required_original_vendor_counterpart_remains_unqualified"]
    for row in old_delivery["all_24_original_provider_skip_requirements_remain_unexecuted"])

preservation_table = dump("06-complete-final-corrected-source-and-protected-input-preservation.json", {
    "schema": "krds/complete-corrected-native-method-input-preservation@2",
    "all_407_frozen_rows_and_one_separate_live_pipeline_epoch": current_after,
    "all_178_original_reference_rows_after": original_after, "all_232_upstream_rows_after": upstream_after,
    "all_five_indices_after": indices_after, "all_25_literal_inputs_after": literal_after,
    "all_frozen_source_and_probe_files_after": source_files_after,
    "complete_registry_inventory_rechecked_exact_count": len(registry_files_after),
    "complete_registry_inventory_identity": preparation["complete_source_dependency_inventory"],
    "all_prior_owned_inventory_rechecked_exact_count": len(old_owned_after),
    "prior_owned_inventory_identity": baseline["old_failed_delivery"],
    "all_previous_host_control_owned_inventory_rechecked_exact_count": len(prior_host_after),
    "all_previous_skip_review_files_rechecked_exact_count": len(prior_skip_after),
    "all_previous_first_failure_raw_assets_rechecked_exact": old_first_failures,
    "complete_old_target_rechecked_exact_count": len(old_target),
    "old_actual_consumed_binary_after": old_binary, "new_actual_consumed_binary_after": binary,
    "separate_historical_live_source_observations_and_preserved_frozen_copies": old_source_epoch_scopes,
    "registered_and_mirror_original_test_source_preservation": test_checks,
    "exact_source_order_and_KV_eligibility_requirements": source_order,
    "separate_primary_applied_pipeline_receipt": applied_identity,
    "separate_current_documentation_epoch_outside_407_selected_rows": doc_epoch,
    "all_own_first_refusals_preserved_failed": own_first_failures,
    "f77_source_only_refusal_preserved_failed": f77,
    "prior_host_skip_and_complete_Mac_Linux_browser_deliveries": prior_deliveries})

readable_lines = ["# Corrected native method qualification", "",
    "All 100 actual ApiEngine::scenario calls and 50 repeat pairs pass for the exact 19 retained string inputs and six retained array inputs, both profiles and both repeats. Remaining mismatches: 0. No Node observation, original callback, original record test, browser or provider request was rerun.", "",
    "Consumed working port: " + PORT_SHA256 + ". The published parent " + HEAD + " contains the older port. The corrected source, executable, dependency graph, literals and full command streams are separately retained outside native-target-1.", "",
    "The eight earlier constructor pairs now return the exact typed String 'TypeError: Request with GET/HEAD method cannot have body.' Six array-constructor rejection pairs match the same retained Node requirement. Four Vercel lowercase/mixed POST and OPTIONS pairs match the full canonical results. There are 28 Err calls with no returned effect vector and 72 Ok calls with complete empty effects. Exact uppercase GET/HEAD admission remains unchanged.", "",
    "Only DELETE/GET/HEAD/OPTIONS/POST/PUT normalize. PATCH/custom spelling remains source-bound and agrees with retained Node methods and unchanged response results. Only raw string uppercase OPTIONS selects Cloudflare's OPTIONS callback; lower/mixed strings and array OPTIONS/options select its POST callback. The raw omission decision, header conversion, admission guard and KV/prepare ordering are verified from frozen source, without internal phase or reader instrumentation.", "",
    "All 407 frozen selected source rows, 178 original/reference rows, 232 frozen upstream files, 25 literal inputs, 5618 registry files, 125 package manifests and five raw index versions are preserved. The one authorized live pipeline edit is separate: its original frozen dc6ff0ae bytes and exact applied 3a6af14d bytes are retained. All other 406 live selected rows remain exact. Every original test body/assertion remains byte-identical after one literal import expansion and five appended tests; these tests were not executed by this reviewer.", "",
    "The old 6bf01060 delivery and be7f4234 companion, their consumed binary/target, eight admission/four normalization failures, f77 source-only refusal, all first audit refusals and both unknown-cause original index refusals remain unchanged and failed. The native process completed successfully; the stale 19-versus-25 audit refusal was retained and recovered by reviewing its existing streams without reexecution.", "",
    "All 24 original provider wire skips and all 19 inherited archival limits remain unqualified. This probe supplies typed native results, not physical JavaScript Error objects/stacks, native Request reader state, internal phases, KV-bearing effects, original handler execution, vendor HTTP dispatch, generated wire identity, fresh published-head CI, external preview or whole migration qualification. Missing historical physical snapshots are not reconstructed.", "",
    "The separately authorized current HANDOFF/MAP documentation edit is outside the 407-row set. Its exact applied candidates, current raw copies and primary before/after receipt are retained, without requiring later live equality to the earlier docs or asserting that the probe consumed them.", "",
    "The private native-target-1 cache is inventoried and retained and is not for publication. The immutable consumed executable, frozen sources, exact dependency/input custody and complete streams needed to review this delivery are outside that cache. The final audit streams are closed by the separate 08 companion and its runner receipt.", ""]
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
assert all(row["record"]["exit_code"] == 0 and not row["record"]["timeout"]
    for row in build_commands + native_commands)
wrapper_ledger = {}
for path in sorted(OUT.glob("*-runner-custody.json")):
    row = load(path)
    for field in ("source_before", "source_after", "runner_source", "common_source"):
        v.check(row[field]["path"], row[field])
    owned_identity_leaves(row["actual_audit_command"])
    wrapper_ledger[path.name] = {"receipt": v.identity(path), "record": row}

owned_inventory, symlinks, directories = [], [], []
for directory, names, files in os.walk(OUT, followlinks=False):
    names.sort()
    files.sort()
    directory_path = Path(directory)
    directories.append({"path": str(directory_path.relative_to(ROOT)),
        "mode": directory_path.stat().st_mode & 0o7777})
    for name in names + files:
        path = directory_path / name
        info = path.lstat()
        if stat.S_ISLNK(info.st_mode):
            symlinks.append({"path": str(path.relative_to(ROOT)), "mode": info.st_mode & 0o7777,
                "target": os.readlink(path)})
        elif stat.S_ISREG(info.st_mode):
            owned_inventory.append(v.identity(path))
owned_inventory.sort(key=lambda row: row["path"])
target_prefix = str(TARGET.relative_to(ROOT)) + "/"
target_inventory = [row for row in owned_inventory if row["path"].startswith(target_prefix)]
outside_target = [row for row in owned_inventory if not row["path"].startswith(target_prefix)]
assert target_inventory and binary["path"] in {row["path"] for row in outside_target}
v.finish()
owned_seal = dump("06-complete-owned-command-stream-and-dedicated-target-inventory.json", {
    "schema": "krds/complete-corrected-native-method-owned-inventory@2", "files": owned_inventory,
    "symlinks": symlinks, "directories": directories, "entries": len(owned_inventory),
    "bytes": sum(row["bytes"] for row in owned_inventory), "complete_completed_commands": command_ledger,
    "complete_completed_audit_wrappers": wrapper_ledger,
    "dedicated_target_entries": len(target_inventory),
    "dedicated_target_bytes": sum(row["bytes"] for row in target_inventory),
    "private_target_path": str(TARGET.relative_to(ROOT)), "private_target_not_for_publication": True,
    "outside_target_review_file_entries": len(outside_target),
    "source_dependency_input_stream_and_consumed_executable_custody_is_outside_private_target": True,
    "final_06_and_08_command_streams_are_sealed_separately_after_their_completion": True})
report = dump("06-final-bounded-corrected-native-method-delivery.json", {
    "schema": "krds/final-bounded-corrected-native-method-delivery@2", "recorded_utc": utc(),
    "task_id": TASK, "dispatch_id": DISPATCH, "published_parent": HEAD,
    "published_parent_tree": baseline["published_parent_tree"], "exact_working_port_sha256": PORT_SHA256,
    "exact_mirrored_additive_test_sha256": TEST_SHA256,
    "exact_frozen_source_epoch": seal(baseline_path), "complete_dependency_preparation": seal(preparation_path),
    "actual_build_and_binary_custody": seal(build_path), "actual_execution_custody": seal(execution_path),
    "complete_typed_result_comparison": seal(comparison_path), "readable_report": readable,
    "complete_final_input_preservation": preservation_table, "complete_owned_inventory_and_commands": owned_seal,
    "actual_consumed_binary": binary, "exact_25_case_native_input_pack": baseline["actual_25_case_native_input_pack"],
    "actual_calls": 100, "exact_repeat_pairs": 50, "literal_inputs": 25,
    "new_matched_original_constructor_pairs": 8, "new_matched_array_constructor_pairs": 6,
    "new_matched_Vercel_normalization_pairs": 4, "typed_Err_calls_with_no_effect_vector": 28,
    "actual_Ok_calls_with_complete_empty_effect_vectors": 72, "remaining_mismatches": [],
    "all_407_frozen_406_other_live_178_original_232_upstream_5618_registry_and_five_indices_preserved": True,
    "five_exact_raw_index_identities_after": indices_after,
    "separate_primary_pipeline_live_transition": {"original_frozen": current_after["frozen_original_pipeline_guard_source_exact"],
        "applied_current": current_after["actual_live_pipeline_source_observed"], "primary_receipt": applied_identity,
        "pipeline_execution_or_new_HEAD_qualification_from_this_method_probe": False},
    "separate_current_documentation_epoch_outside_407_selected_rows": doc_epoch,
    "old_failed_delivery_and_companion_preserved": {"delivery": baseline["old_failed_delivery"],
        "companion": baseline["old_failed_companion"]},
    "old_consumed_binary_and_dedicated_target_preserved": {"binary": old_binary, "target_entries": len(old_target)},
    "all_original_eight_admission_four_normalization_and_other_first_refusals_remain_failed": True,
    "all_own_first_refusals_preserved_failed": own_first_failures,
    "f77_source_only_refusal_preserved_failed": f77["receipt"],
    "all_24_original_provider_skip_requirements_remain_unexecuted": old_delivery["all_24_original_provider_skip_requirements_remain_unexecuted"],
    "all_19_archival_limits_preserved_verbatim_unqualified": old_delivery["all_19_inherited_limits_preserved_verbatim_and_unqualified"],
    "all_current_scope_and_archival_limits": comparison["all_current_scope_clarifications_and_limits"],
    "compiler_non_file_system_individual_library_snapshot_limits": baseline["compiler_non_file_system_linkage_snapshot_limits"],
    "both_unknown_cause_original_index_refusals_remain_failed": True,
    "bootstrap_manifest_selector_workflow_and_installed_ELF_scope_is_separate": True,
    "actual_Node_original_record_test_provider_or_network_execution_by_reviewer": False,
    "successful_100_call_native_execution_repeated_to_recover_audit": False,
    "product_source_manifest_assertion_original_corpus_canonical_lock_index_other_cache_or_configuration_mutated": False,
    "private_dedicated_target_retained_not_for_publication": str(TARGET.relative_to(ROOT)),
    "consumed_executable_frozen_source_dependency_and_complete_stream_custody_outside_private_target": True,
    "bounded_25_string_and_array_method_typed_result_qualification_passed": True,
    "complete_source_original_input_binary_dependency_and_index_preservation_passed": True,
    "physical_Error_reader_phase_wire_or_new_HEAD_provider_migration_qualified": False,
    "final_delivery_command_and_complete_streams_closed_in_08_companion": True})
print(json.dumps({"final_delivery": report, "readable": readable,
    "bounded_method_qualification_passed": True, "actual_calls": 100, "exact_repeat_pairs": 50,
    "remaining_mismatches": [], "all_five_indices_preserved": True, "actual_binary": binary,
    "new_private_target_entries": len(target_inventory), "new_private_target_bytes": sum(row["bytes"] for row in target_inventory),
    "private_target_not_for_publication": True}))
