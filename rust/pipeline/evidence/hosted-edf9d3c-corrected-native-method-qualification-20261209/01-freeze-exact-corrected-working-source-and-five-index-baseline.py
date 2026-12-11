"""Bind working-port bytes separately from the immutable published parent."""
import difflib
import json
from pathlib import Path
import runpy
import shutil
import tomllib

globals().update(runpy.run_path(str(Path(__file__).with_name("00-corrected-native-method-common.py"))))
v = Verifier()
primary_before_path = PRIMARY / "00-before-functional-source-originals-five-indices-and-first-failures.json"
primary_edit_path = PRIMARY / "01-reviewed-source-method-normalization-and-pinned-format.json"
primary_before, primary_edit = load(primary_before_path), load(primary_edit_path)
assert primary_before["passed"] and primary_edit["passed"] and primary_before["parent"] == primary_edit["parent"] == HEAD
old_delivery_path = absolute(primary_before["first_actual_native_method_failure_delivery"]["path"])
old_companion_path = absolute(primary_before["first_actual_native_method_failure_companion"]["path"])
v.check(old_delivery_path, primary_before["first_actual_native_method_failure_delivery"])
v.check(old_companion_path, primary_before["first_actual_native_method_failure_companion"])
old = load(old_delivery_path)
old_baseline_path = OLD / "01-frozen-primary-candidate-original-native-source-tool-input-and-index-baseline.json"
old_baseline = load(old_baseline_path)
old_source_paths = set(old_baseline["published_Rust_source_and_assets_frozen_with_actual_live_equality"])
changes = primary_edit["source_after_format"]
assert set(changes) == {"rust/server-rs/src/port.rs", "rust/generation-core/tests/json_records.rs", "rust/generation-core/tests/shipped/src/json_records.rs"}
assert changes["rust/server-rs/src/port.rs"] == {"bytes": 73196, "sha256": PORT_SHA256, "mode": 0o644}
assert all(changes[path] == {"bytes": 7425, "sha256": TEST_SHA256, "mode": 0o644} for path in changes if path != "rust/server-rs/src/port.rs")
current_expected = dict(old["all_405_separate_primary_candidate_rows_after_exact"])
for path, expected in primary_before["protected_404_before"].items():
    assert path in current_expected and equal(current_expected[path], expected), path
current_expected.update(changes)
assert len(current_expected) == 407
current_before = v.rows(current_expected)
original_before = v.rows(primary_before["original_178_before"])
upstream_before = v.rows(old["all_232_original_frozen_upstream_rows_after_exact"])
indices_before = {name: v.check(row["path"], row) for name, row in primary_before["five_existing_indices_before"].items()}

disk_cmd, _ = command("01-disk-before-corrected-source-probe", ["df", "-k", str(OUT)])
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
            assert working_body.startswith(parent_body), path
            scope = "Every original test-source byte is an unchanged exact prefix; additive regressions are separately frozen and are not executed by this probe."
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
        expected = load(OLD / "02-2-source-bound-isolated-probe-lock-and-complete-dependency-graph.json")["private_probe_lock"]
    probe_copies[name] = snapshot(OLD / "probe" / name, PRIVATE / name, expected)
input_pack = checked(OLD / "02-native-method-literal-input-pack.json", old_baseline["native_literal_input_pack"])
literal_inputs = {row["label"]: v.check(row["exact_literal_input"]["path"], row["exact_literal_input"]) for row in old_baseline["all_19_literal_method_control_inputs"]}
assert len(literal_inputs) == 19
node_receipt = v.check(OLD / "05-additional-actual-Node-method-construction-execution-custody.json",
    {"bytes": 745557, "mode": 0o644, "sha256": "a9c9f96c1fbc3cb29a45d26f1c9395abc1274e665de3f7cad78eca7056a13d00"})
prior_node_receipt = v.check(old_baseline["retained_actual_Node_execution_custody"]["path"], old_baseline["retained_actual_Node_execution_custody"])
compiler_before = {name: v.check(row["path"], row) for name, row in old["actual_pinned_compiler_binaries_after_exact"].items()}
compiler_copies = {name: v.check(row["path"], row) for name, row in old["actual_compiler_binary_immutable_copies_after_exact"].items()}
compiler_libraries = v.rows(old["actual_resolved_compiler_linked_library_bytes_after_exact"])
manifest = v.check("bootstrap/bootstrap-manifest.json", {"bytes": 1991, "mode": 0o644,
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
    "new_owned_probe_copies_of_unchanged_driver_manifest_and_private_lock": probe_copies,
    "reused_exact_native_input_pack": input_pack, "all_19_reused_literal_inputs": literal_inputs,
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
