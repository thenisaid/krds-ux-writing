from pathlib import Path
import json
import runpy
import stat

H = runpy.run_path(str(Path(__file__).with_name("audit-preservation.py")))
ROOT, OUT, EVIDENCE = (H[name] for name in ["ROOT", "OUT", "EVIDENCE"])
seal, digest, encoded, save_json, source_table, spans = (
    H[name] for name in ["seal", "digest", "encoded", "save_json", "source_table", "spans"])


def copy(path, name):
    destination = OUT / name
    raw = path.read_bytes()
    with destination.open("xb") as stream:
        stream.write(raw)
    destination.chmod(stat.S_IMODE(path.stat().st_mode))
    assert destination.read_bytes() == raw
    return seal(destination)


ready_path = ROOT / "rust/verification/app-lift/evidence/hosted-ba129-20261207/native-lock-diagnostic-source-ready-1.json"
assert seal(ready_path)["sha256"] == "3a3c9bc9c69a8d2470614ac548424aeafb1c99282327241d17607931f941c324"
ready = json.loads(ready_path.read_bytes())
assert ready["source_ready"] and not ready["additional_native_transitions_accepted"]
assert not ready["additional_native_transitions_qualified"]
module_path = ROOT / "rust/pipeline/src/lift_fixture_custody.rs"
before_path = OUT / "api-ready-rust-pipeline-src-lift_fixture_custody.rs.asset"
before = before_path.read_bytes()
after = module_path.read_bytes()
old_line = b'let path = model.root.join(&anchor.directory).join("Cargo.lock");'
new_line = b'let path = model.root.join(anchor.directory).join("Cargo.lock");'
assert digest(before) == "ab9e66039d3dcb3abd346cc12a5a48c1d51bdc7e7fc42d3a8894f37fa05937ee"
assert before.count(old_line) == 1 and after == before.replace(old_line, new_line, 1)
test_boundary = b"#[cfg(test)]\nmod tests {"
assert before.split(test_boundary, 1)[0] == after.split(test_boundary, 1)[0]
before_tests, after_tests = spans(before), spans(after)
assert before_tests.keys() == after_tests.keys()
changed_name = "native_fixture_locks_require_exact_one_edge_cleanup_and_all_other_frozen_inputs"
assert all(body == after_tests[name] for name, body in before_tests.items() if name != changed_name)
assert after_tests[changed_name] == before_tests[changed_name].replace(old_line, new_line, 1)
current_rows = []
for row in ready["sources"] + ready["canonical_native_locks"]:
    actual = seal(ROOT / row["path"])
    if row["path"] != str(module_path.relative_to(ROOT)):
        assert actual == row, row["path"]
    current_rows.append({"source_ready_observation": row, "current_source": actual})
focused_path = EVIDENCE / "22-clippy-native-lock-focused-control.json"
focused = json.loads(focused_path.read_bytes())
assert focused["exit_code"] == 0 and focused["sources_unchanged"]
assert focused["shared_index_unchanged"] and not focused["changed_immutable_inputs"]
for stream in ["stdout", "stderr"]:
    assert seal(ROOT / focused[stream]["path"]) == focused[stream]
assert "1 passed; 0 failed" in (ROOT / focused["stdout"]["path"]).read_text()
review = {
    "schema": "krds/final-clippy-only-borrow-source-review@1",
    "historical_before": seal(before_path), "current_after": seal(module_path),
    "before_expression": old_line.decode(), "after_expression": new_line.decode(),
    "exact_difference_bytes": 1, "all_production_prefix_bytes_unchanged": True,
    "all_13_test_definitions_retained": len(after_tests) == 13,
    "unchanged_other_test_bodies": [name for name in before_tests if name != changed_name],
    "changed_test": changed_name, "all_assertions_unchanged": True,
    "affected_control_receipt": seal(focused_path), "command_sha256": focused["command_sha256"],
    "first_failed_strict_receipt": seal(EVIDENCE / "21-integrated-final-strict-clippy.json"),
    "source_ready_receipt_is_historical": True,
}
review_identity = save_json(OUT / "clippy-borrow-only-source-review-1.json", review)
controls = []
for filename, expected_count in [("23-primary-native-lock-controls", 5), ("25-primary-app-custody-controls", 4)]:
    path = ROOT / "rust/build/hosted-ba12907-1" / (filename + ".json")
    record = json.loads(path.read_bytes())
    assert record["exit"] == 0 and not record["timed_out"] and record["error"] is None
    assert record["command"][:3] == ["cargo", "+1.99.1", "test"]
    assert record["cwd"] == str(ROOT)
    streams = {}
    for stream in ["stdout", "stderr"]:
        declared = record["streams"][stream]
        actual = seal(Path(declared["path"]))
        assert actual["bytes"] == declared["bytes"] and actual["sha256"] == declared["sha256"]
        streams[stream] = {"original": actual, "snapshot": copy(ROOT / actual["path"], filename + "." + stream + ".asset")}
    stdout = (ROOT / streams["stdout"]["original"]["path"]).read_text()
    if expected_count == 5:
        assert "5 passed; 0 failed" in stdout
    else:
        assert "1 passed; 0 failed" in stdout and "3 passed; 0 failed" in stdout
    command_fields = {"command": record["command"], "cwd": record["cwd"],
                      "explicit_environment": record["explicit_environment"],
                      "timeout_seconds": record["timeout_seconds"]}
    controls.append({"owner_receipt": seal(path), "snapshot": copy(path, filename + ".json.asset"),
                     "retained_command_fields": command_fields,
                     "command_sha256": digest(encoded(command_fields)),
                     "command_hash_scope": "canonical JSON of exact retained owner command/environment/timeout fields",
                     "passed": expected_count, "streams": streams,
                     "owner_attested_current_source_ready": seal(ready_path)})
sources = source_table()
reuse = {
    "schema": "krds/current-primary-controls-reuse@1",
    "primary_source_ready": seal(ready_path),
    "primary_source_ready_snapshot": copy(ready_path, "primary-source-ready-historical.json.asset"),
    "current_source_comparison": current_rows, "consumed_sources": sources,
    "consumed_sources_sha256": digest(encoded(sources)), "controls": controls,
    "control_count": 9, "reader_and_13_fixture_controls_reused": True,
    "test_only_borrow_review": review_identity,
    "additional_native_transitions_accepted": False,
    "additional_native_transitions_qualified": False,
    "actual_linux_producer_qualification_pending": True,
    "actual_windows_qualification_pending": True,
}
identity = save_json(OUT / "primary-final-control-reuse-1.json", reuse)
print(json.dumps({"reuse_receipt": identity, "borrow_review": review_identity,
                  "current_fixture_module": seal(module_path), "source_count": len(sources),
                  "primary_controls_reused": 9}, indent=2))
