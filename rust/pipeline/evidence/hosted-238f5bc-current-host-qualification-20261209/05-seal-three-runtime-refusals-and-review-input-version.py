"""Bind the three actual first refusals and both exact reviewed input versions."""
from datetime import datetime, timezone
from pathlib import Path
import hashlib
import json
import os
import stat
import subprocess

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent
ARTIFACT = OUT / "official-platform-artifact/pipeline/target/ci"
REPORT = OUT / "06-first-three-provider-refusals-and-exact-version-review.json"
ASSETS = OUT / "06-before-reference-repair"
NEW = "7e727f17249d73fd018ef4e790844951816f0e751ef371d76813f0dc6297dec0"
OLD = "3e7bc92314724778c9587aa209d8beaf9d5aacb7d9994ec7fe547d707324beae"


def seal(path):
    raw = path.read_bytes()
    return {"bytes": len(raw), "sha256": hashlib.sha256(raw).hexdigest(),
            "mode": stat.S_IMODE(path.stat().st_mode)}


def binding(path):
    return {"path": str(path.relative_to(ROOT)), **seal(path)}


assert not REPORT.exists() and not ASSETS.exists()
ASSETS.mkdir()
manifest_path = "rust/default-build/bootstrap/bootstrap-manifest.json"
current = (ROOT / manifest_path).read_bytes()
previous_command = ["git", "show", "4adbd99dada0d052ebd3e61919f197ff9800f878:" + manifest_path]
previous = subprocess.run(previous_command, cwd=ROOT, capture_output=True, check=True).stdout
assert hashlib.sha256(current).hexdigest() == NEW
assert hashlib.sha256(previous).hexdigest() == OLD
old_manifest, new_manifest = json.loads(previous), json.loads(current)
old_input, new_input = dict(old_manifest["inputs"]), dict(new_manifest["inputs"])
loader = "rust/default-build/bootstrap-loader.mjs"
old_loader, new_loader = old_input.pop(loader), new_input.pop(loader)
assert old_input == new_input and len(new_input) == 10
assert {k: v for k, v in old_manifest.items() if k != "inputs"} \
    == {k: v for k, v in new_manifest.items() if k != "inputs"}
actual_inputs = {}
for relative, expected in new_manifest["inputs"].items():
    actual = seal(ROOT / relative)
    assert actual["bytes"] == expected["bytes"] and actual["sha256"] == expected["sha256"]
    actual_inputs[relative] = actual
binary = new_manifest["binary"]
assert seal(ROOT / binary["path"]) == {k: binary[k] for k in ["bytes", "sha256", "mode"]}
old_source_path = ROOT / "rust/research/platform-runner/upstream-runtime-fixtures.mjs"
old_source = old_source_path.read_bytes()
assert OLD.encode() in old_source and NEW.encode() not in old_source
for name, raw in [("previous-reviewed-manifest.json.asset", previous),
                  ("current-reviewed-manifest.json.asset", current),
                  ("upstream-runtime-fixtures-before.mjs.asset", old_source)]:
    path = ASSETS / name
    path.open("xb").write(raw)
    os.chmod(path, 0o644)
failures = []
for directory, runtime, command_number in [
        ("platform", "vercel-runtime.json", "019"),
        ("default-platforms", "default-vercel-runtime.json", "012"),
        ("default-bootstrap", "bootstrap-vercel-runtime.json", "016")]:
    folder = ARTIFACT / directory
    report = json.loads((folder / runtime).read_bytes())
    command_log = json.loads((folder / "commands.json").read_bytes())
    command = command_log["events"][-1]
    assert command["exit_code"] == 1 and command["timed_out"] is False
    assert report["passed"] is False and len(report["failures"]) == 1
    assert report["failures"][0]["id"] == "immutable-upstream-provider-qualification"
    assert NEW in report["failures"][0]["error"] and OLD in report["failures"][0]["error"]
    assert report["upstream_cases"] == [] and len(report["skipped"]) == 24
    streams = {}
    for channel in ["stdout", "stderr"]:
        path = folder / (command_number + "." + channel)
        actual = binding(path)
        assert actual["bytes"] == command[channel]["bytes"]
        assert actual["sha256"] == command[channel]["sha256"]
        streams[channel] = actual
    failures.append({"scope": directory, "runtime_report": binding(folder / runtime),
                     "commands": binding(folder / "commands.json"), "actual_last_command": command,
                     "streams": streams, "unchanged_exact_first_failure": report["failures"][0],
                     "completed_fixture_count": len(report["cases"]),
                     "requests": sum(case["requests"] for case in report["cases"]),
                     "unexecuted_original_skips": report["skipped"],
                     "upstream_case_count": 0, "following_workerd_invoked": False})
independent = OUT / "06-independent-owner-log-review"
independent.mkdir()
for name, expected_sha in [
    ("official-platform-job-147648100315.log", "45eee5f3c0058284ee3d13a449d8d882bfb47c63b6c54392cc84dd80d1e503f7"),
    ("compact-platform-log-review.json", "90f552fe5fbd68c061d260acc4d2de8ae3912e7689401b10c60513f5deef630c")]:
    original = Path("/tmp/krds-238-platform-log-bzm4sxgt") / name
    before = seal(original)
    assert before["sha256"] == expected_sha
    retained = independent / name
    retained.open("xb").write(original.read_bytes())
    os.chmod(retained, before["mode"])
    assert seal(retained) == before == seal(original)
head_tree = subprocess.run(["git", "rev-parse", "HEAD^{tree}"], cwd=ROOT,
                           capture_output=True, text=True, check=True).stdout.strip()
assert head_tree == "eb05978687ab08cc0d3271f03eb4f5a8b51c24da"
record = {"schema": "krds/three-current-provider-first-refusals-and-exact-version-review@1",
          "recorded_utc": datetime.now(timezone.utc).isoformat(),
          "published_head": "238f5bcae0541d854570bab78f5cdd2c198842a3", "run_id": 48114476408,
          "actual_test_merge": "ea0335a326c8e191d91b74961a0adf13b820f0fe",
          "published_and_actual_test_merge_tree": head_tree,
          "three_exact_runtime_failures": failures,
          "reviewed_previous_manifest_sha256": OLD, "reviewed_current_manifest_sha256": NEW,
          "previous_manifest_git_command": previous_command,
          "only_manifest_input_difference": {"path": loader, "previous": old_loader, "current": new_loader},
          "other_ten_actual_inputs_and_ELF_unchanged": True, "eleven_actual_inputs": actual_inputs,
          "actual_ELF": binding(ROOT / binary["path"]),
          "current_final_bootstrap_rs": binding(ROOT / "rust/pipeline/src/bootstrap.rs"),
          "pre_edit_assets": [binding(path) for path in sorted(ASSETS.iterdir())],
          "independent_owner_log_review": [binding(path) for path in sorted(independent.iterdir())],
          "source_repair": "Retain the exact assertion and select the separately reviewed current manifest hash.",
          "actual_preview_config_payload_or_same_failure_cause_claimed": False,
          "current_whole_provider_or_whole_migration_qualification": False,
          "first_refusals_index_refusals_24_skips_and_19_limits_remain_unchanged": True,
          "passed": True}
REPORT.open("x").write(json.dumps(record, ensure_ascii=False, indent=2) + "\n")
print(json.dumps({"receipt": binding(REPORT), "custody_and_input_review_passed": True,
                  "whole_provider_qualification_passed": False, "three_first_runtime_refusals": len(failures)}))
