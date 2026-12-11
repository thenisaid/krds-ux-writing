"""Apply only the reviewed validator edit after the method-source freeze."""
from datetime import datetime, timezone
from pathlib import Path
import hashlib
import json
import os

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent
METHOD = ROOT / "rust/pipeline/evidence/hosted-edf9d3c-native-method-repair-20261209"
HELPER = ROOT / "rust/pipeline/evidence/hosted-edf9d3c-corrected-native-method-qualification-20261209"


def seal(path):
    body = path.read_bytes()
    return {"bytes": len(body), "sha256": hashlib.sha256(body).hexdigest(),
            "mode": path.stat().st_mode & 0o777}


def binding(path):
    return {"path": str(path.relative_to(ROOT)), **seal(path)}


freeze_path = HELPER / "01-frozen-corrected-source-originals-and-five-indices.json"
assert seal(freeze_path) == {"bytes": 434045, "mode": 0o644,
                           "sha256": "08fd49e25e463687f9ac784d1add935fa335aff0eb30df5e124a024d13e7d21f"}
freeze = json.loads(freeze_path.read_text())
assert freeze["source_epoch_frozen_and_initial_preservation_passed"]
assert freeze["one_primary_pipeline_guard_source_transition_authorized_after_this_freeze"]
baseline = json.loads((METHOD / "00-before-functional-source-originals-five-indices-and-first-failures.json").read_text())
relative = "rust/pipeline/src/upstream_platform.rs"
source = ROOT / relative
candidate = OUT / "04-reviewed-platform-pin-candidate.rs.asset"
assert seal(candidate) == {"bytes": 28117, "mode": 0o644,
                         "sha256": "3a6af14dfd7bede4ef07e67207b70785325164b8a435a9290e73b15f78d1707f"}
assert seal(source)["sha256"] == "dc6ff0ae93d6147b4ac452929decbeafc263b8d6e2ca4df86b79bdfeff8fa327"
assert source.read_bytes() == (HELPER / "before-primary-pipeline-guard-edit/rust/pipeline/src/upstream_platform.rs.asset").read_bytes()
assert seal(ROOT / "rust/server-rs/src/port.rs")["sha256"] == freeze["working_port_sha256"]
assert seal(ROOT / "rust/generation-core/tests/json_records.rs")["sha256"] == "acf900349bcddfd21dae30cf746fc44178afad898ab73aaa4ae40f3a04287bca"
assert (ROOT / "rust/generation-core/tests/json_records.rs").read_bytes() == (ROOT / "rust/generation-core/tests/shipped/src/json_records.rs").read_bytes()
protected_before = {path: seal(ROOT / path) for path in baseline["protected_404_before"]}
original_before = {path: seal(ROOT / path) for path in baseline["original_178_before"]}
indices_before = {name: {"path": row["path"], **seal(Path(row["path"]))}
                  for name, row in baseline["five_existing_indices_before"].items()}
assert original_before == baseline["original_178_before"]
assert indices_before == baseline["five_existing_indices_before"]
for path, expected in baseline["protected_404_before"].items():
    if path not in baseline["source_before"]:
        assert protected_before[path] == expected, path
source_before = binding(source)
source.write_bytes(candidate.read_bytes())
os.chmod(source, 0o644)
source_after = binding(source)
assert seal(source) == seal(candidate)
protected_after = {path: seal(ROOT / path) for path in protected_before}
assert {path for path in protected_before if protected_before[path] != protected_after[path]} == {relative}
assert {path: seal(ROOT / path) for path in original_before} == original_before
assert {name: {"path": row["path"], **seal(Path(row["path"]))} for name, row in indices_before.items()} == indices_before
record = {"schema": "krds/applied-independent-platform-pin-source-epoch@1", "recorded_utc": datetime.now(timezone.utc).isoformat(),
          "published_parent": baseline["parent"], "helper_completed_source_freeze": binding(freeze_path),
          "source_before": source_before, "reviewed_candidate": binding(candidate), "source_after": source_after,
          "all_other_protected_source_rows_unchanged": True, "original_178_unchanged": original_before,
          "five_indices_unchanged": indices_before, "method_source_and_two_tests_unchanged": True,
          "existing_observed_byte_and_mode_checks_retained": True, "exact_version_check_retained": True,
          "previous_manifest_and_one_byte_manifest_and_config_refusals_required": True,
          "pipeline_execution_or_new_head_runtime_qualification_claimed": False,
          "external_provider_config_resealed_or_modified": False, "passed": True}
path = OUT / "11-applied-reviewed-platform-source-after-helper-freeze.json"
with path.open("x") as stream:
    stream.write(json.dumps(record, ensure_ascii=False, indent=2) + "\n")
print(json.dumps({"receipt": binding(path), "source_after": source_after, "passed": True}))
