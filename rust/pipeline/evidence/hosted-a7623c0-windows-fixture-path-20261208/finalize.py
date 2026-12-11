from pathlib import Path
import datetime
import hashlib
import json
import os
import re
import stat
import subprocess

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent
BEFORE = json.loads((OUT / "before.json").read_bytes())
READY = json.loads((OUT / "07-fixture-format-source-ready.json").read_bytes())


def digest(raw):
    return hashlib.sha256(raw).hexdigest()


def seal(path):
    assert path.is_file() and not path.is_symlink(), path
    raw = path.read_bytes()
    return {"path": str(path.relative_to(ROOT)), "bytes": len(raw),
            "sha256": digest(raw), "mode": stat.S_IMODE(path.stat().st_mode)}


def save(name, raw):
    path = OUT / name
    with path.open("xb") as stream:
        stream.write(raw)
    return seal(path)


assert subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT,
                               env=dict(os.environ, GIT_OPTIONAL_LOCKS="0"), text=True).strip() == BEFORE["parent"]
runner = OUT / "run-final-check-2.py"
prefix = runner.read_text().split("\nassert subprocess.check_output([", 1)[0]
scope = {"__file__": str(runner)}
exec(compile(prefix, str(runner), "exec"), scope)
baseline = json.loads((OUT / "combined-source-preflight-2.json").read_bytes())
current_sources = scope["sources"]()
assert current_sources == baseline["source_table"]
assert not scope["immutable"]() and scope["index"]() == BEFORE["shared_index"]
required_sources = scope["ready_sources"]()
labels = ("04-final-affected-fixture", "08-final-formatted-pinned-fmt",
          "09-final-strict-release-clippy", "10-final-locked-cli-build")
checks = []
for label in labels:
    path = OUT / (label + ".json")
    receipt = json.loads(path.read_bytes())
    assert receipt["exit_code"] == 0 and not receipt["timed_out"] and receipt["error"] is None
    assert receipt["sources_unchanged"] and receipt["shared_index_unchanged"] and not receipt["changed_immutable_inputs"]
    assert all(seal(ROOT / receipt[key]["path"]) == receipt[key] for key in ("stdout", "stderr", "runner"))
    command_hash = digest(json.dumps(receipt["command"], ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode())
    assert command_hash == receipt["command_sha256"]
    if label != "04-final-affected-fixture":
        assert receipt["sources_after"] == current_sources
    checks.append({"label": label, "receipt": seal(path), "command": receipt["command"],
                   "command_sha256": command_hash, "stdout": receipt["stdout"], "stderr": receipt["stderr"],
                   "exit_code": 0, "sources_unchanged": True, "shared_index_unchanged": True})
published = (ROOT / BEFORE["published_owned_source"]["snapshot"]["path"]).read_bytes()
current = (ROOT / READY["current_source"]["path"]).read_bytes()
assert seal(ROOT / READY["current_source"]["path"]) == READY["current_source"]
assert published.split(b"#[cfg(test)]", 1)[0] == current.split(b"#[cfg(test)]", 1)[0]
parser_scope = {"re": re}
parser = ROOT / "rust/pipeline/evidence/hosted-ba12907-windows-reader-20261207/initial/test-span-parser.py.asset"
exec(compile(parser.read_text(), str(parser), "exec"), parser_scope)
old_tests, new_tests = (parser_scope["rust_test_spans"](raw) for raw in (published, current))
affected = BEFORE["affected_test"]["name"]
assert old_tests.keys() == new_tests.keys()
assert all(old_tests[name] == new_tests[name] for name in old_tests if name != affected)
suffix = b"        ] {\n            let mut metadata = model.metadata();"
assert old_tests[affected].split(suffix, 1)[1] == new_tests[affected].split(suffix, 1)[1]
linux_prefix = "rust/native-support/proof/switch-linux-rs/"
original_rows = [row for row in BEFORE["original_input_seals"] if not row["path"].startswith(linux_prefix)]
linux_rows = [row for row in BEFORE["original_input_seals"] if row["path"].startswith(linux_prefix)]
assert len(original_rows) == 99 and len(linux_rows) == 3
case_counts = []
for row in BEFORE["original_input_seals"]:
    assert seal(ROOT / row["path"]) == row
    if row["path"].endswith("/cases.jsonl"):
        count = sum(bool(line.strip()) for line in (ROOT / row["path"]).read_bytes().splitlines())
        case_counts.append({"path": row["path"], "records": count,
                            "linux_profile": row["path"].startswith(linux_prefix)})
assert len([row for row in case_counts if not row["linux_profile"]]) == 33
assert sum(row["records"] for row in case_counts if not row["linux_profile"]) == 6239
assert sum(row["records"] for row in case_counts if row["linux_profile"]) == 27
manifest_path = ROOT / "rust/default-build/bootstrap/bootstrap-manifest.json"
manifest = json.loads(manifest_path.read_bytes())
assert len(manifest["inputs"]) == 11
for name, expected in manifest["inputs"].items():
    actual = seal(ROOT / name)
    assert actual["bytes"] == expected["bytes"] and actual["sha256"] == expected["sha256"]
bundle_rows = [seal(ROOT / name) for name in manifest["inputs"]]
bundle_rows += [seal(manifest_path), seal(ROOT / manifest["binary"]["path"])]
assert bundle_rows[-1] == {"path": manifest["binary"]["path"], **{key: manifest["binary"][key] for key in ("bytes", "sha256", "mode")}}
cli = ROOT / "rust/pipeline/target/release/krds-pipeline"
cli_after = {"original": seal(cli), "snapshot": save("cli-after-final-build.asset", cli.read_bytes())}
(ROOT / cli_after["snapshot"]["path"]).chmod(stat.S_IMODE(cli.stat().st_mode))
cli_after["snapshot"] = seal(ROOT / cli_after["snapshot"]["path"])
patch_review = json.loads((OUT / "11-patch-review.json").read_bytes())
assert patch_review["applied_source_exactly_matches_final_readiness"] and patch_review["shared_index_unchanged"]
for row in (READY["patch"], READY["source_snapshot"], patch_review["applied_source_snapshot"]):
    assert seal(ROOT / row["path"]) == row
first_failure = BEFORE["first_windows_command_streams"]
assert all(seal(ROOT / row["snapshot"]["path"]) == row["snapshot"] for row in first_failure)
report_text = f"""The private fixture now appends native separators and the literal dot component to an `OsString`, then constructs its `PathBuf` directly. This supplies the intended noncanonical path to the unchanged production validator. The existing three negative assertions remain intact, and a new assertion checks that the supplied native spelling differs from the canonical source. Exact local path bytes are retained in the focused stderr streams; the Windows branch records UTF-16 units when executed.

The published Windows run {BEFORE['run']}, job {BEFORE['windows_job']}, reports 32 library passes and two failures. Its complete 88,343-byte REST log is SHA256 `9b075a8ee6beefcb67733513acc9bd5c1a6289a1f771863216e450a9a159c2a3`. It identifies the owned assertion at published line 1577 but does not identify the negative fixture index or returned native spelling. Windows verbatim `PathBuf::join` normalization explains how the third fixture can lose its dot before validation; no historical Windows path value is invented. The separate native metadata factory correction is primary-owned.

| Source | Bytes | SHA256 |
| --- | ---: | --- |
| Published fixture module at `{BEFORE['parent']}` | 83485 | `e6d85ca573c0a0214fc8af4583990bed97abecf08c5b2760a881cab63b01285c` |
| Final owned module | {READY['current_source']['bytes']} | `{READY['current_source']['sha256']}` |
| Primary native metadata factory | 16593 | `3e9e484c01d1d96c1d25d9bbef706bae048807915e573a699a56e8f71c979c36` |
| Primary platform dependency | 25681 | `c86c91f32c327722bac4c56013d9efed7543704712cb41a09658eaa5fdd3e5f3` |

The [scoped patch]({ROOT / READY['patch']['path']}) is {READY['patch']['bytes']} bytes, SHA256 `{READY['patch']['sha256']}`. A disposable review applied it to the exact published bytes and reproduced the final source and mode. The preserved shared index has no entry for this published file, so the patch compares exact source bytes directly; no index operation was performed.

The focused Mac control passes with one test and 33 filtered. Receipt 04 consumes the current primary dependency; its result is reused after the sole layout replacement requested by the retained first fmt failure in receipt 05. Final receipts 08, 09 and 10 pass pinned Rust 1.99.1 formatting, strict locked release all-target Clippy and the locked CLI build. Every command retains argv, consumed source hashes and raw stdout/stderr. The 204-file table covers ten local dependency manifests and remains unchanged across all final commands. The current CLI is {cli_after['original']['bytes']} bytes, SHA256 `{cli_after['original']['sha256']}`, with its pre-build bytes preserved separately.

All production bytes in the owned module, twelve other private control bodies, existing negative assertions, 99 original proof files, 6239 recorded cases, the separate 27-case Linux profile and all 67 canonical locks remain unchanged. The index remains 1,866,723 bytes, SHA256 `f9de3e251ef18262c65470f8b66560a17a1e9dcad80b6d9eace4de66e0f8e45e`. The manifest, shipped ELF, loader and eleven bootstrap inputs match their retained seals; no shipped bootstrap build ran. Historical source-ready receipts, the first Windows refusal and first formatting failure remain preserved.

Actual Windows qualification remains pending. The unchanged original bootstrap integration and GUI stages did not execute in the failed Windows job, and it produced no product artifact. Both complete Mac/Linux matrices, original replay and independent Linux coverage remain required. Additional native lock transitions continue to refuse pending actual producer and full resolved evidence. Publication and hosted artifact custody remain primary-owned; this delivery executes no full path-dependent proof or original capture in the canonical Mac workspace.

[Machine-readable delivery and exact command streams]({OUT / '12-final-delivery.json'})
"""
report = save("report.md", report_text.encode())
evidence_files = [seal(path) for path in sorted(OUT.iterdir()) if path.is_file()]
source_table_hash = digest(json.dumps(current_sources, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode())
record = {"schema": "krds/a762-windows-private-fixture-delivery@1", "parent": BEFORE["parent"],
          "recorded_utc": datetime.datetime.now(datetime.timezone.utc).isoformat(),
          "scope": "Only the private cargo_paths_must_consume_the_exact_contained_source model input and owned evidence.",
          "published_source": BEFORE["published_owned_source"], "current_source": READY["current_source"],
          "source_readiness": seal(OUT / "07-fixture-format-source-ready.json"), "patch": READY["patch"],
          "patch_review": seal(OUT / "11-patch-review.json"), "report": report,
          "production_prefix_unchanged": True, "production_prefix_sha256": READY["production_prefix_sha256"],
          "other_control_bodies_unchanged": READY["other_controls_unchanged"],
          "all_existing_negative_assertions_unchanged": True,
          "focused_result_reuse": READY["focused_pass_reused"],
          "retained_first_fmt_failure": READY["retained_first_fmt_failure"],
          "first_windows_failure": {"run": BEFORE["run"], "job": BEFORE["windows_job"],
                                    "streams": first_failure, "observed_result": BEFORE["windows_result"]},
          "actual_failed_windows_fixture_index_observed": False,
          "actual_windows_native_spelling_observed": False,
          "checks": checks, "source_table": current_sources, "source_table_sha256": source_table_hash,
          "required_combined_sources": required_sources,
          "local_path_dependency_manifests": baseline["local_path_dependency_manifests"],
          "cli_before": baseline["cli_before"], "cli_after": cli_after,
          "cli_build_binding": {"command_receipt": checks[-1]["receipt"],
                                "command_sha256": checks[-1]["command_sha256"],
                                "source_table_sha256": source_table_hash,
                                "source_and_lock_custody_unchanged_during_build": True},
          "original_proof_inputs": original_rows, "original_proof_file_count": 99,
          "original_bridge_case_count": 6239, "recorded_case_inventory": case_counts,
          "linux_profile_inputs": linux_rows, "linux_profile_case_count": 27,
          "canonical_locks": BEFORE["canonical_locks"], "canonical_lock_count": 67,
          "historical_deliveries": BEFORE["historical_source_ready_observations"],
          "originals_assertions_seals_and_deadlines_unchanged": True,
          "bootstrap_bundle_inputs": bundle_rows, "bootstrap_rebuilt": False,
          "shared_index_before": BEFORE["shared_index"], "shared_index_after": scope["index"](),
          "shared_index_unchanged": True, "index_patch_observation": seal(OUT / "source-ready-index-observation.json"),
          "staging_commits_pushes_or_index_restoration_performed": False,
          "actual_windows_qualification": False,
          "unchanged_original_bootstrap_integration_executed": False, "actual_gui_executed": False,
          "full_path_dependent_proof_or_original_capture_invoked": False,
          "additional_native_transitions_accepted": False,
          "pending_primary_work": ["Fresh exact-head Windows integration and GUI qualification",
                                   "Both complete Mac/Linux matrices and original/independent coverage qualification",
                                   "Actual Linux native producer and complete resolved transition evidence",
                                   "Hosted artifact custody and publication"],
          "evidence_files": evidence_files, "graft_reported_tokens_saved": 41559, "graft_calls": 2}
identity = save("12-final-delivery.json", (json.dumps(record, ensure_ascii=False, indent=2) + "\n").encode())
print(json.dumps({"receipt": identity, "report": report, "source": READY["current_source"],
                  "cli_after": cli_after["original"], "source_table_sha256": source_table_hash,
                  "source_count": len(current_sources), "original_proofs": 99, "original_cases": 6239,
                  "linux_cases": 27, "canonical_locks": 67, "shared_index_unchanged": True}, indent=2))
