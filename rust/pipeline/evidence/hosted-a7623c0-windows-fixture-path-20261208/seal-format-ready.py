from pathlib import Path
import datetime
import difflib
import hashlib
import json
import os
import stat
import subprocess

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent
BEFORE = json.loads((OUT / "before.json").read_bytes())
READY = json.loads((OUT / "03-fixture-source-ready.json").read_bytes())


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


source = ROOT / READY["current_source"]["path"]
unformatted = (ROOT / READY["source_snapshot"]["path"]).read_bytes()
old_line = b"        assert_ne!(noncanonical_source.as_os_str(), canonical_source.as_os_str());\n"
new_lines = (b"        assert_ne!(\n"
             b"            noncanonical_source.as_os_str(),\n"
             b"            canonical_source.as_os_str()\n"
             b"        );\n")
assert unformatted.count(old_line) == 1
assert source.read_bytes() == unformatted.replace(old_line, new_lines, 1)
assert seal(ROOT / READY["source_snapshot"]["path"]) == READY["source_snapshot"]
published = (ROOT / BEFORE["published_owned_source"]["snapshot"]["path"]).read_bytes()
assert published == subprocess.check_output(["git", "show", BEFORE["parent"] + ":" + READY["current_source"]["path"]],
                                           cwd=ROOT, env=dict(os.environ, GIT_OPTIONAL_LOCKS="0"))
assert published.split(b"#[cfg(test)]", 1)[0] == source.read_bytes().split(b"#[cfg(test)]", 1)[0]
failed = json.loads((OUT / "05-final-pinned-fmt.json").read_bytes())
assert failed["exit_code"] == 1 and failed["sources_unchanged"] and failed["shared_index_unchanged"]
assert not failed["changed_immutable_inputs"] and not failed["timed_out"]
assert next(row for row in failed["sources_after"] if row["path"] == str(source.relative_to(ROOT))) == READY["current_source"]
focused = json.loads((OUT / "04-final-affected-fixture.json").read_bytes())
assert focused["exit_code"] == 0 and focused["sources_unchanged"] and focused["shared_index_unchanged"]
assert not focused["changed_immutable_inputs"] and not focused["timed_out"]
primary_rows = [row for row in focused["required_current_sources"] if row["path"] != str(source.relative_to(ROOT))]
assert all(seal(ROOT / row["path"]) == row for row in primary_rows)
for row in BEFORE["original_input_seals"] + BEFORE["canonical_locks"]:
    assert seal(ROOT / row["path"]) == row
index_path = Path(BEFORE["shared_index"]["absolute_path"])
index = {"absolute_path": str(index_path), "bytes": index_path.stat().st_size, "sha256": digest(index_path.read_bytes())}
assert index == BEFORE["shared_index"]
current = source.read_bytes()
relative = str(source.relative_to(ROOT))
patch = (("diff --git a/" + relative + " b/" + relative + "\n") + "".join(
    difflib.unified_diff(published.decode().splitlines(True), current.decode().splitlines(True),
                         fromfile="a/" + relative, tofile="b/" + relative))).encode()
record = {"schema": "krds/a762-fixture-format-source-ready@1", "parent": BEFORE["parent"],
          "recorded_utc": datetime.datetime.now(datetime.timezone.utc).isoformat(),
          "previous_readiness": seal(OUT / "03-fixture-source-ready.json"),
          "before_source": READY["current_source"], "before_snapshot": READY["source_snapshot"],
          "current_source": seal(source), "source_snapshot": save("fixture-custody-formatted-source-ready.rs.asset", current),
          "patch": save("fixture-path-a762-formatted.patch", patch),
          "only_delta_since_focused_pass": {"before": old_line.decode(), "after": new_lines.decode()},
          "all_other_bytes_unchanged_since_focused_pass": True,
          "production_prefix_unchanged": True,
          "production_prefix_sha256": READY["production_prefix_sha256"],
          "other_controls_unchanged": READY["other_controls_unchanged"],
          "existing_negative_assertion_and_metadata_mutation_unchanged": True,
          "focused_pass_reused": {"receipt": seal(OUT / "04-final-affected-fixture.json"),
                                  "command_sha256": focused["command_sha256"],
                                  "reason": "Only the new assertion's layout changed; all expressions, literals and existing assertions remain byte-identical."},
          "retained_first_fmt_failure": {"receipt": seal(OUT / "05-final-pinned-fmt.json"),
                                         "stdout": failed["stdout"], "stderr": failed["stderr"]},
          "required_current_primary_sources": primary_rows,
          "immutable_inputs_unchanged": True, "shared_index": index, "shared_index_unchanged": True,
          "actual_windows_qualification": False, "original_integration_and_gui_executed": False,
          "additional_native_transitions_accepted": False}
identity = save("07-fixture-format-source-ready.json", (json.dumps(record, ensure_ascii=False, indent=2) + "\n").encode())
runner = (OUT / "run-final-check.py").read_text()
replacements = {"03-fixture-source-ready.json": "07-fixture-format-source-ready.json",
                "combined-source-preflight.json": "combined-source-preflight-2.json",
                "cli-before-final-build.asset": "cli-before-final-build-2.asset",
                '"combined-" + name': '"combined-2-" + name',
                "combined-disk-before.stdout": "combined-disk-before-2.stdout"}
for before, after in replacements.items():
    assert before in runner
    runner = runner.replace(before, after)
runner_identity = save("run-final-check-2.py", runner.encode())
print(json.dumps({"receipt": identity, "source": record["current_source"], "patch": record["patch"],
                  "runner": runner_identity, "focused_pass_reused": True}, indent=2))
