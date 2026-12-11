from pathlib import Path
import datetime
import difflib
import hashlib
import json
import os
import re
import stat
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent
BASE = "ba129077b9572ee94983487795f2b9e54a6b5ff1"
BEFORE = json.loads((OUT / "before.json").read_bytes())
ENV = dict(os.environ, GIT_OPTIONAL_LOCKS="0")


def digest(raw):
    return hashlib.sha256(raw).hexdigest()


def encoded(value):
    return json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode()


def seal(path):
    assert path.is_file() and not path.is_symlink(), path
    raw = path.read_bytes()
    return {"path": str(path.relative_to(ROOT)), "bytes": len(raw),
            "sha256": digest(raw), "mode": stat.S_IMODE(path.stat().st_mode)}


def save(path, raw):
    with path.open("xb") as stream:
        stream.write(raw)
    return seal(path)


def save_json(path, value):
    return save(path, (json.dumps(value, ensure_ascii=False, indent=2) + "\n").encode())


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT, env=ENV)


scope = {"re": re}
parser = OUT / "initial/test-span-parser.py.asset"
exec(compile(parser.read_text(), str(parser), "exec"), scope)
spans = scope["rust_test_spans"]


def function_span(data, name):
    match = re.search(rb"(?m)^(?:pub )?fn " + name.encode() + rb"\s*\(", data)
    assert match, name
    prefix = b"#[test]\n"
    marked = data[:match.start()] + prefix + data[match.start():]
    result = spans(marked)[name]
    assert result.startswith(prefix)
    return result[len(prefix):]


def current_sources():
    runner = OUT / "run-check.py"
    namespace = {"__file__": str(runner)}
    previous = sys.argv
    sys.argv = [str(runner), "99-read-only-source-table", "0", "true"]
    try:
        prefix = runner.read_text().split("\nprogram =", 1)[0]
        exec(compile(prefix, str(runner), "exec"), namespace)
        return namespace["table"]()
    finally:
        sys.argv = previous


def validate():
    assert git("rev-parse", "HEAD").decode().strip() == BASE
    index = Path(BEFORE["shared_index"]["absolute_path"])
    observed_index = {"absolute_path": str(index), "bytes": index.stat().st_size,
                      "sha256": digest(index.read_bytes())}
    assert observed_index == BEFORE["shared_index"]
    retained = BEFORE["original_input_seals"] + BEFORE["historical_deliveries"]
    retained += BEFORE["snapshots"] + [BEFORE["report"]]
    for row in retained:
        assert seal(ROOT / row["path"]) == row, row["path"]
    reader = seal(OUT / "reader-source-ready.json")
    assert reader["sha256"] == "bf81cee868747c6af022d35b78e3c9693aa065399a504b31a4da85acb8dc2f05"
    reader_patch = seal(OUT / "source.patch")
    assert reader_patch["sha256"] == "fcbc51b0fa2a6e1a8de17abb5d44169e876d0abba73ea95b6190dafed792c0b6"
    assert seal(ROOT / "rust/pipeline/src/bootstrap.rs")["sha256"] == "c92298a10c8e64c85d3477b2c81ee80884a7b554f2f4a62ff0452d0f09882c78"

    body_tables = {}
    for revision, rows in BEFORE["published_test_bodies"].items():
        for row in rows:
            body = spans((ROOT / row["path"]).read_bytes())[row["name"]]
            assert len(body) == row["bytes"] and digest(body) == row["sha256"], row
        body_tables[revision] = rows
    definitions = []
    for directory in ["rust/pipeline/src", "rust/pipeline/tests"]:
        for path in sorted((ROOT / directory).rglob("*.rs")):
            definitions += [{"path": str(path.relative_to(ROOT)), "name": name,
                             "bytes": len(body), "sha256": digest(body)}
                            for name, body in spans(path.read_bytes()).items()]
    assert len(definitions) == 122

    source_table = current_sources()
    build = json.loads((OUT / "14-final-locked-native-cli-build.json").read_bytes())
    assert source_table == build["sources_before"] == build["sources_after"]
    assert len(source_table) == 200
    commands = []
    for path in sorted(OUT.glob("[0-9][0-9]-*.json")):
        record = json.loads(path.read_bytes())
        for stream in ["stdout", "stderr"]:
            assert seal(ROOT / record[stream]["path"]) == record[stream]
        assert record["shared_index_unchanged"] and not record["changed_immutable_inputs"]
        commands.append({"receipt": seal(path), "command": record["command"],
                         "command_sha256": record["command_sha256"],
                         "exit_code": record["exit_code"], "timed_out": record["timed_out"],
                         "sources_unchanged": record["sources_unchanged"],
                         "stdout": record["stdout"], "stderr": record["stderr"]})
    for label in ["11-final-fixture-library-controls", "12-final-integrated-fmt-check",
                  "13-final-integrated-strict-clippy", "14-final-locked-native-cli-build",
                  "15-current-native-observer-link", "16-actual-locked-fixture-metadata"]:
        record = json.loads((OUT / (label + ".json")).read_bytes())
        assert record["exit_code"] == 0 and not record["timed_out"]
        assert record["sources_before"] == record["sources_after"] == source_table
    app_controls = json.loads((OUT / "08-final-app-custody-controls.json").read_bytes())
    assert app_controls["exit_code"] == 0 and app_controls["sources_unchanged"]
    app_before = {row["path"]: row for row in app_controls["sources_after"]}
    for name in ["rust/pipeline/src/app.rs", "rust/pipeline/tests/lift_module_custody.rs",
                 "rust/pipeline/tests/native_app_custody.rs"]:
        assert app_before[name] == seal(ROOT / name)

    primary_hashes = {
        "rust/server-rs/src/port.rs": "29d54fc647a8df375756753d7a360553f9cf75f0e24d680b3f8a4373218c8d72",
        "rust/server-rs/src/shared.rs": "7eb08c2c849af3640a46f59eece59ee84787602b142fbe42bc435530acac5bd5",
        "rust/server-rs/src/generation-data.json": "27319cea5984f0061616043692e8929bc075453cf84723137c131b4bf91b1e5a",
        "rust/package/src/boot.asset": "dc10ffcb413bda21dde69702277a9f7fc8804527ff70fcfac14ad26dac5396b2",
        "rust/pipeline/tests/lift_module_custody.rs": "6629529d69440049a6a8bc686890cd13c8628b6d3574b844446ce3e771ad19e3",
        "rust/verification/app-lift/evidence/hosted-ba129-20261207/primary-guard-format-review-1.json": "fc8180dcdda336e721453716335eeb7b436925a192bf2a00d1a5b44d14a514eb",
    }
    for name, expected in primary_hashes.items():
        assert seal(ROOT / name)["sha256"] == expected, name

    metadata_out = OUT / "metadata-observation-1"
    report_path = metadata_out / "lift-fixture-custody.json"
    report = json.loads(report_path.read_bytes())
    assert report["passed"] and report["completed"] and report["source_inputs_unchanged"]
    assert len(report["checks"]) == 7 and all(row["passed"] for row in report["checks"])
    assert report["required_original_test_targets"] == 6 and report["required_fixture_inputs"] == 9
    assert len(report["packages"]) == len(report["attempts"]) == 2
    original_maps = {row["directory"]: row["inputs"] for row in report["complete_package_inputs_before"]}
    copied_records = []
    fixture_contracts = []
    for package in report["packages"]:
        inputs = package["sources"]
        contract = inputs["contract"]
        directory = inputs["directory"]
        fixture_contracts.append({"package": directory, "contract": seal(ROOT / directory / "tests/fixture-contract.json"),
                                  "manifest": seal(ROOT / directory / "Cargo.toml"),
                                  "targets": package["metadata"]["test_targets"]})
        for recaptured_directory, recapture in package["complete_recapture_after_metadata"].items():
            assert recapture["inputs"] == original_maps[recaptured_directory]
            assert not recapture["errors"] and not recapture["changed_inputs"]
        assert set(package["complete_recapture_after_metadata"]) == set(original_maps)
        for row in contract["original_test_targets"] + contract["fixtures"]:
            original = ROOT / row["original"]
            shipped = ROOT / row["shipped"]
            raw = git("show", BASE + ":" + row["original"])
            assert original.read_bytes() == shipped.read_bytes() == raw
            assert len(raw) == row["bytes"] and digest(raw) == row["sha256"]
            assert seal(original)["mode"] == seal(shipped)["mode"] == row["mode"]
            mode = int(git("ls-tree", BASE, "--", row["original"]).split()[0], 8) & 0o777
            assert mode == row["mode"]
        copied_records += inputs["copied_fixture_records"]
    assert sum(len(row["targets"]) for row in fixture_contracts) == 6
    assert len(copied_records) == 4 and all(row["qualified_bridge_cases"] is False for row in copied_records)
    assert not (metadata_out / "lift-fixture-custody-after-lift.json").exists()
    events = json.loads((metadata_out / "commands.json").read_bytes())["events"]
    assert len(events) == 2
    for index, event in enumerate(events):
        assert event == report["attempts"][index]["event"]
        assert event["exit_code"] == 0 and not event["timed_out"] and event["signal"] is None
        for stream in ["stdout", "stderr"]:
            stream_path = Path(event[stream]["path"])
            actual = seal(stream_path)
            assert actual["bytes"] == event[stream]["bytes"] and actual["sha256"] == event[stream]["sha256"]
    binding = json.loads((OUT / "metadata-observer-binding-before.json").read_bytes())
    for row in [binding["native_cli"], binding["immutable_native_cli_snapshot"],
                binding["observer_source"], *binding["libraries"].values()]:
        assert seal(ROOT / row["path"]) == row
    assert binding["consumed_sources"] == source_table

    bootstrap = {}
    for name, expected in [
        ("rust/default-build/bootstrap/bootstrap-manifest.json", "3576ab8655195462caa6ae1a3655e59a113e551e7a966e1b1521985637a93841"),
        ("rust/default-build/bootstrap/krds-build-bootstrap-linux-x64", "50bd538dcdc023e61a13e4dd921590bfeb6fbd7758c342bd377dd1d868b964f6"),
        ("rust/default-build/bootstrap-loader.mjs", "463395d10db2933ad836bc2bb8c1b89b0c9c96d17bba4b2167b713268bd3da50"),
    ]:
        bootstrap[name] = seal(ROOT / name)
        assert bootstrap[name]["sha256"] == expected
    manifest = json.loads((ROOT / "rust/default-build/bootstrap/bootstrap-manifest.json").read_bytes())
    assert len(manifest["inputs"]) == 11
    for name, row in manifest["inputs"].items():
        observed = seal(ROOT / name)
        assert observed["bytes"] == row["bytes"] and observed["sha256"] == row["sha256"]
    original_cases = [row for row in BEFORE["original_input_seals"]
                      if row["path"].endswith("cases.jsonl") and "/switch-linux-rs/" not in row["path"]]
    assert len(original_cases) == 33
    assert sum(sum(bool(line.strip()) for line in (ROOT / row["path"]).read_bytes().splitlines())
               for row in original_cases) == 6239
    linux_cases = next(row for row in BEFORE["original_input_seals"]
                       if "/switch-linux-rs/" in row["path"] and row["path"].endswith("cases.jsonl"))
    assert sum(bool(line.strip()) for line in (ROOT / linux_cases["path"]).read_bytes().splitlines()) == 27
    for observation in BEFORE["actual_job_logs"]:
        assert seal(ROOT / observation["identity"]["path"]) == observation["identity"]
    for row in BEFORE["sources"]:
        if (row["path"].endswith("Cargo.lock") or row["path"].startswith(".github/workflows/")
                or (row["path"].startswith("rust/pipeline/src/")
                    and row["path"] not in ["rust/pipeline/src/bootstrap.rs", "rust/pipeline/src/app.rs", "rust/pipeline/src/lib.rs"])):
            assert seal(ROOT / row["path"]) == row
    return {"source_table": source_table, "source_table_sha256": digest(encoded(source_table)),
            "body_tables": body_tables, "definitions": definitions, "commands": commands,
            "shared_index": observed_index, "metadata_receipt": seal(report_path),
            "metadata_events": events, "fixture_contracts": fixture_contracts,
            "copied_records": copied_records, "binding": binding, "bootstrap": bootstrap,
            "reader_ready": reader, "reader_patch": reader_patch, "primary_hashes": primary_hashes}


phase = sys.argv[1]
assert phase in ["prepare", "seal"]
data = validate()
tracked = ["rust/pipeline/src/bootstrap.rs", "rust/pipeline/src/app.rs", "rust/pipeline/src/lib.rs"]
new_source = "rust/pipeline/src/lift_fixture_custody.rs"
if phase == "prepare":
    patch = git("diff", "--no-ext-diff", BASE, "--", *tracked)
    added = subprocess.run(["git", "diff", "--no-index", "--no-ext-diff", "/dev/null", new_source],
                           cwd=ROOT, env=ENV, capture_output=True, check=False)
    assert added.returncode == 1 and not added.stderr
    patch_seal = save(OUT / "combined-source.patch", patch + added.stdout)
    old_app = (OUT / "initial/app.rs-before-fixture-validator.asset").read_bytes()
    assert digest(old_app) == "9adcffef4ede13516365701acb853e1cdc15a82c224926d4f7e86d1d7943b482"
    app_patch = "".join(difflib.unified_diff(old_app.decode().splitlines(keepends=True),
                                          (ROOT / "rust/pipeline/src/app.rs").read_text().splitlines(keepends=True),
                                          fromfile="a/rust/pipeline/src/app.rs", tofile="b/rust/pipeline/src/app.rs"))
    app_patch_seal = save(OUT / "owned-app-call-sites.patch", app_patch.encode())
    required_functions = []
    base_app = git("show", BASE + ":rust/pipeline/src/app.rs")
    current_app = (ROOT / "rust/pipeline/src/app.rs").read_bytes()
    for name in ["lift", "app_checks", "native_lift_inputs", "validate_native_lift", "qualify", "lift_profile_gate", "validate_lift_profile"]:
        before = function_span(base_app, name)
        after = function_span(current_app, name)
        if name != "lift":
            assert before == after, name
        required_functions.append({"name": "app::" + name,
                                   "before": {"bytes": len(before), "sha256": digest(before)},
                                   "after": {"bytes": len(after), "sha256": digest(after)},
                                   "unchanged": before == after})
    module = (ROOT / new_source).read_bytes()
    for name in ["run", "after_lift", "run_phase", "recapture_packages", "previous_run", "validate_metadata", "bridge_accounting"]:
        body = function_span(module, name)
        required_functions.append({"name": "lift_fixture_custody::" + name, "before": None,
                                   "after": {"bytes": len(body), "sha256": digest(body)}})
    before_sources = []
    for name in tracked:
        raw = git("show", BASE + ":" + name)
        before_sources.append({"path": name, "bytes": len(raw), "sha256": digest(raw)})
    observation = {"schema": "krds/ba12907-final-owned-source-observation@1", "published_head": BASE,
                   "sources_before_published": before_sources, "new_source_absent_from_published_head": new_source,
                   "sources_after": [seal(ROOT / name) for name in [*tracked, new_source]],
                   "required_function_spans": required_functions, "consumed_sources": data["source_table"],
                   "consumed_sources_sha256": data["source_table_sha256"], "source_patch": patch_seal,
                   "owned_app_call_sites_patch": app_patch_seal,
                   "primary_app_guard_changes_before_owned_validator": seal(OUT / "initial/app.rs-before-fixture-validator.asset")}
    save_json(OUT / "final-source-observation.json", observation)
    save_json(OUT / "metadata-observer-binding-after.json", {
        "schema": "krds/fixture-observer-current-native-binding-after@1",
        "binding_before": seal(OUT / "metadata-observer-binding-before.json"),
        "observer_executable": seal(OUT / "metadata-observer"),
        "native_cli": data["binding"]["native_cli"],
        "native_cli_and_library_inputs_unchanged": True,
        "metadata_receipt": data["metadata_receipt"], "metadata_commands": data["metadata_events"],
        "observer_summary": seal(OUT / "metadata-observation-1/observer-summary.json"),
        "actual_app_lift_executed": False, "actual_windows_qualification": False})
    print(json.dumps({"patch": patch_seal, "owned_app_patch": app_patch_seal,
                      "source_table_sha256": data["source_table_sha256"],
                      "source_count": len(data["source_table"]), "metadata_receipt": data["metadata_receipt"]}, indent=2))
    sys.exit(0)

patch_check = json.loads((OUT / "17-scoped-patch-reverse-check.json").read_bytes())
assert patch_check["exit_code"] == 0 and patch_check["sources_unchanged"]
assert patch_check["sources_after"] == data["source_table"]
source_observation = json.loads((OUT / "final-source-observation.json").read_bytes())
assert source_observation["consumed_sources"] == data["source_table"]
for row in source_observation["sources_after"]:
    assert seal(ROOT / row["path"]) == row
source_rows = "\n".join("| `" + row["path"] + "` | " + str(row["bytes"]) + " | `" + row["sha256"] + "` |"
                        for row in source_observation["sources_after"])
review = f"""The Windows reader correction and retained-fixture custody checks are source-ready for review against `{BASE}`. The locked native command-line build is `{data['binding']['native_cli']['sha256']}`, with an independently retained immutable snapshot and 200 consumed source identities.

Component-wise reconstruction changes the spelling of a declared path. A real local filesystem control reproduces that boundary with `資料😀//café.json`; the production reader now prefixes its complete native I/O error with `root.join(relative)`. The original security refusals, read bytes and assertions are preserved. The actual Windows job log reports its assertion failure but omits the returned error value, so fresh actual Windows qualification remains pending.

The validator requires the two exact native manifests and fixture contracts, six original test targets and nine fixture inputs. It captures both complete package maps before either pinned locked metadata command, recaptures both after every command, and retains changed or missing input identities before refusing. After a successful pinned lift, a separate mandatory receipt and fresh targets require the unchanged same-run prerequisite, exact prior receipt bytes, actual successful producer event, complete retained maps and new locked metadata. This check runs before the existing after-lift app checks and completion. Full native tests and original replay remain required after the tool copies its own source view.

Bridge accounting requires the selected 33 original slots and 6239 cases, including the sealed 27-case Linux counterpart. Four copied native case files are reported separately and award no bridge cases. All 99 original proof files, three Linux profile files, 55 migration-original bodies, 80 published-a67 bodies and 110 published-ba129 bodies remain unchanged. The full pipeline source inventory contains 122 test definitions; an individual host or filtered command executes its conditional subset.

The ten new fixture controls pass on the final source. The primary guard and three existing native app controls pass on their unchanged final app guards. Fourteen previously passing reader/bootstrap controls are reused because their source and bodies are unchanged. Final pinned formatting, strict locked release all-target Clippy and the locked native build pass. The real read-only metadata observation executes both Cargo processes and verifies all six exact consumed test paths; it executes no original program or app lift.

The first Windows stream, local pre-fix reader failure, incomplete primary fixture failure, formatter source-change observation and initial strict Clippy failure remain retained. The formatter changed exactly two tuple layouts in the new primary guard; both exact source snapshots are retained and the primary independently owns the final formatted identity. The Clippy correction removes only an unnecessary borrow. Historical reader and earlier deliveries are preserved with their original hashes.

The shared index remains 1866723 bytes / `{data['shared_index']['sha256']}`. The shipped bootstrap manifest remains `3576ab8655195462caa6ae1a3655e59a113e551e7a966e1b1521985637a93841`, its executable remains `50bd538dcdc023e61a13e4dd921590bfeb6fbd7758c342bd377dd1d868b964f6`, and all eleven inputs match. The original report and every 20-second graphical deadline remain unchanged. Publication and fresh actual Windows, full Mac/Linux matrix and pinned lift qualification remain primary-owned.

| Owned source | Bytes | SHA256 |
| --- | ---: | --- |
{source_rows}

`combined-source.patch` is anchored to the published parent and passes a reverse applicability check against the current source. `owned-app-call-sites.patch` isolates the helper's validator calls and bridge accounting from the primary's earlier app protection changes. `final-delivery.json` binds this review, exact source tables, commands, streams, original body inventory, immutable corpora and native artifact observations.
"""
report = save(OUT / "final-review.md", review.encode())
preservation = {
    "original_input_seals": BEFORE["original_input_seals"],
    "published_original_test_bodies": data["body_tables"],
    "full_current_test_definitions": data["definitions"],
    "historical_deliveries": BEFORE["historical_deliveries"],
    "historical_reader_delivery": data["reader_ready"], "historical_reader_patch": data["reader_patch"],
    "first_job_streams": BEFORE["actual_job_logs"], "original_report": BEFORE["report"],
    "initial_snapshots": BEFORE["snapshots"], "bootstrap_inputs_and_bundle": data["bootstrap"],
    "all_original_inputs_and_bodies_unchanged": True, "all_20_second_gui_deadlines_unchanged": True,
    "shared_index_before": BEFORE["shared_index"], "shared_index_after": data["shared_index"],
    "shared_index_unchanged": True, "primary_source_hashes": data["primary_hashes"],
    "primary_formatter_review": seal(ROOT / "rust/verification/app-lift/evidence/hosted-ba129-20261207/primary-guard-format-review-1.json"),
}
preservation_receipt = save_json(OUT / "final-preservation.json", preservation)
owned_artifacts = [seal(path) for path in sorted(OUT.rglob("*")) if path.is_file()]
delivery = {
    "schema": "krds/ba12907-reader-and-fixture-custody-delivery@1", "published_head": BASE,
    "observed_utc": datetime.datetime.now(datetime.timezone.utc).isoformat(),
    "report": report, "source_observation": seal(OUT / "final-source-observation.json"),
    "source_patch": seal(OUT / "combined-source.patch"), "owned_app_call_sites_patch": seal(OUT / "owned-app-call-sites.patch"),
    "source_patch_reverse_check": seal(OUT / "17-scoped-patch-reverse-check.json"),
    "sources_before_published": source_observation["sources_before_published"],
    "owned_sources_after": source_observation["sources_after"],
    "consumed_sources": data["source_table"], "consumed_sources_sha256": data["source_table_sha256"],
    "required_check_function_identities": source_observation["required_function_spans"],
    "commands": data["commands"], "native_cli": data["binding"]["native_cli"],
    "immutable_native_cli_snapshot": data["binding"]["immutable_native_cli_snapshot"],
    "metadata_observer_binding_before": seal(OUT / "metadata-observer-binding-before.json"),
    "metadata_observer_binding_after": seal(OUT / "metadata-observer-binding-after.json"),
    "same_run_metadata_receipt": data["metadata_receipt"], "metadata_commands": data["metadata_events"],
    "retained_fixture_contracts_and_consumed_targets": data["fixture_contracts"],
    "copied_native_case_records": data["copied_records"], "copied_native_cases_qualify_no_bridge_records": True,
    "required_original_bridge_slots": 33, "required_original_bridge_cases": 6239, "sealed_linux_cases": 27,
    "preservation_receipt": preservation_receipt, "all_owned_artifacts_before_delivery_seal": owned_artifacts,
    "source_stable_for_primary_review": True, "helper_staged_committed_pushed_or_restored_index": False,
    "actual_windows_qualification": False, "actual_after_lift_metadata_qualification": False,
    "full_actual_host_matrices_still_mandatory": True, "full_native_checks_and_original_replay_still_mandatory": True,
    "remaining_primary_owned": ["Publication after independent review", "Fresh exact Windows library/infrastructure/graphical qualification",
                                 "Both complete actual-host 33-slot/6239-case matrices", "Successful actual pinned lift and mandatory after-lift fixture custody"],
}
delivery_receipt = save_json(OUT / "final-delivery.json", delivery)
detached = save_json(OUT / "final-delivery-seal.json", {
    "schema": "krds/ba12907-reader-and-fixture-custody-detached-seal@1", "delivery": delivery_receipt,
    "report": report, "source_patch": delivery["source_patch"], "native_cli": delivery["native_cli"],
    "immutable_native_cli_snapshot": delivery["immutable_native_cli_snapshot"],
    "consumed_sources_sha256": data["source_table_sha256"], "shared_index": data["shared_index"],
})
print(json.dumps({"delivery": delivery_receipt, "detached_seal": detached, "report": report,
                  "source_patch": delivery["source_patch"], "source_table_sha256": data["source_table_sha256"],
                  "owned_sources": delivery["owned_sources_after"], "native_cli": delivery["native_cli"],
                  "metadata_receipt": data["metadata_receipt"], "current_definition_count": len(data["definitions"]),
                  "shared_index_unchanged": True, "actual_windows_qualification": False}, indent=2))
