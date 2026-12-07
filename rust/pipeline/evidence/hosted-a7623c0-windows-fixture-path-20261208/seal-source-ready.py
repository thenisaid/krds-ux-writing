from pathlib import Path
import datetime
import difflib
import hashlib
import json
import os
import re
import stat
import subprocess

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent
BEFORE = json.loads((OUT / "before.json").read_bytes())
ENV = dict(os.environ, GIT_OPTIONAL_LOCKS="0")


def digest(raw):
    return hashlib.sha256(raw).hexdigest()


def seal(path):
    assert path.is_file() and not path.is_symlink(), path
    raw = path.read_bytes()
    return {"path": str(path.relative_to(ROOT)), "bytes": len(raw),
            "sha256": digest(raw), "mode": stat.S_IMODE(path.stat().st_mode)}


def save(name, raw):
    path = OUT / name
    if path.exists():
        assert path.read_bytes() == raw, path
        return seal(path)
    with path.open("xb") as stream:
        stream.write(raw)
    return seal(path)


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT, env=ENV)


assert git("rev-parse", "HEAD").decode().strip() == BEFORE["parent"]
relative = "rust/pipeline/src/lift_fixture_custody.rs"
old = (ROOT / BEFORE["published_owned_source"]["snapshot"]["path"]).read_bytes()
current = (ROOT / relative).read_bytes()
assert old == git("show", BEFORE["parent"] + ":" + relative)
assert digest(old) == "e6d85ca573c0a0214fc8af4583990bed97abecf08c5b2760a881cab63b01285c"
assert old.split(b"#[cfg(test)]", 1)[0] == current.split(b"#[cfg(test)]", 1)[0]
scope = {"re": re}
parser = ROOT / "rust/pipeline/evidence/hosted-ba12907-windows-reader-20261207/initial/test-span-parser.py.asset"
exec(compile(parser.read_text(), str(parser), "exec"), scope)
old_tests = scope["rust_test_spans"](old)
current_tests = scope["rust_test_spans"](current)
name = BEFORE["affected_test"]["name"]
assert old_tests.keys() == current_tests.keys()
unchanged = []
for test in old_tests:
    if test == name:
        continue
    assert old_tests[test] == current_tests[test], test
    unchanged.append({"name": test, "bytes": len(old_tests[test]), "sha256": digest(old_tests[test])})
# The existing assertion and metadata mutation after the negative input array
# remain exact bytes; only that array's third constructor and its setup change.
suffix = b"        ] {\n            let mut metadata = model.metadata();"
assert old_tests[name].split(suffix, 1)[1] == current_tests[name].split(suffix, 1)[1]
for path in ["rust/pipeline/src/app.rs", "rust/pipeline/src/bootstrap.rs"]:
    row = next(item for item in BEFORE["source_inputs_before"] if item["path"] == path)
    assert seal(ROOT / path) == row
assert seal(ROOT / BEFORE["primary_current_model"]["path"]) == BEFORE["primary_current_model"]
immutable = BEFORE["original_input_seals"] + BEFORE["canonical_locks"]
immutable += BEFORE["historical_source_ready_observations"]
immutable += [row["snapshot"] for row in BEFORE["first_windows_command_streams"]]
assert all(seal(ROOT / row["path"]) == row for row in immutable)
index_path = Path(BEFORE["shared_index"]["absolute_path"])
index = {"absolute_path": str(index_path), "bytes": index_path.stat().st_size,
         "sha256": digest(index_path.read_bytes())}
assert index == BEFORE["shared_index"]
focused = json.loads((OUT / "01-affected-fixture-native-spelling.json").read_bytes())
assert focused["exit_code"] == 0 and not focused["timed_out"] and focused["sources_unchanged"]
assert focused["shared_index_unchanged"] and not focused["changed_immutable_inputs"]
assert next(row for row in focused["sources_after"] if row["path"] == relative) == seal(ROOT / relative)
stderr = (ROOT / focused["stderr"]["path"]).read_text()
diagnostic = next(line.split(": ", 1)[1] for line in stderr.splitlines()
                  if line.startswith("Retained private fixture path spelling: "))
spelling = json.loads(diagnostic)
assert spelling["platform"] == "macos"
assert spelling["supplied_native_units"] != spelling["canonical_native_units"]
assert "/./" in spelling["supplied_noncanonical_source"]
diagnostic_receipt = save("02-native-spelling-macos.json", (json.dumps({
    "schema": "krds/private-fixture-native-spelling-observation@1",
    "parent": BEFORE["parent"], "command_receipt": seal(OUT / "01-affected-fixture-native-spelling.json"),
    "stdout": focused["stdout"], "stderr": focused["stderr"], "observation": spelling,
    "actual_windows_spelling_observed": False,
    "windows_first_log_limitation": "The log identifies the failing assertion but not the negative fixture index or its native path spelling.",
}, ensure_ascii=False, indent=2) + "\n").encode())
snapshot = save("fixture-custody-source-ready.rs.asset", current)
patch = (("diff --git a/" + relative + " b/" + relative + "\n") + "".join(
    difflib.unified_diff(old.decode().splitlines(True), current.decode().splitlines(True),
                         fromfile="a/" + relative, tofile="b/" + relative))).encode()
patch_identity = save("fixture-path-a762.patch", patch)
source_ready = {
    "schema": "krds/a762-windows-fixture-path-source-ready@1", "parent": BEFORE["parent"],
    "run": BEFORE["run"], "windows_job": BEFORE["windows_job"],
    "recorded_utc": datetime.datetime.now(datetime.timezone.utc).isoformat(),
    "before_receipt": seal(OUT / "before.json"),
    "published_source": BEFORE["published_owned_source"], "current_source": seal(ROOT / relative),
    "source_snapshot": snapshot, "patch": patch_identity,
    "index_patch_observation": seal(OUT / "source-ready-index-observation.json"),
    "affected_test_before": BEFORE["affected_test"],
    "affected_test_after": {"name": name, "bytes": len(current_tests[name]), "sha256": digest(current_tests[name])},
    "production_prefix_unchanged": True,
    "production_prefix_sha256": digest(old.split(b"#[cfg(test)]", 1)[0]),
    "other_controls_unchanged": unchanged,
    "existing_negative_assertion_and_metadata_mutation_unchanged": True,
    "changed_constructor": {
        "before": "model.root.join(\"rust/generation-core/tests/shipped/src/./deep_json.rs\")",
        "after": "Append native separators and each literal component, including '.', to the root OsString, then construct PathBuf directly.",
        "source_analysis": "A canonical Windows root is verbatim. PathBuf joining for verbatim paths normalizes dot components before validate_metadata receives the input. OsString appends preserve the literal dot component.",
        "exact_failed_windows_fixture_index_observed": False,
    },
    "diagnostic_receipt": diagnostic_receipt, "focused_command_receipt": seal(OUT / "01-affected-fixture-native-spelling.json"),
    "focused_command_sha256": focused["command_sha256"],
    "focused_result": "Mac: 1 passed, 0 failed, 33 filtered; original integration and GUI not invoked.",
    "primary_native_model_receipt": BEFORE["primary_model_review"],
    "primary_native_model_source": BEFORE["primary_current_model"],
    "original_input_count": len(BEFORE["original_input_seals"]),
    "canonical_lock_count": len(BEFORE["canonical_locks"]),
    "immutable_inputs_unchanged": True, "shared_index": index, "shared_index_unchanged": True,
    "all_existing_gui_deadlines_unchanged": True,
    "combined_final_build_started": False, "primary_dependency_source_ready": False,
    "actual_windows_qualification": False,
    "unchanged_original_bootstrap_integration_executed": False,
    "actual_gui_executed": False, "additional_native_transitions_accepted": False,
}
identity = save("03-fixture-source-ready.json", (json.dumps(source_ready, ensure_ascii=False, indent=2) + "\n").encode())
print(json.dumps({"receipt": identity, "source": source_ready["current_source"], "patch": patch_identity,
                  "other_controls_unchanged": len(unchanged), "shared_index_unchanged": True}, indent=2))
