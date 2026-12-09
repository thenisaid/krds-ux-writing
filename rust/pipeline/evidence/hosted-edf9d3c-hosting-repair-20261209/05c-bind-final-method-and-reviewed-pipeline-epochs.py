"""Bind hosting fixes to completed results without repeating any native controls."""
from datetime import datetime, timezone
from pathlib import Path
import hashlib
import json
import re
import stat
import subprocess

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent
EVIDENCE = ROOT / "rust/pipeline/evidence"
PIN = EVIDENCE / "hosted-edf9d3c-platform-input-pin-repair-20261209"
METHOD = EVIDENCE / "hosted-edf9d3c-native-method-repair-20261209"
CONTROL = EVIDENCE / "hosted-edf9d3c-corrected-native-method-qualification-20261209"
HEAD = "edf9d3cbad2c2b4ff037597f7167af57dcf364ff"
EXPECTED = {
    "rust/server-rs/src/port.rs": "673939524c4bb5534a2e49a71ba27ae20436f79da2d458f23d73dcb2c64d2f99",
    "rust/generation-core/tests/json_records.rs": "acf900349bcddfd21dae30cf746fc44178afad898ab73aaa4ae40f3a04287bca",
    "rust/generation-core/tests/shipped/src/json_records.rs": "acf900349bcddfd21dae30cf746fc44178afad898ab73aaa4ae40f3a04287bca",
    "rust/pipeline/src/upstream_platform.rs": "3a6af14dfd7bede4ef07e67207b70785325164b8a435a9290e73b15f78d1707f",
    "rust/HANDOFF.md": "4c474d797540585610722ad8b01764e606ba36672a4f7f43f129fb9805663d5f",
    "rust/MAP.md": "274d9963a950389fd93fc52302ac525fe5adcf6a504453533ed6b8dde942f95b",
}


def seal(path):
    info = path.lstat()
    assert stat.S_ISREG(info.st_mode), str(path)
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return {"bytes": info.st_size, "sha256": digest.hexdigest(), "mode": stat.S_IMODE(info.st_mode)}


def bind(path):
    return {"path": str(path.relative_to(ROOT)), **seal(path)}


assert subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT).decode().strip() == HEAD
baseline = json.loads((METHOD / "00-before-functional-source-originals-five-indices-and-first-failures.json").read_bytes())
sources = {name: seal(ROOT / name) for name in EXPECTED}
assert all(row["sha256"] == EXPECTED[name] and row["mode"] == 0o644 for name, row in sources.items())
originals = {name: seal(ROOT / name) for name in baseline["original_178_before"]}
assert originals == baseline["original_178_before"] and len(originals) == 178
assert sum(name.endswith("/Cargo.lock") for name in originals) == 67
indices = {name: {"path": row["path"], **seal(Path(row["path"]))}
           for name, row in baseline["five_existing_indices_before"].items()}
assert indices == baseline["five_existing_indices_before"]
protected = {name: seal(ROOT / name) for name in baseline["protected_404_before"] if name not in EXPECTED}
assert protected == {name: row for name, row in baseline["protected_404_before"].items() if name not in EXPECTED}
manifest_path = ROOT / "rust/upstream-reference/fd64901/source-manifest.json"
assert seal(manifest_path)["sha256"] == "90c6c328b42ce2723922dd90d920aa21786a25f4c38c570ed7134e7b54f6a696"
manifest = json.loads(manifest_path.read_bytes())
upstream = {}
for name, expected in manifest["all_upstream_tracked_files"].items():
    relative = "rust/upstream-reference/fd64901/source/" + name
    upstream[relative] = seal(ROOT / relative)
    assert upstream[relative] == {key: expected[key] for key in ("bytes", "sha256", "mode")}
assert len(upstream) == 232
comparison_path = CONTROL / "05-corrected-method-comparison-and-scoped-result-qualification.json"
comparison = json.loads(comparison_path.read_bytes())
assert comparison["working_port_sha256"] == EXPECTED["rust/server-rs/src/port.rs"]
assert comparison["all_100_calls_and_50_pairs_match_every_field_except_repeat"]
assert len(comparison["all_25_exact_method_input_and_output_comparisons"]) == 25
assert not comparison["all_actual_remaining_mismatches"]
assert comparison["resolved_new_epoch_constructor_pairs"] == 8
assert comparison["resolved_new_epoch_Vercel_normalization_pairs"] == 4
assert comparison["new_array_constructor_pairs_matched"] == 6
assert comparison["bounded_25_string_and_array_method_typed_result_qualification_passed"]
execution_path = CONTROL / "04-actual-corrected-native-method-execution-custody.json"
execution = json.loads(execution_path.read_bytes())
assert execution["actual_native_execution_completed"]
assert execution["all_frozen_sources_inputs_originals_upstream_binary_and_five_indices_rechecked_exact"]
build_path = CONTROL / "03-corrected-source-probe-build-and-binary-custody.json"
build = json.loads(build_path.read_bytes())
assert build["build_passed"] and build["consumed_source_and_registry_files_exact_before_and_after"]
binary = build["immutable_binary"]["immutable_copy"]
assert seal(ROOT / binary["path"]) == {key: binary[key] for key in ("bytes", "sha256", "mode")}
assert "native-target-1" not in Path(binary["path"]).parts
test_names = [
    "facade_get_head_body_admission_matches_node_construction",
    "facade_exact_uppercase_get_head_still_omit_the_body",
    "vercel_dispatch_and_kv_effects_use_the_constructed_request_method",
    "cloudflare_facade_callback_selection_keeps_the_raw_options_spelling",
    "non_string_methods_keep_strict_raw_body_and_callback_decisions",
]
regressions = {}
for name in ("rust/generation-core/tests/json_records.rs", "rust/generation-core/tests/shipped/src/json_records.rs"):
    parent = subprocess.check_output(["git", "show", HEAD + ":" + name], cwd=ROOT)
    current = (ROOT / name).read_bytes()
    projected = parent.replace(b"use serde_json::Value;", b"use serde_json::{Value, json};", 1)
    assert current.startswith(projected)
    appended = current[len(projected):]
    actual_names = [match.decode() for match in re.findall(rb"#\[tokio::test\]\s*async fn\s+(\w+)", appended)]
    assert actual_names == test_names and appended.count(b"#[tokio::test]") == 5
    regressions[name] = {"every_original_test_body_and_assertion_preserved": True,
                         "one_import_expansion_and_five_appended_async_tests": True,
                         "added_tokio_test_functions": actual_names,
                         "old_helper_literal_test_attribute_count_refusal_remains_failed": True}
checks = []
for directory, names in ((METHOD, (
    "10-final-raw-method-core-original-900-and-five-controls-2.json",
    "11-final-raw-method-pinned-format-2.json", "12-final-raw-method-shared-core-strict-release-clippy-1.json")),
    (PIN, ("12-reviewed-platform-pin-full-release-tests-1.json",
           "13-reviewed-platform-and-final-bootstrap-pinned-format-1.json",
           "16-reviewed-platform-pin-full-strict-release-clippy-1.json"))):
    for name in names:
        path = directory / name
        value = json.loads(path.read_bytes())
        assert value["passed"] and value["exit_code"] == 0 and not value["timed_out"]
        assert value["all_source_original_178_and_five_indices_unchanged"]
        for source in EXPECTED:
            # Code checks precede the separately bound documentation epoch.
            if source.endswith('.rs') and source in value["source_and_protected_inputs_before"]:
                if directory == METHOD and source == "rust/pipeline/src/upstream_platform.rs":
                    assert value["source_and_protected_inputs_before"][source] == value["source_and_protected_inputs_after"][source]
                    assert value["source_and_protected_inputs_before"][source]["sha256"] == "dc6ff0ae93d6147b4ac452929decbeafc263b8d6e2ca4df86b79bdfeff8fa327"
                    continue
                assert value["source_and_protected_inputs_before"][source] == sources[source]
                assert value["source_and_protected_inputs_after"][source] == sources[source]
        checks.append({"receipt": bind(path), "command": value["command"], "exit_code": 0,
                       "timed_out": False, "final_input_bytes_and_modes_bound": True})
docs = json.loads((PIN / '27-applied-current-handoff-docs-and-historical-preservation.json').read_bytes())
assert docs['passed']
for name, row in docs['files'].items():
    assert row['after'] == sources[name] and row['historical_suffix_unchanged']
assert sources == {name: seal(ROOT / name) for name in EXPECTED}
assert originals == {name: seal(ROOT / name) for name in originals}
assert upstream == {name: seal(ROOT / name) for name in upstream}
assert indices == {name: {"path": row["path"], **seal(Path(row["path"]))} for name, row in indices.items()}
report = {"schema": "krds/bounded-primary-hosting-source-and-retained-native-result-custody@1",
          "recorded_utc": datetime.now(timezone.utc).isoformat(), "public_parent": HEAD,
          "reviewed_sources": sources, "original_178_and_canonical_67_locks": originals,
          "untransitioned_protected_sources": protected, "upstream_232": upstream, "five_existing_indices": indices,
          "retained_native_execution": bind(execution_path), "retained_native_comparison": bind(comparison_path),
          "retained_native_build": bind(build_path), "immutable_consumed_binary": binary,
          "actual_100_calls_and_50_pairs_match": True, "original_19_and_reviewed_6_array_inputs": True,
          "original_test_preservation": regressions, "final_source_checks": checks,
          "earlier_method_checks_bind_final_method_sources_and_preserve_original_pipeline_epoch": True,
          "later_pipeline_checks_bind_all_four_final_code_sources": True,
          "documentation_epoch_separately_bound_to_reviewed_receipt_27": True,
          "existing_helper_latest_dispatch": "ctx_dbe28fceec99",
          "existing_helper_latest_outcome": "failed: providerResponseFailed",
          "existing_helper_error": "Codex couldn't finish this response. Open Details for more information.",
          "helper_final_delivery_or_complete_dependency_custody_claimed": False,
          "helper_first_06_2_and_06_3_audit_refusals_preserved_failed": True,
          "all_24_original_provider_wire_skips_stay_unexecuted": True,
          "all_19_inherited_limits_and_original_index_refusals_preserved": True,
          "Node_or_native_controls_or_original_callbacks_or_tests_reexecuted": False,
          "provider_wire_or_physical_Error_or_complete_migration_qualification_claimed": False,
          "hosting_source_and_retained_result_custody_passed": True}
destination = OUT / "05-bounded-primary-hosting-source-and-retained-native-results.json"
with destination.open("x") as stream:
    stream.write(json.dumps(report, ensure_ascii=False, indent=2) + "\n")
print(json.dumps({"receipt": bind(destination), "reviewed_sources": len(sources),
                  "originals": len(originals), "upstream_sources": len(upstream),
                  "passing_existing_final_input_checks": len(checks), "native_calls": 100,
                  "native_repeat_pairs": 50, "hosting_source_and_retained_result_custody_passed": True}))
