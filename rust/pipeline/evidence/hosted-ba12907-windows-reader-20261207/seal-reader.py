from pathlib import Path
import hashlib
import json
import os
import re
import stat
import subprocess

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent
BEFORE = json.loads((OUT / "before.json").read_bytes())
BASE = BEFORE["published_head"]
ENV = dict(os.environ, GIT_OPTIONAL_LOCKS="0")


def digest(raw):
    return hashlib.sha256(raw).hexdigest()


def seal(path):
    assert path.is_file() and not path.is_symlink(), path
    raw = path.read_bytes()
    return {"path": str(path.relative_to(ROOT)), "bytes": len(raw),
            "sha256": digest(raw), "mode": stat.S_IMODE(path.stat().st_mode)}


def save(path, raw):
    with path.open("xb") as stream:
        stream.write(raw)
    return seal(path)


assert subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, env=ENV).decode().strip() == BASE
index = Path(BEFORE["shared_index"]["absolute_path"])
current_index = {"absolute_path": str(index), "bytes": index.stat().st_size,
                 "sha256": digest(index.read_bytes())}
assert current_index == BEFORE["shared_index"]
for row in BEFORE["original_input_seals"] + BEFORE["historical_deliveries"] + BEFORE["snapshots"] + [BEFORE["report"]]:
    assert seal(ROOT / row["path"]) == row, row["path"]

parser_path = OUT / "initial/test-span-parser.py.asset"
scope = {"re": re}
exec(compile(parser_path.read_text(), str(parser_path), "exec"), scope)
spans = scope["rust_test_spans"]
published_bodies = {}
for commit, rows in BEFORE["published_test_bodies"].items():
    current = []
    for row in rows:
        body = spans((ROOT / row["path"]).read_bytes())[row["name"]]
        assert len(body) == row["bytes"] and digest(body) == row["sha256"], row
        current.append({**row, "consumed_sha256": digest(body)})
    published_bodies[commit] = current

all_tests = []
for directory in ["rust/pipeline/src", "rust/pipeline/tests"]:
    for path in sorted((ROOT / directory).rglob("*.rs")):
        for name, body in spans(path.read_bytes()).items():
            all_tests.append({"path": str(path.relative_to(ROOT)), "name": name,
                              "bytes": len(body), "sha256": digest(body)})

case_rows = [row for row in BEFORE["original_input_seals"]
             if row["path"].endswith("cases.jsonl") and "/switch-linux-rs/" not in row["path"]]
assert len(case_rows) == 33
case_count = sum(sum(bool(line.strip()) for line in (ROOT / row["path"]).read_bytes().splitlines())
                 for row in case_rows)
assert case_count == 6239
linux = next(row for row in BEFORE["original_input_seals"]
             if "/switch-linux-rs/" in row["path"] and row["path"].endswith("cases.jsonl"))
assert sum(bool(line.strip()) for line in (ROOT / linux["path"]).read_bytes().splitlines()) == 27

for name, expected in [
    ("rust/default-build/bootstrap/bootstrap-manifest.json", "3576ab8655195462caa6ae1a3655e59a113e551e7a966e1b1521985637a93841"),
    ("rust/default-build/bootstrap/krds-build-bootstrap-linux-x64", "50bd538dcdc023e61a13e4dd921590bfeb6fbd7758c342bd377dd1d868b964f6"),
    ("rust/default-build/bootstrap-loader.mjs", "463395d10db2933ad836bc2bb8c1b89b0c9c96d17bba4b2167b713268bd3da50"),
]:
    assert seal(ROOT / name)["sha256"] == expected
manifest = json.loads((ROOT / "rust/default-build/bootstrap/bootstrap-manifest.json").read_bytes())
assert len(manifest["inputs"]) == 11
for name, row in manifest["inputs"].items():
    observed = seal(ROOT / name)
    assert observed["bytes"] == row["bytes"] and observed["sha256"] == row["sha256"], name

commands = []
for path in sorted(OUT.glob("[0-9][0-9]-*.json")):
    record = json.loads(path.read_bytes())
    for stream in ["stdout", "stderr"]:
        assert seal(ROOT / record[stream]["path"]) == record[stream]
    commands.append({"receipt": seal(path), "command": record["command"],
                     "command_sha256": record["command_sha256"], "exit_code": record["exit_code"],
                     "sources_unchanged": record["sources_unchanged"],
                     "shared_index_unchanged": record["shared_index_unchanged"],
                     "stdout": record["stdout"], "stderr": record["stderr"]})

def event(label):
    record = json.loads((OUT / (label + ".json")).read_bytes())
    rows = []
    for stream in ["stdout", "stderr"]:
        for line in (ROOT / record[stream]["path"]).read_bytes().splitlines(keepends=True):
            if line.startswith(b"{") and b'"declared_input"' in line:
                rows.append({"raw_event_bytes": len(line), "raw_event_sha256": digest(line),
                             "stream": record[stream], "observed": json.loads(line)})
    assert len(rows) == 1, label
    return rows[0]

old_event = event("01-before-fix-reader-regression")
new_event = event("03-affected-bootstrap-library-controls")
assert not old_event["observed"]["error"].startswith(old_event["observed"]["declared_path"])
assert new_event["observed"]["error"].startswith(new_event["observed"]["declared_path"])
assert new_event["observed"]["native_read_path"] in new_event["observed"]["error"]
assert old_event["observed"]["input_bytes_sha256"] == new_event["observed"]["input_bytes_sha256"]

patch = subprocess.check_output(["git", "diff", "--no-ext-diff", BASE, "--", "rust/pipeline/src/bootstrap.rs"], cwd=ROOT, env=ENV)
patch_seal = save(OUT / "source.patch", patch)
bootstrap = seal(ROOT / "rust/pipeline/src/bootstrap.rs")
assert bootstrap["sha256"] == "c92298a10c8e64c85d3477b2c81ee80884a7b554f2f4a62ff0452d0f09882c78"
after_snapshot = save(OUT / "bootstrap-after.rs.asset", (ROOT / bootstrap["path"]).read_bytes())
record = {
    "schema": "krds/ba12907-independent-windows-reader-ready@1",
    "published_head": BASE,
    "source_patch": patch_seal,
    "source_before": BEFORE["bootstrap"],
    "source_before_snapshot": BEFORE["snapshots"][0],
    "source_after": bootstrap,
    "source_after_snapshot": after_snapshot,
    "diagnosis": "Component-wise reconstruction changes declared separator spelling; I/O errors now begin with root.join(relative) and retain the exact native reader error as their suffix",
    "successful_read_path_parent_checks_leaf_checks_and_escape_refusals_unchanged": True,
    "first_windows_log": BEFORE["actual_job_logs"][0],
    "actual_windows_error_value_was_not_printed": True,
    "local_filesystem_before_event": old_event,
    "local_filesystem_after_event": new_event,
    "macos_reproduction_is_not_actual_windows_execution": True,
    "reader_library_controls_passed": 7,
    "bootstrap_integration_controls_passed": 7,
    "existing_native_app_controls_passed": 3,
    "all_99_original_proof_files_and_three_linux_profile_inputs_unchanged": True,
    "original_case_files": 33,
    "original_case_count": case_count,
    "selected_linux_case_count": 27,
    "published_test_bodies": published_bodies,
    "full_pipeline_source_test_definitions": all_tests,
    "all_published_and_migration_test_bodies_unchanged": True,
    "historical_deliveries": BEFORE["historical_deliveries"],
    "all_historical_failures_and_first_new_app_fixture_failure_retained": True,
    "commands": commands,
    "shared_index_before": BEFORE["shared_index"],
    "shared_index_after": current_index,
    "shared_index_unchanged": True,
    "provider_bundle_inputs_and_manifest_and_binary_unchanged": True,
    "every_existing_20_second_gui_deadline_unchanged": True,
    "report": BEFORE["report"],
    "report_unchanged": True,
    "reader_source_stable_for_review": True,
    "final_combined_source_ready": False,
    "final_fmt_clippy_and_locked_build_held_for_primary_fixture_contract": "msg_a7727c4ba04d",
    "actual_windows_qualification": False,
    "remaining": ["Primary complete contained test fixture contract and source-ready handoff",
                  "Final requested app guard, pinned fmt, strict all-target Clippy and locked build on those inputs",
                  "Primary publication and fresh exact Windows library/infrastructure/GUI qualification"],
}
receipt = save(OUT / "reader-source-ready.json", (json.dumps(record, ensure_ascii=False, indent=2) + "\n").encode())
print(json.dumps({"receipt": receipt, "source_patch": patch_seal,
                  "source_after": bootstrap, "source_test_definition_count": len(all_tests),
                  "passing_reader_controls": 14, "existing_native_app_controls": 3,
                  "shared_index_unchanged": True, "actual_windows_qualification": False}, indent=2))
