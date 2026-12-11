"""Build the exact frozen working source in its own fresh pinned Cargo target."""
import json
from pathlib import Path
import runpy
import shutil

globals().update(runpy.run_path(str(Path(__file__).with_name("00-corrected-native-method-common-3.py"))))
baseline_path = OUT / "01-frozen-corrected-source-originals-and-five-indices.json"
preparation_path = OUT / "02-private-probe-lock-and-full-dependency-graph-custody.json"
baseline, preparation = load(baseline_path), load(preparation_path)
assert baseline["source_epoch_frozen_and_initial_preservation_passed"]
assert preparation["preparation_and_complete_source_dependency_custody_passed"]
inventory_path = absolute(preparation["complete_source_dependency_inventory"]["path"])
checked(inventory_path, preparation["complete_source_dependency_inventory"])
inventory = load(inventory_path)
before = Verifier()
before.rows(inventory["all_frozen_source_and_probe_files"])
before.rows(inventory["all_5618_unchanged_registry_dependency_file_identities"])
current_before = current_preservation(baseline, before)
before.rows(baseline["all_178_original_reference_rows_before"])
before.rows(baseline["all_232_upstream_rows_before"])
for row in baseline["all_five_raw_indices_before"].values():
    before.check(row["path"], row)
for row in baseline["actual_pinned_compiler_binary_inputs"].values():
    before.check(row["path"], row)
before.rows(baseline["resolved_compiler_library_inputs"])
before.finish()
disk_cmd, _ = command("03-disk-immediately-before-corrected-probe-build", ["df", "-k", str(OUT)])
assert disk_cmd["exit_code"] == 0
free_before = shutil.disk_usage(OUT).free
assert free_before >= MINIMUM_FREE_BEFORE_BUILD, {"available": free_before, "minimum": MINIMUM_FREE_BEFORE_BUILD}
print(json.dumps({"phase": "authorized_corrected_source_probe_build_started", "available_bytes": free_before,
    "working_port_sha256": baseline["working_port_sha256"], "new_target": str(TARGET)}), flush=True)
argv = [str(CARGO), "build", "--offline", "--locked", "--manifest-path", str(PRIVATE / "Cargo.toml"),
    "--target-dir", str(TARGET), "--message-format=json-render-diagnostics"]
cmd, raw = command("03-actual-corrected-working-source-pinned-offline-probe-build", argv,
    kind="authorized_private_probe_build", overrides=preparation["compiler_environment"], timeout=600)
after = Verifier()
after.rows(inventory["all_frozen_source_and_probe_files"])
after.rows(inventory["all_5618_unchanged_registry_dependency_file_identities"])
current_after = current_preservation(baseline, after)
after.rows(baseline["all_178_original_reference_rows_before"])
after.rows(baseline["all_232_upstream_rows_before"])
for row in baseline["all_five_raw_indices_before"].values():
    after.check(row["path"], row)
for row in baseline["actual_pinned_compiler_binary_inputs"].values():
    after.check(row["path"], row)
after.rows(baseline["resolved_compiler_library_inputs"])
after.finish()
messages = [json.loads(line) for line in raw.splitlines()]
artifact = None
if cmd["exit_code"] == 0 and not cmd["timeout"]:
    executables = [Path(row["executable"]) for row in messages if row.get("reason") == "compiler-artifact"
        and row.get("target", {}).get("name") == "krds-native-method-counterpart" and row.get("executable")]
    assert len(executables) == 1 and executables[0].is_relative_to(TARGET)
    artifact = snapshot(executables[0], OUT / "actual-corrected-native-method-probe-bin.asset")
report = dump("03-corrected-source-probe-build-and-binary-custody.json", {
    "schema": "krds/actual-corrected-native-method-probe-build-custody@1", "recorded_utc": utc(),
    "task_id": TASK, "dispatch_id": DISPATCH, "exact_corrected_source_epoch": seal(baseline_path),
    "exact_dependency_preparation": seal(preparation_path), "complete_source_dependency_inventory": seal(inventory_path),
    "actual_pinned_offline_build_command": cmd, "actual_compiler_message_count": len(messages),
    "complete_actual_compiler_JSON_is_retained_in_stdout": True,
    "disk_before_build": {"command": disk_cmd, "available_bytes": free_before, "minimum_bytes": MINIMUM_FREE_BEFORE_BUILD},
    "available_bytes_after_build": shutil.disk_usage(OUT).free, "dedicated_target": str(TARGET),
    "immutable_binary": artifact, "consumed_source_and_registry_files_exact_before_and_after": True,
    "all_406_current_and_frozen_original_pipeline_178_original_232_upstream_and_five_indices_exact_before_after": True,
    "separate_current_source_preservation_before": current_before,
    "separate_current_source_preservation_after": current_after,
    "actual_compiler_and_resolved_libraries_exact_before_after": True,
    "original_900_record_and_four_primary_regression_tests_or_Node_controls_reexecuted": False,
    "production_source_manifest_canonical_lock_cache_or_index_mutated": False,
    "build_passed": artifact is not None})
print(json.dumps({"build_custody": report, "build_passed": artifact is not None,
    "actual_immutable_probe_binary": artifact["immutable_copy"] if artifact else None}), flush=True)
raise SystemExit(0 if artifact is not None else 1)

