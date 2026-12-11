"""Seal the completed 100-call command without executing it again."""
import json
from pathlib import Path
import runpy

globals().update(runpy.run_path(str(Path(__file__).with_name("00-corrected-native-method-common-3.py"))))
baseline_path = OUT / "01-frozen-corrected-source-originals-and-five-indices.json"
build_path = OUT / "03-corrected-source-probe-build-and-binary-custody.json"
checked(baseline_path, {"bytes": 434045, "mode": 0o644,
    "sha256": "08fd49e25e463687f9ac784d1add935fa335aff0eb30df5e124a024d13e7d21f"})
checked(build_path, {"bytes": 298952, "mode": 0o644,
    "sha256": "1c22f50331da551e77ff482d74a1168a17b78f6592390efbb4d63b4dac0a3d44"})
baseline, build = load(baseline_path), load(build_path)
assert build["build_passed"]
inventory_path = absolute(build["complete_source_dependency_inventory"]["path"])
checked(inventory_path, build["complete_source_dependency_inventory"])
inventory = load(inventory_path)
binary = build["immutable_binary"]["immutable_copy"]
pack = baseline["actual_25_case_native_input_pack"]

failed_wrapper_path = OUT / "04-execute-100-corrected-native-method-counterparts-runner-custody.json"
checked(failed_wrapper_path, {"bytes": 2421, "mode": 0o644,
    "sha256": "6e8f05345788f5ae4edd5ab3e3b6f7ad9f21c4b3fe269f30a75bba3cdb14ec83"})
failed_wrapper = load(failed_wrapper_path)
failed = failed_wrapper["actual_audit_command"]
assert failed["exit_code"] == 1 and not failed["timeout"]
for field in ("source_before", "source_after", "runner_source", "common_source"):
    checked(failed_wrapper[field]["path"], failed_wrapper[field])
checked(failed["receipt"]["path"], failed["receipt"])
for field in ("stdout", "stderr"):
    checked(failed[field]["path"], failed[field])
assert absolute(failed["stdout"]["path"]).read_bytes() == b""
failure_stderr = absolute(failed["stderr"]["path"]).read_bytes()
assert b'payload["case_count"] == 19' in failure_stderr and b"AssertionError" in failure_stderr

command_path = OUT / "commands/04-actual-corrected-shared-ApiEngine-100-method-invocations.json"
record = load(command_path)
expected_argv = [str(absolute(binary["path"])), str(absolute(pack["path"]))]
assert record["argv"] == expected_argv and record["cwd"] == str(ROOT)
assert record["kind"] == "authorized_binding_free_native_probe_execution"
assert record["exact_environment"] == {"LANG": "C", "TZ": "UTC"}
assert record["stdin"] is None and record["exit_code"] == 0 and not record["timeout"]
for field in ("stdout", "stderr"):
    checked(record[field]["path"], record[field])
cmd = {"receipt": seal(command_path), "exit_code": record["exit_code"],
    "timeout": record["timeout"], "stdout": record["stdout"], "stderr": record["stderr"]}
payload = json.loads(absolute(record["stdout"]["path"]).read_bytes())
assert payload["actual_executable"] == expected_argv[0]
assert payload["actual_input_pack"] == expected_argv[1]
assert payload["actual_facade_call_count"] == 100 and len(payload["observations"]) == 100
assert payload["repeat_count"] == 2 and payload["case_count"] == 25
assert len(load(absolute(pack["path"]))["cases"]) == 25
markers = [json.loads(line) for line in absolute(record["stderr"]["path"]).read_bytes().splitlines()]
assert len(markers) == 200
for index, row in enumerate(payload["observations"]):
    first, last = markers[index * 2:index * 2 + 2]
    assert first["phase"] == "before_actual_ApiEngine_scenario"
    assert last["phase"] == "after_actual_ApiEngine_scenario"
    assert all(first[key] == last[key] == row[key] for key in ("repeat", "label", "profile"))
    assert last["rust_result_variant"] == row["native_result"]["rust_result_variant"]

v = Verifier()
v.check(binary["path"], binary)
v.check(pack["path"], pack)
v.rows(baseline["all_25_literal_input_identities"])
v.rows(inventory["all_frozen_source_and_probe_files"])
current_after = current_preservation(baseline, v)
original_after = v.rows(baseline["all_178_original_reference_rows_before"])
upstream_after = v.rows(baseline["all_232_upstream_rows_before"])
indices_after = {name: v.check(row["path"], row)
    for name, row in baseline["all_five_raw_indices_before"].items()}
v.finish()
refusal = dump("04a-first-actual-100-call-success-and-stale-19-case-audit-refusal.json", {
    "schema": "krds/first-completed-native-execution-and-reviewer-count-refusal@1",
    "recorded_utc": utc(), "failed_audit_wrapper": seal(failed_wrapper_path),
    "failed_audit_complete_record": failed_wrapper,
    "first_actual_native_command_receipt": seal(command_path),
    "first_actual_native_command_complete_record": record,
    "actual_native_exit_code": 0, "actual_native_calls": 100, "actual_native_cases": 25,
    "audit_exit_code": 1, "cause": "The audit retained case_count == 19 after the authorized expansion to 25 inputs.",
    "original_failed_source_command_and_all_streams_unchanged": True,
    "old_failure_before_actual_command_preservation_checks_reached": True,
    "native_execution_repeated_to_recover_audit": False,
    "first_audit_refusal_remains_failed": True})
report = dump("04-actual-corrected-native-method-execution-custody.json", {
    "schema": "krds/actual-corrected-native-method-execution-custody@2", "recorded_utc": utc(),
    "task_id": TASK, "dispatch_id": DISPATCH,
    "exact_corrected_source_epoch": seal(baseline_path), "exact_build_and_binary_custody": seal(build_path),
    "actual_consumed_executable": binary, "exact_25_case_input_pack": pack,
    "actual_command": cmd, "actual_complete_command_record": record,
    "actual_payload": payload, "actual_complete_callsite_markers": markers,
    "pre_execution_source_input_and_index_checks_reached_in_retained_first_audit_source": True,
    "first_failed_audit_source_and_streams": seal(failed_wrapper_path),
    "first_stale_case_count_refusal_preserved_failed": refusal,
    "post_execution_current_source_preservation": current_after,
    "post_execution_original_rows_exact": original_after,
    "post_execution_upstream_rows_exact": upstream_after,
    "post_execution_five_indices_exact": indices_after,
    "all_frozen_sources_inputs_originals_upstream_binary_and_five_indices_rechecked_exact": True,
    "child_environment_is_only_LANG_C_and_TZ_UTC": True,
    "this_recovery_audit_executes_no_native_Node_original_test_or_provider": True,
    "Node_controls_original_callbacks_original_tests_or_provider_dispatch_executed": False,
    "no_internal_reader_or_production_phase_instrumentation_added": True,
    "actual_native_execution_completed": True})
print(json.dumps({"actual_execution_custody": report, "actual_native_calls": 100,
    "actual_native_cases": 25, "native_execution_repeated": False,
    "first_stale_case_count_refusal": refusal, "original_and_five_indices_preserved": True}))
