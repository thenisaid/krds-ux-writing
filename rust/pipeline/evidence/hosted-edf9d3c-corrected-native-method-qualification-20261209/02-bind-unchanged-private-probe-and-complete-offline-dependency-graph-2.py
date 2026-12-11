"""Bind a fresh offline graph to exact previously sealed dependency bytes."""
import json
from pathlib import Path
import runpy
import tomllib

globals().update(runpy.run_path(str(Path(__file__).with_name("00-corrected-native-method-common-3.py"))))
baseline_path = OUT / "01-frozen-corrected-source-originals-and-five-indices.json"
baseline = load(baseline_path)
assert baseline["source_epoch_frozen_and_initial_preservation_passed"]
old_preparation_path = OLD / "02-2-source-bound-isolated-probe-lock-and-complete-dependency-graph.json"
checked(old_preparation_path, {"bytes": 4196014, "mode": 0o644,
    "sha256": "29acedb165f425f187eeba02f502b5591c39d710aca0dbb1604c770114086150"})
old_preparation = load(old_preparation_path)
canonical_lock = checked(FROZEN / "rust/generation-core/Cargo.lock",
    baseline["all_38_exact_source_bindings"]["rust/generation-core/Cargo.lock"]["frozen_exact_source"])
private_lock = checked(PRIVATE / "Cargo.lock", baseline["new_owned_probe_copies_of_unchanged_driver_manifest_and_private_lock"]["Cargo.lock"]["immutable_copy"])
canonical_bytes = (FROZEN / "rust/generation-core/Cargo.lock").read_bytes()
probe_root = b'\n[[package]]\nname = "krds-native-method-counterpart"\nversion = "0.1.0"\ndependencies = [\n "krds-generation-core",\n "serde_json",\n "tokio",\n]\n'
assert (PRIVATE / "Cargo.lock").read_bytes() == canonical_bytes + probe_root
assert tomllib.loads((PRIVATE / "Cargo.lock").read_text())["package"][:-1] == tomllib.loads(canonical_bytes.decode())["package"]
argv = [str(CARGO), "metadata", "--offline", "--locked", "--format-version", "1",
    "--filter-platform", "aarch64-apple-darwin", "--manifest-path", str(PRIVATE / "Cargo.toml")]
metadata_cmd, raw = command("02-actual-corrected-source-offline-locked-Cargo-graph", argv, overrides=compiler_environment())
assert metadata_cmd["exit_code"] == 0 and not metadata_cmd["timeout"]
metadata = json.loads(raw)
packages = {entry["id"]: entry for entry in metadata["packages"]}
root_package = packages[metadata["resolve"]["root"]]
assert root_package["name"] == "krds-native-method-counterpart" and root_package["version"] == "0.1.0"
assert root_package["manifest_path"] == str(PRIVATE / "Cargo.toml") and root_package["source"] is None
assert metadata["target_directory"] == str(TARGET)
v = Verifier()
third_party_manifests = {}
for package in metadata["packages"]:
    if package["source"] is not None:
        expected = old_preparation["all_third_party_dependency_manifests_before_build"][package["id"]]
        assert package == expected["package"], package["id"]
        assert expected["manifest"]["path"] == package["manifest_path"]
        third_party_manifests[package["id"]] = {
            "manifest": v.check(package["manifest_path"], expected["manifest"]), "package": package}
    else:
        assert Path(package["manifest_path"]).is_relative_to(OUT), package["manifest_path"]
assert len(packages) == 128 and len(third_party_manifests) == 125
registry_after = v.rows(old_preparation["all_third_party_package_source_files_before_build"])
assert len(registry_after) == 5618
source_files = {}
for path, binding in baseline["all_38_exact_source_bindings"].items():
    frozen = binding["working_source"]["immutable_copy"] if "working_source" in binding else binding["frozen_exact_source"]
    source_files[frozen["path"]] = v.check(frozen["path"], frozen)
for name, copy in baseline["new_owned_probe_copies_of_unchanged_driver_manifest_and_private_lock"].items():
    row = copy["immutable_copy"]
    source_files[row["path"]] = v.check(row["path"], row)
for package in metadata["packages"]:
    if package["source"] is None:
        path = Path(package["manifest_path"])
        row = v.identity(path)
        assert row["path"] in source_files, row
v.check(PRIVATE / "Cargo.lock", private_lock)
v.finish()
inventory = dump("02-complete-source-and-dependency-file-custody.json", {
    "schema": "krds/corrected-native-method-complete-source-dependency-inventory@1",
    "all_frozen_source_and_probe_files": source_files,
    "all_125_exact_registry_package_manifest_and_graph_records": third_party_manifests,
    "all_5618_unchanged_registry_dependency_file_identities": registry_after,
    "actual_complete_dependency_graph": metadata,
})
report = dump("02-private-probe-lock-and-full-dependency-graph-custody.json", {
    "schema": "krds/corrected-native-method-private-probe-preparation@1", "recorded_utc": utc(),
    "task_id": TASK, "dispatch_id": DISPATCH, "exact_source_epoch": seal(baseline_path),
    "complete_source_dependency_inventory": inventory, "canonical_lock": canonical_lock,
    "private_lock": private_lock, "private_lock_exact_canonical_bytes_plus_only_probe_root": True,
    "actual_offline_locked_metadata_command": metadata_cmd,
    "dependency_packages": len(packages), "registry_manifest_count": len(third_party_manifests),
    "registry_file_count": len(registry_after), "all_registry_bytes_equal_previously_verified_inventory": True,
    "old_unchanged_dependency_inventory_receipt": seal(old_preparation_path),
    "compiler_environment": compiler_environment(), "dedicated_target": str(TARGET),
    "no_original_record_test_Node_control_or_provider_execution": True,
    "preparation_and_complete_source_dependency_custody_passed": True})
print(json.dumps({"preparation": report, "inventory": inventory,
    "dependency_packages": 128, "registry_source_files": 5618, "old_dependencies_unchanged": True}))

