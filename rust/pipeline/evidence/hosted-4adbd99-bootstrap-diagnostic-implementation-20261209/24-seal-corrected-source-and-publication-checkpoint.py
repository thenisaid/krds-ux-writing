"""Seal the reviewed candidate while keeping historical inputs and indices exact."""
from datetime import datetime, timezone
from pathlib import Path
import hashlib
import json
import os
import stat
import subprocess

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent
BUILD = ROOT / "rust/build/hosted-a7623c0-1"
ENV = {**os.environ, "GIT_OPTIONAL_LOCKS": "0"}
HEAD = "4adbd99dada0d052ebd3e61919f197ff9800f878"


def seal(path):
    metadata = path.lstat()
    assert stat.S_ISREG(metadata.st_mode), str(path)
    raw = path.read_bytes()
    return {"bytes": len(raw), "sha256": hashlib.sha256(raw).hexdigest(),
            "mode": stat.S_IMODE(metadata.st_mode)}


def identity(row):
    return {key: row[key] for key in ("bytes", "sha256", "mode")}


def binding(path):
    return {"path": str(path.relative_to(ROOT)), **seal(path)}


def load(path):
    return json.loads(path.read_bytes())


assert subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, env=ENV).decode().strip() == HEAD
before_path = OUT / "00-before-source-and-index-checkpoint.json"
before = load(before_path)
epoch_path = OUT / "15-corrected-source-and-exact-manifest-version.json"
epoch = load(epoch_path)
assert seal(epoch_path)["sha256"] == "b89df7aefd3dfccf10e413a7258dde0f6b8e2e509bcec59eb4dfb180e1c06ecd"
assert len(epoch["source_files"]) == 6
source_files = {}
for path, row in epoch["source_files"].items():
    assert seal(ROOT / path) == identity(row), path
    assert seal(ROOT / row["path"]) == identity(row), row["path"]
    source_files[path] = seal(ROOT / path)

unchanged = {}
changes = {}
for path, original in before["protected_inputs"].items():
    current = seal(ROOT / path)
    if path in source_files:
        changes[path] = {"before": original, "after": current}
    else:
        assert current == original, path
        unchanged[path] = current
assert set(changes) == set(before["protected_inputs"]) & set(source_files)
assert len(changes) + len(unchanged) == len(before["protected_inputs"]) == 401
shared = Path(before["shared_index"]["path"])
previous_private = ROOT / before["current_private_index"]["path"]
assert seal(shared) == identity(before["shared_index"])
assert seal(previous_private) == identity(before["current_private_index"])
previous_checkpoint = ROOT / before["current_checkpoint"]["path"]
assert seal(previous_checkpoint) == identity(before["current_checkpoint"])

reference_manifest = ROOT / "rust/upstream-reference/fd64901/source-manifest.json"
reference = load(reference_manifest)
rows = reference["all_upstream_tracked_files"]
assert isinstance(rows, dict) and len(rows) == 232
upstream = {}
for path, row in rows.items():
    candidate = ROOT / reference["source_root"] / path
    assert seal(candidate) == identity(row), path
    raw = candidate.read_bytes()
    assert hashlib.sha1(b"blob " + str(len(raw)).encode() + b"\0" + raw).hexdigest() == row["git_blob"], path
    upstream[str(candidate.relative_to(ROOT))] = seal(candidate)

manifest_path = ROOT / "rust/default-build/bootstrap/bootstrap-manifest.json"
manifest = load(manifest_path)
old_manifest = json.loads(subprocess.check_output(
    ["git", "show", HEAD + ":rust/default-build/bootstrap/bootstrap-manifest.json"], cwd=ROOT, env=ENV))
assert seal(manifest_path)["sha256"] == "7e727f17249d73fd018ef4e790844951816f0e751ef371d76813f0dc6297dec0"
assert len(manifest["inputs"]) == 11
changed_seals = [path for path, row in manifest["inputs"].items() if row != old_manifest["inputs"][path]]
assert changed_seals == ["rust/default-build/bootstrap-loader.mjs"]
assert manifest["binary"] == old_manifest["binary"]
manifest_inputs = {}
for path, row in manifest["inputs"].items():
    current = seal(ROOT / path)
    assert {key: current[key] for key in ("bytes", "sha256")} == row, path
    manifest_inputs[path] = current
elf = ROOT / epoch["native_ELF"]["path"]
assert seal(elf) == identity(epoch["native_ELF"])
assert seal(elf)["mode"] == 0o755

expected_checks = {
    "16-corrected-complete-disclosure-and-invocation-controls-2.json": "f8d3bb4d84dea7d94b05784cfedd8f62de9c31202224207ecb884a09342e9a02",
    "17-corrected-manifest-bootstrap-boundary-controls-3.json": "358eece67b4ccc0abb51456a864342a483e3e35e43ca8bf163155cfccb611cbc",
    "18-corrected-workflow-pinned-actionlint-1.json": "5a1a7952f8b2ef83ce9202bb71bd2106a5ef2c38cbbd380a64427b0b56b3963d",
    "19-corrected-pipeline-strict-clippy-1.json": "353b8d4d46e0b710de707569d8f964a9d2763eb062df2e57959ce7d4e03f699c",
    "20-corrected-upstream-strict-clippy-1.json": "6ddaf3706c06b57af5aa831548055247d6bb16089e7099f01f2d678af9ba8fa8",
    "21-corrected-pipeline-release-cli-build-1.json": "a2eb6139c20600d09739d581d027bcb16846105ba124da64ff31ce03c106c7e7",
}
checks = {}
for name, digest in expected_checks.items():
    path = OUT / name
    assert seal(path)["sha256"] == digest, name
    receipt = load(path)
    assert receipt["passed"] and receipt["exit_code"] == 0 and not receipt["timed_out"]
    for key in ("stdout", "stderr"):
        assert seal(ROOT / receipt[key]["path"]) == identity(receipt[key]), name
    assert receipt["source_inputs_before"] == receipt["source_inputs_after"]
    for path, row in receipt["source_inputs_after"].items():
        assert seal(ROOT / path) == row, path
    checks[name] = {"receipt": binding(OUT / name), "command": receipt["command"],
                    "passed": True, "source_and_stream_custody_passed": True}

deadline_path = OUT / "07-four-native-production-deadline-controls-and-executable-custody.json"
deadline = load(deadline_path)
assert deadline["passed"] and deadline["all_four_native_header_body_paths_pass"]
for path, row in deadline["source_inputs_after"].items():
    if path not in source_files:
        assert seal(ROOT / path) == row, path
for row in (deadline["actual_executed_binary"], deadline["immutable_executed_binary_copy"]):
    assert seal(ROOT / row["path"]) == identity(row)
deadline_test = "rust/upstream-qualification/tests/production_deadline.rs"
assert deadline["source_inputs_after"][deadline_test] == seal(ROOT / deadline_test)

cli = BUILD / "bootstrap-diagnostic-test-target-1/release/krds-pipeline"
cli_before = seal(cli)
cli_copy = BUILD / "current-bootstrap-diagnostic-pipeline-release-1.asset"
with cli_copy.open("xb") as retained:
    retained.write(cli.read_bytes())
cli_copy.chmod(cli_before["mode"])
assert seal(cli) == seal(cli_copy) == cli_before
assert seal(shared) == identity(before["shared_index"])
assert seal(previous_private) == identity(before["current_private_index"])

historical_names = [
    "09-actual-bootstrap-boundary-controls-1.stdout",
    "09-actual-bootstrap-boundary-controls-1.stderr",
    "10-recovered-first-09-compile-and-receipt-failure.json",
    "14-first-actual-shadowed-numeric-disclosure-regression-1.json",
    "14-first-actual-shadowed-numeric-disclosure-regression-1.stdout",
    "14-first-actual-shadowed-numeric-disclosure-regression-1.stderr",
    "14-first-source-and-actual-disclosure-refusals.json",
]
record = {
    "schema": "krds/corrected-bootstrap-diagnostic-publication-source-checkpoint@1",
    "recorded_utc": datetime.now(timezone.utc).isoformat(), "published_parent": HEAD,
    "source_epoch": binding(epoch_path), "source_files": source_files,
    "first_expected_input_count_refusal": binding(OUT / "22-first-expected-input-count-refusal-1.json"),
    "first_owned_verifier_syntax_refusal": binding(OUT / "23-corrected-preservation-checkpoint-command-2.json"),
    "changed_prior_selected_protected_inputs": changes,
    "new_test_source": "rust/default-build/tests/bootstrap-loader-diagnostics.mjs",
    "all_other_prior_selected_protected_input_bytes_and_modes_unchanged": unchanged,
    "additional_source_paths_outside_prior_selected_set": sorted(set(source_files) - set(before["protected_inputs"])),
    "previous_exact_published_checkpoint": binding(previous_checkpoint),
    "all_232_frozen_upstream_blobs_and_modes_verified": upstream,
    "manifest": binding(manifest_path), "manifest_input_rows": manifest_inputs,
    "only_changed_manifest_input_seal": changed_seals,
    "all_other_ten_manifest_input_seals_unchanged": True, "unchanged_native_ELF": binding(elf),
    "passing_corrected_source_commands": checks,
    "four_actual_native_deadline_controls": binding(deadline_path),
    "production_deadline_source_inputs_unchanged_since_actual_execution": True,
    "actual_workerd_header_expiry_not_claimed_by_native_controls": True,
    "pipeline_release_binary": binding(cli), "immutable_pipeline_release_copy": binding(cli_copy),
    "pipeline_release_build_source_and_stream_receipt": binding(OUT / "21-corrected-pipeline-release-cli-build-1.json"),
    "shared_index": {"path": str(shared), **seal(shared)},
    "previous_private_publication_index": binding(previous_private),
    "both_existing_index_versions_preserved": True,
    "original_compile_receipt_and_disclosure_failures_remain_failed": [binding(OUT / name) for name in historical_names],
    "historical_original_index_refusals_remain_failed_with_unknown_cause": True,
    "fresh_exact_published_head_CI_and_actual_provider_input_diagnosis": "pending",
    "external_preview_original_byte_mismatch_corrected": False,
    "whole_migration_completion_or_merge_readiness_claimed": False,
    "passed": True,
}
path = OUT / "24-corrected-source-binary-manifest-and-preservation-checkpoint.json"
path.open("x").write(json.dumps(record, ensure_ascii=False, indent=2) + "\n")
print(json.dumps({"checkpoint": binding(path), "source_files": len(source_files),
                  "preserved_protected_inputs": len(unchanged), "frozen_upstream_blobs": len(upstream),
                  "pipeline_release_binary": binding(cli_copy), "passed": True}))
