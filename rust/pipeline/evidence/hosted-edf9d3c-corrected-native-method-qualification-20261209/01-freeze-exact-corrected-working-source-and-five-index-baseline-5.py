"""Bind working-port bytes separately from the immutable published parent."""
import difflib
import json
import re
from pathlib import Path
import runpy
import shutil
import tomllib

globals().update(runpy.run_path(str(Path(__file__).with_name("00-corrected-native-method-common-3.py"))))

v = Verifier()
original_emit, original_snapshot, original_command = emit, snapshot, command
def emit(path, raw, mode=0o644):
    path = absolute(path)
    if path.exists():
        actual = seal(path)
        assert actual["bytes"] == len(raw) and actual["mode"] == mode
        assert actual["sha256"] == hashlib.sha256(raw).hexdigest() and path.read_bytes() == raw
        return actual
    return original_emit(path, raw, mode)
def dump(name, payload):
    return emit(OUT / name, (json.dumps(payload, indent=2, ensure_ascii=True) + "\n").encode())
def snapshot(path, destination, expected=None):
    path = absolute(path)
    before = checked(path, expected) if expected is not None else seal(path)
    copied = emit(destination, path.read_bytes(), before["mode"])
    after = checked(path, before)
    assert equal(copied, before)
    return {"source_before": before, "source_after": after, "immutable_copy": copied}
def command(label, argv, **kwargs):
    path = OUT / "commands" / (label + ".json")
    if not path.exists():
        return original_command(label, argv, **kwargs)
    recorded = load(path)
    assert recorded["argv"] == argv and recorded["exit_code"] == 0 and not recorded["timeout"]
    for field in ("stdout", "stderr"):
        checked(recorded[field]["path"], recorded[field])
    if kwargs.get("stdin") is not None:
        checked(recorded["stdin"]["path"], recorded["stdin"])
        assert absolute(recorded["stdin"]["path"]).read_bytes() == kwargs["stdin"]
    result = {"receipt": seal(path), **{key: recorded[key] for key in ("exit_code", "timeout", "stdout", "stderr")}}
    return result, absolute(result["stdout"]["path"]).read_bytes()
failed_wrapper_path = OUT / "01-freeze-current-corrected-source-before-primary-pipeline-epoch-runner-custody.json"
failed_wrapper = load(failed_wrapper_path)
assert failed_wrapper["actual_audit_command"]["exit_code"] == 1
for field in ("stdout", "stderr"):
    checked(failed_wrapper["actual_audit_command"][field]["path"], failed_wrapper["actual_audit_command"][field])
assert not (OUT / "01-frozen-corrected-source-originals-and-five-indices.json").exists()
first_refusal = seal(OUT / "01a-first-test-source-full-prefix-preservation-refusal.json")
second_failed_wrapper_path = OUT / "01-3-freeze-corrected-source-and-test-import-before-primary-pipeline-epoch-runner-custody.json"
second_failed_wrapper = load(second_failed_wrapper_path)
assert second_failed_wrapper["actual_audit_command"]["exit_code"] == 1
for field in ("stdout", "stderr"):
    checked(second_failed_wrapper["actual_audit_command"][field]["path"], second_failed_wrapper["actual_audit_command"][field])
second_refusal = seal(OUT / "01b-first-wrong-manifest-root-refusal.json")
third_wrapper_path = OUT / "01-4-freeze-corrected-source-and-exact-manifest-root-before-primary-pipeline-epoch-runner-custody.json"
third_wrapper = load(third_wrapper_path)
assert third_wrapper["actual_audit_command"]["exit_code"] == 1
for field in ("stdout", "stderr"):
    checked(third_wrapper["actual_audit_command"][field]["path"], third_wrapper["actual_audit_command"][field])
third_refusal = dump("01c-first-existing-literal-pack-audit-write-refusal.json", {
    "schema": "krds/retained-existing-corrected-method-input-pack-write-refusal@1",
    "recorded_utc": utc(), "task_id": TASK, "dispatch_id": DISPATCH,
    "actual_failed_wrapper": seal(third_wrapper_path), "actual_failed_audit": third_wrapper,
    "retained_existing_input_pack": seal(OUT / "01-exact-25-case-native-input-pack.json"),
    "known_cause": "The reused emit helper was local to the audit, but the imported dump retained its original module namespace and attempted an exclusive write to the already retained identical input pack.",
    "corrected_requirement": "Read/reuse the identical exact input-pack bytes with strict hash/size/mode equality; never overwrite or change them.",
    "first_failure_remains_failed": True, "new_unknown_original_source_or_index_drift": False,
    "original_Node_or_native_runtime_invoked_by_failed_audit": False})

primary_before_path = PRIMARY / "00-before-functional-source-originals-five-indices-and-first-failures.json"
primary_edit_path = PRIMARY / "04-final-reviewed-raw-method-source-and-actual-Node-binding.json"
checked(primary_edit_path, {"bytes": 5022, "mode": 0o644, "sha256": "c0883913df969187226593f6d31dc5f076258e883ff1688136f5691e1c6f6dd3"})
primary_before, primary_edit = load(primary_before_path), load(primary_edit_path)
assert primary_before["passed"] and primary_edit["passed"] and primary_before["parent"] == primary_edit["published_parent"] == HEAD
old_delivery_path = absolute(primary_before["first_actual_native_method_failure_delivery"]["path"])
old_companion_path = absolute(primary_before["first_actual_native_method_failure_companion"]["path"])
v.check(old_delivery_path, primary_before["first_actual_native_method_failure_delivery"])
v.check(old_companion_path, primary_before["first_actual_native_method_failure_companion"])
old = load(old_delivery_path)
old_baseline_path = OLD / "01-frozen-primary-candidate-original-native-source-tool-input-and-index-baseline.json"
old_baseline = load(old_baseline_path)
old_source_paths = set(old_baseline["published_Rust_source_and_assets_frozen_with_actual_live_equality"])
changes = primary_edit["source_after_format_and_Node_controls"]
assert set(changes) == {"rust/server-rs/src/port.rs", "rust/generation-core/tests/json_records.rs", "rust/generation-core/tests/shipped/src/json_records.rs"}
assert changes["rust/server-rs/src/port.rs"] == {"bytes": 73476, "sha256": PORT_SHA256, "mode": 0o644}
assert all(changes[path] == {"bytes": 8773, "sha256": TEST_SHA256, "mode": 0o644} for path in changes if path != "rust/server-rs/src/port.rs")
current_expected = dict(old["all_405_separate_primary_candidate_rows_after_exact"])
for path, expected in primary_before["protected_404_before"].items():
    assert path in current_expected and equal(current_expected[path], expected), path
current_expected.update(changes)
assert len(current_expected) == 407
current_before = v.rows(current_expected)
original_before = v.rows(primary_before["original_178_before"])
upstream_before = v.rows(old["all_232_original_frozen_upstream_rows_after_exact"])
indices_before = {name: v.check(row["path"], row) for name, row in primary_before["five_existing_indices_before"].items()}
pipeline_expected = current_before[PIPELINE_PATH]
assert pipeline_expected["sha256"] == "dc6ff0ae93d6147b4ac452929decbeafc263b8d6e2ca4df86b79bdfeff8fa327"
pipeline_copy = snapshot(PIPELINE_PATH, OUT / "before-primary-pipeline-guard-edit/rust/pipeline/src/upstream_platform.rs.asset", pipeline_expected)
pipeline_candidate_path = ROOT / "rust/pipeline/evidence/hosted-edf9d3c-platform-input-pin-repair-20261209/04-reviewed-platform-pin-candidate.rs.asset"
pipeline_candidate_copy = snapshot(pipeline_candidate_path, OUT / "separate-primary-pipeline-pin-candidate.rs.asset")
assert b'const BOOTSTRAP_MANIFEST: &str = "7e727f17249d73fd018ef4e790844951816f0e751ef371d76813f0dc6297dec0";' in pipeline_candidate_path.read_bytes()
for old_row in old["complete_new_owned_inventory_before_this_delivery_and_its_runner_streams"]:
    v.check(old_row["path"], old_row)
v.check(old["actual_consumed_native_executable_after_exact"]["path"], old["actual_consumed_native_executable_after_exact"])

disk_cmd, _ = command("01-5-disk-before-corrected-source-probe", ["df", "-k", str(OUT)])
assert disk_cmd["exit_code"] == 0
free = shutil.disk_usage(OUT).free
assert free >= MINIMUM_FREE_BEFORE_BUILD, {"available": free, "minimum": MINIMUM_FREE_BEFORE_BUILD}
assert not TARGET.exists(), "A new target is required; never consume the old target"

tree_cmd, tree_raw = command("01-exact-published-edf9d3c-complete-tree", ["git", "ls-tree", "-r", "-z", HEAD])
identity_cmd, identity_raw = command("01-exact-published-edf9d3c-tree-identity", ["git", "rev-parse", HEAD + "^{tree}"])
assert tree_cmd["exit_code"] == identity_cmd["exit_code"] == 0
tree = {}
for raw in tree_raw.split(b"\0"):
    if raw:
        metadata, path = raw.split(b"\t", 1)
        mode, kind, oid = metadata.decode().split()
        if kind == "blob":
            tree[path.decode()] = {"mode": mode, "blob": oid}
paths = sorted(old_source_paths | set(changes))
assert len(paths) == 38 and all(path in tree for path in paths)
stdin = ("\n".join(tree[path]["blob"] for path in paths) + "\n").encode()
blob_cmd, blob_raw = command("01-all-published-parent-source-blobs", ["git", "cat-file", "--batch"], stdin=stdin)
assert blob_cmd["exit_code"] == 0
cursor = 0
source_bindings = {}
diffs = {}
for path in paths:
    end = blob_raw.index(b"\n", cursor)
    oid, kind, size_text = blob_raw[cursor:end].decode().split()
    size = int(size_text)
    first = end + 1
    parent_body = blob_raw[first:first + size]
    assert kind == "blob" and oid == tree[path]["blob"] and len(parent_body) == size
    assert blob_raw[first + size:first + size + 1] == b"\n"
    assert hashlib.sha1(b"blob " + str(size).encode() + b"\0" + parent_body).hexdigest() == oid
    cursor = first + size + 1
    if path in changes:
        old_expected = primary_before["source_before"][path]
        assert old_expected["bytes"] == size and old_expected["sha256"] == hashlib.sha256(parent_body).hexdigest()
        parent_copy = emit(OUT / "published-parent-source" / (path + ".asset"), parent_body, int(tree[path]["mode"][-3:], 8))
        primary_copy = v.check(old_expected["snapshot"], old_expected)
        assert absolute(primary_copy["path"]).read_bytes() == parent_body
        working = snapshot(ROOT / path, FROZEN / path, changes[path])
        working_body = absolute(working["immutable_copy"]["path"]).read_bytes()
        if path == "rust/server-rs/src/port.rs":
            begin_token = b"    pub async fn scenario(platform: Platform, input: Value) -> Result<Value, String> {"
            end_token = b"\nfn web_headers("
            parent_begin, working_begin = parent_body.index(begin_token), working_body.index(begin_token)
            parent_end, working_end = parent_body.index(end_token), working_body.index(end_token)
            assert parent_body[:parent_begin] == working_body[:working_begin]
            assert parent_body[parent_end:] == working_body[working_end:]
            scope = "Only the ApiEngine::scenario implementation/impl closing span differs; every byte outside it equals the published parent."
        else:
            old_import = b"use serde_json::Value;\n"
            new_import = b"use serde_json::{Value, json};\n"
            assert parent_body.count(old_import) == 1
            projected_prefix = parent_body.replace(old_import, new_import)
            assert working_body.startswith(projected_prefix), path
            scope = "Only the exact one-line json macro import addition and appended regressions differ; every original function/assertion body remains byte-identical and no test is rerun."
        diff = "".join(difflib.unified_diff(parent_body.decode().splitlines(keepends=True), working_body.decode().splitlines(keepends=True),
            fromfile=HEAD + ":" + path, tofile="corrected-working-epoch:" + path))
        diffs[path] = emit(OUT / "source-differences" / (path.replace("/", "__") + ".patch.asset"), diff.encode())
        source_bindings[path] = {"published_parent": HEAD, "parent_tree": identity_raw.decode().strip(),
            "parent_Git_blob": oid, "parent_Git_mode": tree[path]["mode"], "parent_exact_source": parent_copy,
            "consumed_source_scope": "exact corrected working source, not the older parent Git blob",
            "working_source": working, "independent_change_scope": scope, "exact_diff": diffs[path]}
    else:
        old_binding = old_baseline["published_Rust_source_and_assets_frozen_with_actual_live_equality"][path]
        expected = old_binding["frozen_exact_body"]
        assert hashlib.sha256(parent_body).hexdigest() == expected["sha256"] and size == expected["bytes"]
        current = v.check(path, expected)
        frozen = emit(FROZEN / path, parent_body, int(tree[path]["mode"][-3:], 8))
        source_bindings[path] = {"published_parent": HEAD, "parent_tree": identity_raw.decode().strip(),
            "parent_Git_blob": oid, "parent_Git_mode": tree[path]["mode"],
            "consumed_source_scope": "unchanged exact published-parent source", "frozen_exact_source": frozen,
            "current_exact_source": current}
assert cursor == len(blob_raw)
assert absolute(source_bindings["rust/generation-core/tests/json_records.rs"]["working_source"]["immutable_copy"]["path"]).read_bytes() == absolute(source_bindings["rust/generation-core/tests/shipped/src/json_records.rs"]["working_source"]["immutable_copy"]["path"]).read_bytes()
assert tomllib.loads((FROZEN / "rust/rust-toolchain.toml").read_text())["toolchain"]["channel"] == "1.99.1"

probe_copies = {}
for name in ("Cargo.toml", "Cargo.lock", "src/main.rs"):
    expected = old["all_42_frozen_source_and_probe_inputs_after_exact"].get(str((OLD / "probe" / name).relative_to(ROOT)))
    if expected is None:
        assert name == "Cargo.lock", name
        expected = load(OLD / "02-2-source-bound-isolated-probe-lock-and-complete-dependency-graph.json")["private_probe_lock"]
    probe_copies[name] = snapshot(OLD / "probe" / name, PRIVATE / name, expected)
input_pack = checked(OLD / "02-native-method-literal-input-pack.json", old_baseline["native_literal_input_pack"])
literal_inputs = {row["label"]: v.check(row["exact_literal_input"]["path"], row["exact_literal_input"]) for row in old_baseline["all_19_literal_method_control_inputs"]}
assert len(literal_inputs) == 19

array_stdout = primary_edit["actual_Node_complete_stdout"]
array_stderr = primary_edit["actual_Node_complete_stderr"]
v.check(array_stdout["path"], array_stdout)
v.check(array_stderr["path"], array_stderr)
array_raw = absolute(array_stdout["path"]).read_bytes()
array_payload = json.loads(array_raw)
assert array_payload["Node_version"] == "v22.23.5"
assert array_payload["original_or_provider_handlers_executed"] is False
assert len(array_payload["actual_records"]) == 12 and len(array_payload["exact_inputs"]) == 6
assert [row["input"]["request"]["method"] for row in array_payload["exact_inputs"]] == [[method] for method in ["GET", "HEAD", "get", "POST", "OPTIONS", "options"]]
for path, expected in primary_edit["actual_Node_and_libnode_and_control_sources_before"].items():
    assert equal(expected, primary_edit["actual_Node_and_libnode_and_control_sources_after"][path])
    v.check(path, expected)
array_text = array_raw.decode()
array_match = re.search(r'"exact_inputs"\s*:\s*', array_text)
assert array_match is not None
decoded_array, array_end = json.JSONDecoder().raw_decode(array_text, array_match.end())
assert decoded_array == array_payload["exact_inputs"]
array_span = array_text[array_match.end():array_end]
control_metadata = [dict(row, method_kind="string", control_key=row["method_literal"]) for row in old_baseline["all_19_literal_method_control_inputs"]]
array_literal_rows = {}
for item in array_payload["exact_inputs"]:
    label = item["label"]
    pattern = r'"label"\s*:\s*' + re.escape(json.dumps(label)) + r'\s*,\s*"input"\s*:\s*'
    matches = list(re.finditer(pattern, array_span))
    assert len(matches) == 1
    parsed, span_end = json.JSONDecoder().raw_decode(array_span, matches[0].end())
    assert parsed == item["input"]
    raw_literal = array_span[matches[0].end():span_end].encode()
    method = parsed["request"]["method"][0]
    literal = emit(OUT / "literal-inputs" / ("array-method-bytes-" + method.encode().hex() + ".json.asset"), raw_literal)
    array_literal_rows[label] = literal
    control_metadata.append({"label": label, "method_literal": [method], "method_kind": "array",
        "control_key": "array-" + method, "exact_literal_input": literal,
        "input_path": str(absolute(literal["path"])),
        "exact_source_of_literal_JSON_token": array_stdout,
        "no_expected_output_or_oracle_value_is_in_native_executable_input": True})
all_literal_inputs = dict(literal_inputs, **array_literal_rows)
assert len(control_metadata) == len(all_literal_inputs) == 25
actual_pack = dump("01-exact-25-case-native-input-pack.json", {
    "schema": "krds/exact-native-method-counterpart-inputs@1", "repeat_count": 2,
    "cases": [{"label": row["label"], "input_path": str(absolute(row["exact_literal_input"]["path"]))} for row in control_metadata]})
f77_refusal_path = PRIMARY / "03-first-string-candidate-success-and-raw-value-source-refusal.json"
f77_refusal = load(f77_refusal_path)
assert f77_refusal["source_derived_raw_value_requirement_failed"] is True
f77_asset = v.check(f77_refusal["first_string_candidate_source"]["path"], f77_refusal["first_string_candidate_source"])
assert f77_asset["sha256"] == "f77ab789dcda6177afb62d0e9889e44affae856b63e69408c501f7773b31010e"

node_receipt = v.check(OLD / "05-additional-actual-Node-method-construction-execution-custody.json",
    {"bytes": 745557, "mode": 0o644, "sha256": "a9c9f96c1fbc3cb29a45d26f1c9395abc1274e665de3f7cad78eca7056a13d00"})
prior_node_receipt = v.check(old_baseline["retained_actual_Node_execution_custody"]["path"], old_baseline["retained_actual_Node_execution_custody"])
compiler_before = {name: v.check(row["path"], row) for name, row in old["actual_pinned_compiler_binaries_after_exact"].items()}
compiler_copies = {name: v.check(row["path"], row) for name, row in old["actual_compiler_binary_immutable_copies_after_exact"].items()}
compiler_libraries = v.rows(old["actual_resolved_compiler_linked_library_bytes_after_exact"])
manifest = v.check("rust/default-build/bootstrap/bootstrap-manifest.json", {"bytes": 1991, "mode": 0o644,
    "sha256": "7e727f17249d73fd018ef4e790844951816f0e751ef371d76813f0dc6297dec0"})
v.check("rust/research/platform-runner/upstream-runtime-fixtures.mjs", current_before["rust/research/platform-runner/upstream-runtime-fixtures.mjs"])
assert current_before["rust/research/platform-runner/upstream-runtime-fixtures.mjs"]["sha256"] == "f1a3b823507bed2ba4e954b200d164206eea46f9cb16a75a4211d29d800a89dd"
assert current_before[".github/workflows/rust-validation.yml"]["sha256"] == "e74106008f632fae4bfe1cf1896e8caf16b2cb9c5557e3df970d4f0fb9f4989c"
v.finish()
report = dump("01-frozen-corrected-source-originals-and-five-indices.json", {
    "schema": "krds/frozen-corrected-native-method-source-epoch@1", "recorded_utc": utc(), "task_id": TASK, "dispatch_id": DISPATCH,
    "published_parent": HEAD, "published_parent_tree": identity_raw.decode().strip(), "working_port_sha256": PORT_SHA256,
    "primary_before_receipt": seal(primary_before_path), "primary_reviewed_edit_receipt": seal(primary_edit_path),
    "old_failed_delivery": seal(old_delivery_path), "old_failed_companion": seal(old_companion_path),
    "all_407_current_expected_source_rows_before": current_before,
    "all_178_original_reference_rows_before": original_before, "all_232_upstream_rows_before": upstream_before,
    "all_five_raw_indices_before": indices_before, "all_38_exact_source_bindings": source_bindings,
    "all_three_source_transitions_have_explicit_before_after_scopes": True,
    "first_test_source_prefix_refusal_preserved_failed": first_refusal,
    "second_wrong_manifest_root_refusal_preserved_failed": second_refusal,
    "third_existing_input_pack_write_refusal_preserved_failed": third_refusal,
    "new_owned_probe_copies_of_unchanged_driver_manifest_and_private_lock": probe_copies,
    "reused_exact_native_input_pack": input_pack, "all_19_reused_literal_inputs": literal_inputs,
    "actual_25_case_native_input_pack": actual_pack, "all_25_literal_input_identities": all_literal_inputs,
    "all_25_literal_control_metadata": control_metadata,
    "retained_array_Node_stdout": array_stdout, "retained_array_Node_stderr": array_stderr,
    "retained_array_Node_12_observations_and_6_pairs": array_payload,
    "retained_array_Node_actual_source_and_tool_before_after": primary_edit,
    "f77_source_only_refusal": {"receipt": seal(f77_refusal_path), "record": f77_refusal, "source_asset": f77_asset},
    "private_pipeline_source_before_primary_guard_edit": pipeline_copy,
    "separate_primary_pipeline_pin_candidate": pipeline_candidate_copy,
    "one_primary_pipeline_guard_source_transition_authorized_after_this_freeze": True,
    "all_19_literal_control_metadata": old_baseline["all_19_literal_method_control_inputs"],
    "reused_36_actual_Node_observations_receipt": node_receipt, "retained_previous_Node_get_receipt": prior_node_receipt,
    "actual_pinned_compiler_binary_inputs": compiler_before, "retained_compiler_binary_copies": compiler_copies,
    "resolved_compiler_library_inputs": compiler_libraries,
    "compiler_non_file_system_linkage_snapshot_limits": old["compiler_non_file_system_linkage_individual_snapshot_limits"],
    "unchanged_bootstrap_manifest": manifest, "manifest_does_not_seal_modified_shared_port": True,
    "published_parent_tree_and_raw_source_commands": {"tree": tree_cmd, "identity": identity_cmd, "blobs": blob_cmd},
    "disk_before_build_preparation": {"command": disk_cmd, "available_bytes": free, "minimum_bytes": MINIMUM_FREE_BEFORE_BUILD},
    "new_dedicated_target": str(TARGET), "primary_separate_test_target_not_consumed": str(ROOT / "rust/build/hosted-edf9d3c-native-method-core-1/target"),
    "old_private_target_expected_inventory_is_bound_by_old_failed_delivery": True,
    "source_original_or_index_mutation_by_this_reviewer": False,
    "old_eight_admission_and_four_Vercel_failures_stay_historical_failed": True,
    "all_24_wire_skips_and_19_archival_limits_remain_unqualified": True,
    "source_epoch_frozen_and_initial_preservation_passed": True})
print(json.dumps({"baseline": report, "working_port_sha256": PORT_SHA256,
    "source_files": 38, "current_rows": 407, "original_rows": 178, "upstream_rows": 232,
    "five_indices_preserved": True, "available_bytes": free, "Node_controls_reexecuted": False}))




