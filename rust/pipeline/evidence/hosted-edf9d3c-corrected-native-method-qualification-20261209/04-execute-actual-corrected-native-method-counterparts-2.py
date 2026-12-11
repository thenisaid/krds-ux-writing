"""Invoke only the new immutable binary, reusing the exact old literal pack."""
import json
from pathlib import Path
import runpy

globals().update(runpy.run_path(str(Path(__file__).with_name("00-corrected-native-method-common-3.py"))))
baseline_path = OUT / "01-frozen-corrected-source-originals-and-five-indices.json"
build_path = OUT / "03-corrected-source-probe-build-and-binary-custody.json"
baseline, build = load(baseline_path), load(build_path)
assert build["build_passed"]
inventory_path = absolute(build["complete_source_dependency_inventory"]["path"])
checked(inventory_path, build["complete_source_dependency_inventory"])
inventory = load(inventory_path)
binary = build["immutable_binary"]["immutable_copy"]
pack = baseline["actual_25_case_native_input_pack"]
assert len(load(absolute(pack["path"]))["cases"]) == 25
before = Verifier()
before.check(binary["path"], binary)
before.check(pack["path"], pack)
before.rows(baseline["all_25_literal_input_identities"])
before.rows(inventory["all_frozen_source_and_probe_files"])
current_before = current_preservation(baseline, before)
before.rows(baseline["all_178_original_reference_rows_before"])
before.rows(baseline["all_232_upstream_rows_before"])
for row in baseline["all_five_raw_indices_before"].values():
    before.check(row["path"], row)
before.finish()
argv = [str(absolute(binary["path"])), str(absolute(pack["path"]))]
cmd, raw = command("04-actual-corrected-shared-ApiEngine-100-method-invocations", argv,
    kind="authorized_binding_free_native_probe_execution", exact_environment={"LANG": "C", "TZ": "UTC"})
payload = json.loads(raw) if cmd["exit_code"] == 0 and not cmd["timeout"] else None
markers = []
if payload is not None:
    assert payload["actual_executable"] == argv[0]
    assert payload["actual_input_pack"] == argv[1]
    assert payload["actual_facade_call_count"] == 100 and len(payload["observations"]) == 100
    assert payload["repeat_count"] == 2 and payload["case_count"] == 19
    markers = [json.loads(line) for line in absolute(cmd["stderr"]["path"]).read_bytes().splitlines()]
    assert len(markers) == 200
    for index, row in enumerate(payload["observations"]):
        first, last = markers[index * 2:index * 2 + 2]
        assert first["phase"] == "before_actual_ApiEngine_scenario" and last["phase"] == "after_actual_ApiEngine_scenario"
        assert all(first[key] == last[key] == row[key] for key in ("repeat", "label", "profile"))
        assert last["rust_result_variant"] == row["native_result"]["rust_result_variant"]
after = Verifier()
after.check(binary["path"], binary)
after.check(pack["path"], pack)
after.rows(baseline["all_25_literal_input_identities"])
after.rows(inventory["all_frozen_source_and_probe_files"])
current_after = current_preservation(baseline, after)
after.rows(baseline["all_178_original_reference_rows_before"])
after.rows(baseline["all_232_upstream_rows_before"])
for row in baseline["all_five_raw_indices_before"].values():
    after.check(row["path"], row)
after.finish()
report = dump("04-actual-corrected-native-method-execution-custody.json", {
    "schema": "krds/actual-corrected-native-method-execution-custody@1", "recorded_utc": utc(),
    "task_id": TASK, "dispatch_id": DISPATCH, "exact_corrected_source_epoch": seal(baseline_path),
    "exact_build_and_binary_custody": seal(build_path), "actual_consumed_executable": binary,
    "actual_command": cmd, "actual_payload": payload, "actual_complete_callsite_markers": markers,
    "all_frozen_sources_inputs_406_current_and_separate_pipeline_original_upstream_binary_and_five_indices_exact_before_after": True,
    "current_source_preservation_before": current_before,
    "current_source_preservation_after": current_after,
    "child_environment_is_only_LANG_C_and_TZ_UTC": True,
    "Node_controls_original_callbacks_original_tests_or_provider_dispatch_executed": False,
    "no_internal_reader_or_production_phase_instrumentation_added": True,
    "actual_native_execution_completed": payload is not None})
first = [row for row in payload["observations"] if row["repeat"] == 0 and row["label"] == "previous-actual-lowercase-get"] if payload else []
print(json.dumps({"actual_execution_custody": report, "actual_native_calls": 100 if payload else 0,
    "first_get_actual_results": first, "original_and_five_indices_preserved": True}))
raise SystemExit(0 if payload is not None else 1)

