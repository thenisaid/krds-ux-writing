from pathlib import Path
import argparse
import datetime
import json
import re
import runpy
import subprocess

H = runpy.run_path(str(Path(__file__).with_name("audit-preservation.py")))
ROOT, OUT, EVIDENCE, BASE = (H[name] for name in ["ROOT", "OUT", "EVIDENCE", "BASE"])
seal, digest, encoded, git, save_json, source_table, spans, audit = (
    H[name] for name in ["seal", "digest", "encoded", "git", "save_json", "source_table", "spans", "audit"])

parser = argparse.ArgumentParser()
parser.add_argument("phase", choices=["prepare", "seal"])
parser.add_argument("--build", required=True)
parser.add_argument("--fmt", required=True)
parser.add_argument("--strict", required=True)
parser.add_argument("--metadata", required=True)
parser.add_argument("--patch-check")
args = parser.parse_args()


def save(path, raw):
    with path.open("xb") as stream:
        stream.write(raw)
    return seal(path)


def receipt(label, current=False):
    path = EVIDENCE / (label + ".json")
    record = json.loads(path.read_bytes())
    assert record["shared_index_unchanged"] and not record["changed_immutable_inputs"]
    assert digest(encoded(record["command"])) == record["command_sha256"]
    for stream in ["stdout", "stderr"]:
        assert seal(ROOT / record[stream]["path"]) == record[stream]
    if current:
        assert record["exit_code"] == 0 and not record["timed_out"] and record["sources_unchanged"]
        assert record["sources_before"] == record["sources_after"] == sources
    return {"receipt": seal(path), "command": record["command"],
            "command_sha256": record["command_sha256"], "exit_code": record["exit_code"],
            "timed_out": record["timed_out"], "sources_unchanged": record["sources_unchanged"],
            "stdout": record["stdout"], "stderr": record["stderr"]}


def function(data, name):
    match = re.search(rb"(?m)^[ \t]*(?:pub )?fn " + name.encode() + rb"\s*\(", data)
    assert match, name
    prefix = b"#[test]\n"
    marked = data[:match.start()] + prefix + data[match.start():]
    body = spans(marked)[name]
    assert body.startswith(prefix)
    return body[len(prefix):]


preservation = audit()
sources = source_table()
source_hash = digest(encoded(sources))
required_commands = {label: receipt(label, current=True)
                     for label in [args.build, args.fmt, args.strict, args.metadata]}
reuse_path = OUT / "primary-final-control-reuse-1.json"
reuse = json.loads(reuse_path.read_bytes())
assert reuse["consumed_sources"] == sources
assert reuse["control_count"] == 9
assert not reuse["additional_native_transitions_accepted"] and not reuse["additional_native_transitions_qualified"]
for control in reuse["controls"]:
    for row in [control["owner_receipt"], control["snapshot"]]:
        assert seal(ROOT / row["path"]) == row
    for stream in control["streams"].values():
        for row in stream.values():
            assert seal(ROOT / row["path"]) == row
borrow_path = OUT / "clippy-borrow-only-source-review-1.json"
borrow = json.loads(borrow_path.read_bytes())
assert borrow["all_production_prefix_bytes_unchanged"] and borrow["all_assertions_unchanged"]
assert borrow["exact_difference_bytes"] == 1
assert seal(ROOT / borrow["current_after"]["path"]) == borrow["current_after"]
own_api = json.loads((OUT / "two-lock-api-source-ready-1.json").read_bytes())
module_identity = next(row["source"] for row in own_api["files"]
                       if row["source"]["path"] == "rust/pipeline/src/lift_fixture_custody.rs")
assert borrow["historical_before"]["sha256"] == module_identity["sha256"]
assert seal(ROOT / module_identity["path"]) == borrow["current_after"]
focused_correction = receipt("22-clippy-native-lock-focused-control", current=True)
own_controls = json.loads((EVIDENCE / "19-native-lock-library-controls.json").read_bytes())
assert own_controls["exit_code"] == 0 and own_controls["sources_unchanged"]
assert next(row for row in own_controls["sources_after"] if row["path"] == module_identity["path"]) == module_identity
binding_path = OUT / "metadata-observer-final-binding-before.json"
binding = json.loads(binding_path.read_bytes())
assert binding["consumed_sources"] == sources
assert binding["build_receipt"] == required_commands[args.build]["receipt"]
for row in [binding["native_cli"], binding["immutable_native_cli_snapshot"], binding["observer_source"],
            *binding["libraries"].values(), *binding["immutable_library_snapshots"].values(),
            *binding["emitted_library_files"].values(), *binding["dependency_metadata_files"].values()]:
    assert seal(ROOT / row["path"]) == row
metadata_dir = OUT / "metadata-observation-final-1"
metadata_path = metadata_dir / "lift-fixture-custody.json"
metadata = json.loads(metadata_path.read_bytes())
assert metadata["phase"] == "before-lift" and metadata["passed"] and metadata["completed"]
assert metadata["source_inputs_unchanged"] and metadata["guarded_source_inputs_unchanged"]
assert len(metadata["checks"]) == 7 and all(row["passed"] for row in metadata["checks"])
assert metadata["required_original_test_targets"] == 6 and metadata["required_fixture_inputs"] == 9
assert metadata["original_fixture_lock_inputs_unchanged"] is True
assert metadata["native_lock_cleanup_qualified"] is False
assert not metadata["resolved_dependency_reports"] and not metadata["native_lock_transitions"]
assert not (metadata_dir / "lift-fixture-custody-after-lift.json").exists()
maps = {row["directory"]: row["inputs"] for row in metadata["complete_package_inputs_before"]}
copied_cases, targets = [], []
for package in metadata["packages"]:
    assert not package["metadata_error"] and not package["package_source_error"]
    assert set(package["complete_recapture_after_metadata"]) == set(maps)
    for directory, recaptured in package["complete_recapture_after_metadata"].items():
        assert recaptured["inputs"] == maps[directory]
        assert not recaptured["errors"] and not recaptured["changed_inputs"]
    targets.extend(package["metadata"]["test_targets"])
    copied_cases.extend(package["sources"]["copied_fixture_records"])
assert len(targets) == 6 and len(copied_cases) == 4
assert all(row["qualified_bridge_cases"] is False for row in copied_cases)
events = json.loads((metadata_dir / "commands.json").read_bytes())["events"]
assert len(events) == 2
for index, event in enumerate(events):
    assert event == metadata["attempts"][index]["event"]
    assert event["exit_code"] == 0 and not event["timed_out"] and event["signal"] is None
    for stream in ["stdout", "stderr"]:
        row = seal(Path(event[stream]["path"]))
        assert row["bytes"] == event[stream]["bytes"] and row["sha256"] == event[stream]["sha256"]
commands = [receipt(path.stem) for path in sorted(EVIDENCE.glob("[0-9][0-9]-*.json"))]

tracked = ["rust/pipeline/src/bootstrap.rs", "rust/pipeline/src/app.rs", "rust/pipeline/src/lib.rs"]
new_sources = ["rust/pipeline/src/lift_fixture_custody.rs", "rust/pipeline/tests/lift_module_custody.rs",
               "rust/pipeline/src/native_lock_sync.rs"]
if args.phase == "prepare":
    import difflib
    owned_patch = git("diff", "--no-ext-diff", BASE, "--", tracked[0])
    helper_lib = OUT / "api-ready-rust-pipeline-src-lib.rs.asset"
    assert seal(helper_lib)["sha256"] == "baf38f110bb22a9f00bafaa6488388b85621023c610d7963232637937474bc2a"
    owned_patch += "".join(difflib.unified_diff(
        git("show", BASE + ":" + tracked[2]).decode().splitlines(keepends=True),
        helper_lib.read_text().splitlines(keepends=True),
        fromfile="a/" + tracked[2], tofile="b/" + tracked[2])).encode()
    combined_patch = git("diff", "--no-ext-diff", BASE, "--", *tracked)
    for name in new_sources:
        added = subprocess.run(["git", "diff", "--no-index", "--no-ext-diff", "/dev/null", name],
                               cwd=ROOT, capture_output=True, check=False)
        assert added.returncode == 1 and not added.stderr
        combined_patch += added.stdout
        if name == new_sources[0]:
            owned_patch += added.stdout
    patches = {"owned_pipeline": save(OUT / "owned-pipeline-final.patch", owned_patch),
               "combined_pipeline": save(OUT / "combined-pipeline-final.patch", combined_patch)}
    old_app = (EVIDENCE / "initial/app.rs-before-fixture-validator.asset").read_bytes()
    assert digest(old_app) == "9adcffef4ede13516365701acb853e1cdc15a82c224926d4f7e86d1d7943b482"
    current_app = (ROOT / tracked[1]).read_bytes()
    original_app = git("show", BASE + ":" + tracked[1])
    functions = []
    for name in ["lift", "app_checks", "native_lift_inputs", "validate_native_lift", "qualify",
                 "lift_profile_gate", "validate_lift_profile", "verify_protected"]:
        before, primary_before, after = (function(data, name) for data in [original_app, old_app, current_app])
        if name != "lift":
            assert primary_before == after, name
        functions.append({"name": "app::" + name,
                          "published_before": {"bytes": len(before), "sha256": digest(before)},
                          "primary_before_helper": {"bytes": len(primary_before), "sha256": digest(primary_before)},
                          "after": {"bytes": len(after), "sha256": digest(after)},
                          "unchanged_from_published": before == after,
                          "unchanged_from_primary_before_helper": primary_before == after})
    module = (ROOT / new_sources[0]).read_bytes()
    for name in ["run", "after_lift", "run_phase", "previous_run", "capture", "capture_phase",
                 "recapture_packages", "recapture_files", "unchanged_packages", "native_lock_bytes",
                 "qualified_native_packages", "expected_protected_inputs", "validate_metadata",
                 "validate_resolved_metadata", "bridge_accounting"]:
        body = function(module, name)
        functions.append({"name": "lift_fixture_custody::" + name, "published_before": None,
                          "after": {"bytes": len(body), "sha256": digest(body)}})
    for name in ["regular", "input_diagnostic"]:
        before, after = (function(data, name) for data in [git("show", BASE + ":" + tracked[0]), (ROOT / tracked[0]).read_bytes()])
        functions.append({"name": "bootstrap::" + name,
                          "published_before": {"bytes": len(before), "sha256": digest(before)},
                          "after": {"bytes": len(after), "sha256": digest(after)}})
    native_module = (ROOT / "rust/pipeline/src/native_lock_sync.rs").read_bytes()
    for name in ["original", "protect", "ordinary_lock", "lock_inputs", "native_inputs",
                 "validate_metadata", "observe_after_lift"]:
        body = function(native_module, name)
        functions.append({"name": "native_lock_sync::" + name, "published_before": None,
                          "after": {"bytes": len(body), "sha256": digest(body)},
                          "additional_transitions_accepted": False})
    prior_sources = [{"path": name, "bytes": len(git("show", BASE + ":" + name)),
                      "sha256": digest(git("show", BASE + ":" + name))} for name in tracked]
    source_observation = {"schema": "krds/ba12907-integrated-final-source@1", "parent": BASE,
                          "published_sources_before": prior_sources,
                          "sources_after": [seal(ROOT / name) for name in tracked + new_sources],
                          "consumed_sources": sources, "consumed_sources_sha256": source_hash,
                          "required_check_function_identities": functions, "patches": patches,
                          "api_handoff": seal(OUT / "two-lock-api-source-ready-1.json"),
                          "minimal_owned_two_lock_call_sites": seal(OUT / "minimal-two-lock-call-sites-1.patch"),
                          "test_only_clippy_borrow_review": seal(borrow_path),
                          "primary_diagnostic_source_ready": reuse["primary_source_ready"],
                          "primary_owns_later_app_protection_integration": True}
    identity = save_json(OUT / "integrated-final-source-observation.json", source_observation)
    save_json(OUT / "metadata-observer-final-binding-after.json", {
        "schema": "krds/fixture-observer-integrated-final-binding-after@1",
        "binding_before": seal(binding_path), "observer_executable": seal(OUT / "metadata-observer-final"),
        "native_cli": binding["native_cli"], "native_cli_and_libraries_unchanged": True,
        "metadata_receipt": seal(metadata_path), "metadata_commands": events,
        "actual_original_or_lift_execution": False, "actual_windows_qualification": False})
    print(json.dumps({"source_observation": identity, "patches": patches,
                      "consumed_sources_sha256": source_hash, "source_count": len(sources)}, indent=2))
    raise SystemExit(0)

assert args.patch_check
patch_check = receipt(args.patch_check, current=True)
observation_path = OUT / "integrated-final-source-observation.json"
observation = json.loads(observation_path.read_bytes())
assert observation["consumed_sources"] == sources
for row in observation["sources_after"]:
    assert seal(ROOT / row["path"]) == row
for row in observation["patches"].values():
    assert seal(ROOT / row["path"]) == row
preservation_identity = save_json(OUT / "integrated-final-preservation.json", preservation)
source_rows = "\n".join("| " + row["path"] + " | " + str(row["bytes"]) + " | " + row["sha256"] + " |"
                        for row in observation["sources_after"])
report = f"""The Windows reader repair and strict retained-fixture boundary are source-ready for review against {BASE}. The final native CLI is {binding['native_cli']['sha256']} and its immutable snapshot is retained beside {len(sources)} consumed source identities.

The production reader preserves the exact declared path spelling before the complete native I/O error. The real local control uses 資料😀//café.json and retains Unicode file bytes, missing-input identity and every security refusal. Fourteen passing reader/bootstrap controls are reused against the unchanged c92298a10c8e64c85d3477b2c81ee80884a7b554f2f4a62ff0452d0f09882c78 source. The public Windows failure omits the returned error value. Actual Windows qualification remains pending.

Before lift, two fresh Rust 1.99.1 locked metadata commands require the exact original generation/HTTP locks, exact contracts/manifests, all six original Rust targets and nine fixture inputs. Both complete package maps are recaptured after every process. After a same-run successful pinned producer, a distinct mandatory receipt permits only the two approved exact 17-byte domain-core to wasm-bindgen edge deletions, preserves every other fixture/manifest/test byte and mode, and runs two exact-target plus two full resolved locked dependency confirmations in dedicated fresh targets. The complete native package maps and all six native manifests must remain unchanged during each metadata command. These native locks are explicit transformed phase inputs. The primary diagnostic adds all six original native lock rows before the producer and observes four further full resolved locked metadata commands and complete native maps after the opaque proof. Every extra app/server/domain transition remains unqualified and refuses through unchanged verify_protected. No source-only prediction is accepted. The retained actual private Mac producer refused and its locks stayed unchanged; actual Linux producer qualification remains pending.

All 13 affected private fixture controls pass, covering missing/changed/aliased inputs, omitted or duplicate targets, incorrect consumed Cargo paths, changed contract/native manifest producers, exact one-edge cleanup, two-row opaque projection and stale or ambiguous full dependency graphs. The five primary native diagnostic and four app guard controls are reused on their source-ready bytes. Strict Clippy found one unnecessary borrow in a new private lock control; its exact one-byte correction leaves every production-prefix byte and assertion unchanged, and the affected control passes again. Final pinned formatting, locked release strict all-target Clippy and the locked CLI build pass on the final integrated bytes. The final read-only observer is linked to the actual Cargo dependency rlib from that build. Its identity is derived from the emitted Cargo rmeta stem and verified byte-for-byte against the same artifact's emitted root library; the initial preparation refusal is retained. Both metadata commands execute and all six target paths and complete package maps match. It runs no original process, path-dependent gate or app lift.

The 33 original slots and 6239 cases, all 99 original proof files, the three Linux profile seals and 27 Linux cases, all 55 migration-original, 80 published-a67 and 110 published-ba129 test bodies remain unchanged. Four copied native case files award no new bridge cases. The source inventory contains {len(preservation['current_test_definitions'])} test definitions. Every original assertion, safety refusal and 20-second GUI deadline remains required. Full native Rust tests and original replay after the pinned tool stages its own view remain mandatory.

Every first failure and historical source/CLI observation is retained, including receipt 14 and its preserved 3a02d4e136497ee57b4f23bca8aeee2b565770d9bab732182c5984816c6aae98 CLI. Earlier passing receipts remain historical; the current build has its own exact source and command binding. The partial and complete Linux logs and original Windows stream remain separate. The pre-correction archive is ffd06667549855b2e66ddab9ae7c93d90faa726c400d5dc1bfe1c0df57495c9a. The early sealing preparation refused an incorrect published-span equality assumption for the primary's two pre-helper protection rows; its generated partial patches remain archived and are not the final delivery.

The shared index remains 1866723 bytes with SHA256 {preservation['shared_index_after']['sha256']}. The original report, all 67 canonical published locks, workflows and bootstrap bundle are unchanged; all eleven bootstrap inputs match the retained ready manifest. No staging, commits, pushes, index restoration or shipped Vercel rebuild occurred. Fresh exact Windows, complete Mac/Linux matrices, successful pinned lift and mandatory after-lift receipts remain primary-owned qualification work.

| Pipeline source | Bytes | SHA256 |
| --- | ---: | --- |
{source_rows}

owned-pipeline-final.patch contains the helper's owned reader/library/fixture implementation. combined-pipeline-final.patch additionally binds the integrated app source and primary guard for review against the published parent and passes a reverse applicability check. The minimal helper app call-site patch remains separately sealed at handoff. integrated-final-delivery.json binds the complete source, required check spans, raw commands and streams, native CLI, metadata receipt, preservation audit and historical custody.
"""
report_identity = save(OUT / "integrated-final-review.md", report.encode())
artifacts = [seal(path) for path in sorted(EVIDENCE.rglob("*")) if path.is_file()]
delivery = {
    "schema": "krds/ba12907-integrated-reader-fixture-lock-delivery@1", "parent": BASE,
    "recorded_utc": datetime.datetime.now(datetime.timezone.utc).isoformat(),
    "report": report_identity, "source_observation": seal(observation_path), "patches": observation["patches"],
    "patch_reverse_check": patch_check, "pipeline_sources_after": observation["sources_after"],
    "consumed_sources": sources, "consumed_sources_sha256": source_hash,
    "required_check_function_identities": observation["required_check_function_identities"],
    "commands": commands, "final_required_commands": required_commands,
    "affected_fixture_controls": receipt("19-native-lock-library-controls"),
    "test_only_borrow_review": seal(borrow_path), "corrected_affected_control": focused_correction,
    "reused_primary_controls": seal(reuse_path), "primary_controls": reuse["controls"],
    "primary_source_ready_historical": reuse["primary_source_ready"],
    "native_cli": binding["native_cli"], "immutable_native_cli_snapshot": binding["immutable_native_cli_snapshot"],
    "metadata_observer_binding_before": seal(binding_path),
    "metadata_observer_binding_after": seal(OUT / "metadata-observer-final-binding-after.json"),
    "same_run_before_lift_metadata_receipt": seal(metadata_path), "metadata_commands": events,
    "actual_consumed_six_test_targets": targets, "copied_native_case_records": copied_cases,
    "copied_native_cases_qualify_no_bridge_records": True,
    "preservation_receipt": preservation_identity, "all_owned_artifacts_before_delivery": artifacts,
    "shared_index_unchanged": True, "helper_staged_committed_pushed_or_restored_index": False,
    "source_stable_for_primary_review": True, "actual_windows_qualification": False,
    "actual_hosted_after_lift_metadata_qualification": False,
    "full_actual_host_matrices_still_mandatory": True,
    "full_native_tests_and_original_replay_still_mandatory": True,
    "additional_native_lock_protection_is_primary_owned": True,
    "additional_native_transitions_accepted": False,
    "additional_native_transitions_qualified": False,
}
delivery_identity = save_json(OUT / "integrated-final-delivery.json", delivery)
detached_identity = save_json(OUT / "integrated-final-delivery-seal.json", {
    "schema": "krds/ba12907-integrated-final-detached-seal@1", "delivery": delivery_identity,
    "report": report_identity, "patches": observation["patches"], "native_cli": binding["native_cli"],
    "immutable_native_cli_snapshot": binding["immutable_native_cli_snapshot"],
    "consumed_sources_sha256": source_hash, "shared_index": preservation["shared_index_after"]})
print(json.dumps({"delivery": delivery_identity, "detached_seal": detached_identity,
                  "report": report_identity, "patches": observation["patches"],
                  "sources": observation["sources_after"], "native_cli": binding["native_cli"],
                  "metadata_receipt": seal(metadata_path), "consumed_sources_sha256": source_hash,
                  "definitions": len(preservation["current_test_definitions"]),
                  "shared_index_unchanged": True, "actual_windows_qualification": False}, indent=2))
