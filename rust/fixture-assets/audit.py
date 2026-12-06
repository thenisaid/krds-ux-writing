#!/usr/bin/env python3
"""Independent byte/mode/path and immutable-record proof; never executes originals."""
import base64
import csv
import gzip
import hashlib
import io
import json
import os
from pathlib import Path
import shutil
import stat
import subprocess
import sys
import tempfile

ASSETS = Path(__file__).resolve().parent
ROOT = ASSETS.parent.parent
VALIDATION = ASSETS / "validation"
BINARY = ASSETS / "target/native-check/debug/krds-fixture-assets"
SUPPLEMENT = ASSETS / "supplemental/v1"
SETUP = ASSETS / "supplemental/v2"
INTEGRATION = ASSETS / "supplemental/v3"
LINT_BASE = ASSETS / "supplemental/v4"


def digest(data):
    return hashlib.sha256(data).hexdigest()


def write(name, data):
    VALIDATION.mkdir(exist_ok=True)
    path = VALIDATION / name
    encoded = (json.dumps(data, ensure_ascii=False, indent=2) + "\n").encode("utf-8")
    if path.exists():
        assert path.read_bytes() == encoded, "original baseline evidence is frozen"
    else:
        path.write_bytes(encoded)


def bundle(directory=None):
    directory = directory or ASSETS / "bundle"
    encoded = (directory / "manifest.json").read_bytes()
    seal = (directory / "manifest.sha256").read_text().strip()
    assert digest(encoded) == seal, "manifest changed after sealing"
    manifest = json.loads(encoded)
    objects = {}
    for key, item in manifest["objects"].items():
        compressed = (directory / "objects" / (key + ".gz")).read_bytes()
        assert len(compressed) == item["gzip_bytes"]
        assert digest(compressed) == item["gzip_sha256"]
        raw = gzip.decompress(compressed)
        assert len(raw) == item["bytes"] and digest(raw) == key
        assert compressed[4:8] == bytes(4), "gzip timestamp must be deterministic"
        objects[key] = raw
    return manifest, objects, seal


def snapshot(root, manifest, objects):
    rows = []
    for entry in manifest["entries"]:
        raw_path = base64.b64decode(entry["path_base64"], validate=True)
        path = os.fsencode(root) + b"/" + raw_path
        metadata = os.lstat(path)
        row = {"path_base64": entry["path_base64"], "kind": entry["kind"],
               "mode": stat.S_IMODE(metadata.st_mode)}
        assert row["mode"] == entry["mode"], raw_path
        if entry["kind"] == "file":
            assert stat.S_ISREG(metadata.st_mode), raw_path
            with open(path, "rb") as source:
                raw = source.read()
            assert raw == objects[entry["sha256"]], raw_path
            row.update(bytes=len(raw), sha256=digest(raw))
        elif entry["kind"] == "symlink":
            assert stat.S_ISLNK(metadata.st_mode), raw_path
            target = os.readlink(path)
            assert target == base64.b64decode(entry["target_base64"], validate=True)
            row.update(bytes=len(target), sha256=digest(target),
                       target_base64=base64.b64encode(target).decode("ascii"))
        else:
            assert stat.S_ISDIR(metadata.st_mode), raw_path
        rows.append(row)
    return rows


def immutable():
    encoded = (ASSETS / "immutable-records.json").read_bytes()
    rows = json.loads(encoded)
    cases = {}
    for entry in rows:
        raw = (ROOT / entry["path"]).read_bytes()
        assert len(raw) == entry["bytes"] and digest(raw) == entry["sha256"], entry["path"]
        if entry["path"].endswith("/cases.jsonl"):
            cases[entry["path"]] = sum(bool(line.strip()) for line in raw.splitlines())
    return {"snapshot_sha256": digest(encoded), "files": len(rows),
            "bytes": sum(row["bytes"] for row in rows), "case_counts": cases}


def native(command, root=None):
    args = [str(BINARY), command]
    if root is not None:
        args += ["--root", str(root)]
    run = subprocess.run(args, env={"PATH": ""}, capture_output=True, check=False)
    assert run.returncode == 0, run.stderr.decode("utf-8", "replace")
    return json.loads(run.stdout)


def cli_seed(manifest, objects):
    seed = json.loads((ROOT / "rust/cli/fixtures/seed.json").read_bytes())
    prefix = b"rust/cli/fixtures/input/"
    archived = {base64.b64decode(e["path_base64"])[len(prefix):].decode("utf-8"): e
                for e in manifest["entries"]
                if base64.b64decode(e["path_base64"]).startswith(prefix)}
    assert set(archived) == {row[0] for row in seed}, "full CLI seed name set differs"
    for name, kind, *value in seed:
        entry = archived[name]
        assert entry["kind"] == kind, name
        if kind == "file":
            assert objects[entry["sha256"]] == base64.b64decode(value[0]), name
        elif kind == "symlink":
            assert base64.b64decode(entry["target_base64"]) == value[0].encode(), name
    return len(seed)


def remaining_lint(manifest):
    archived = {base64.b64decode(e["path_base64"]).decode("utf-8")
                for e in manifest["entries"] if e["kind"] != "directory"}
    audited = list(csv.DictReader((ROOT / "rust/final-integration-audit/lint-blocking-paths.tsv").open(), delimiter="\t"))
    remaining = [row for row in audited if row["path"] not in archived]
    with (VALIDATION / "remaining-audited-lint-paths.tsv").open("w") as output:
        writer = csv.DictWriter(output, fieldnames=audited[0].keys(), delimiter="\t", lineterminator="\n")
        writer.writeheader()
        writer.writerows(remaining)
    selected = [row for row in audited if row["scope"] == "prospective" and row["path"] in archived]
    for row in selected:
        entry = next(e for e in manifest["entries"] if e.get("path_utf8") == row["path"])
        assert entry["sha256"] == row["input_sha256"], row["path"]
    return {"archived_audited_paths": len(selected),
            "archived_new_errors": sum(int(row["new_errors"]) for row in selected),
            "remaining_are_supplied_audit_findings": True}


def before():
    manifest, objects, seal = bundle()
    output = {"schema": "krds/fixture-source-before@1", "manifest_sha256": seal,
              "entries": snapshot(ROOT, manifest, objects), "immutable": immutable(),
              "cli_seed_entries": cli_seed(manifest, objects), "audit": remaining_lint(manifest)}
    write("source-before.json", output)
    write("immutable-before.json", native("immutable", ROOT))
    print(json.dumps({"passed": True, "source_entries": len(output["entries"]),
                      "immutable_files": output["immutable"]["files"], "audit": output["audit"]}))


def after():
    manifest, objects, seal = bundle()
    baseline = json.loads((VALIDATION / "source-before.json").read_bytes())
    assert seal == baseline["manifest_sha256"]
    assert immutable() == baseline["immutable"], "record bytes or cases changed"
    stage = Path(tempfile.mkdtemp(prefix="decoded-proof-", dir=ASSETS / "target"))
    try:
        materialized = native("materialize", stage)
        verified = native("verify", stage)
        for key in ["supplemental", "integration_audit", "lint_base"]:
            materialized.pop(key, None)
            verified.pop(key, None)
        assert materialized == verified
        assert snapshot(stage, manifest, objects) == baseline["entries"], "decoded bytes, modes or path contracts differ"
        assert cli_seed(manifest, objects) == baseline["cli_seed_entries"]
        for entry in manifest["entries"]:
            if entry["kind"] != "directory":
                raw = os.fsencode(ROOT) + b"/" + base64.b64decode(entry["path_base64"])
                assert not os.path.lexists(raw), "raw fixture still exists in the published source tree"
        for tree in manifest["closed_trees"]:
            raw = os.fsencode(ROOT) + b"/" + base64.b64decode(tree)
            assert not os.path.lexists(raw), "raw closed fixture tree still exists"
        output = {"schema": "krds/fixture-decoded-after@1", "passed": True,
                  "manifest_sha256": seal, "exact_source_and_decoded_entries": len(baseline["entries"]),
                  "native_runtime_path": "", "materialized": materialized,
                  "immutable": baseline["immutable"], "cli_seed_entries": baseline["cli_seed_entries"],
                  "raw_committed_representation_removed": True}
        write("decoded-after.json", output)
        write("immutable-after.json", native("immutable", ROOT))
        print(json.dumps({"passed": True, "entries": len(baseline["entries"]), "immutable_files": baseline["immutable"]["files"]}))
    finally:
        shutil.rmtree(stage)


def supplemental_write(name, data, directory=SUPPLEMENT):
    output = directory / "validation"
    output.mkdir(parents=True, exist_ok=True)
    path = output / name
    encoded = (json.dumps(data, ensure_ascii=False, indent=2) + "\n").encode("utf-8")
    if path.exists():
        assert path.read_bytes() == encoded, "versioned supplemental evidence is frozen"
    else:
        path.write_bytes(encoded)


def frozen_original_evidence():
    paths = [*sorted((ASSETS / "bundle").rglob("*")), *sorted(VALIDATION.rglob("*")), ASSETS / "immutable-records.json"]
    return [{"path": str(p.relative_to(ROOT)), "bytes": p.stat().st_size,
             "sha256": digest(p.read_bytes())} for p in paths if p.is_file()]


def supplemental_assertions():
    transition = json.loads((SETUP / "authorized-setup-transition.json").read_bytes())
    original = (SUPPLEMENT / "immutable-records.json").read_bytes()
    encoded = (SETUP / "immutable-records.json").read_bytes()
    assert digest(original) == transition["from_records_sha256"]
    assert digest(encoded) == transition["to_records_sha256"]
    archived = (ROOT / transition["original_source_archive"]).read_bytes()
    assert digest(archived) == transition["original_source_sha256"]
    original_record, = json.loads(original)
    assert original_record["path"] == transition["original_source_path"]
    assert len(archived) == original_record["bytes"]
    assert digest(archived) == original_record["sha256"]
    current_bytes = (ROOT / transition["original_source_path"]).read_bytes()
    assert digest(current_bytes) == transition["current_source_sha256"]
    boundary = (ROOT / transition["boundary_report_path"]).read_bytes()
    assert digest(boundary) == transition["boundary_report_sha256"]
    current = current_bytes.decode("utf-8")
    restored = current.split("\n#[test]\nfn explicit_zero_counters_preserve_the_original_summary_with_unused_byte_environment")[0].replace(
        "        // This immutable original recording has empty counter inputs.\n"
        "        // Explicit zero inputs have their own original recording below.\n"
        "        command.env(key, \"\");", "        command.env(key, \"0\");").encode()
    assert restored == archived, "all original assertion source bytes must remain exact"
    for row in json.loads(encoded):
        raw = (ROOT / row["path"]).read_bytes()
        assert len(raw) == row["bytes"] and digest(raw) == row["sha256"], row["path"]
    return digest(encoded)


def supplemental_before():
    manifest, objects, seal = bundle(SUPPLEMENT / "bundle")
    audited = json.loads((SUPPLEMENT / "audited-captures.json").read_bytes())
    for row in audited:
        raw = (ROOT / row["path"]).read_bytes()
        assert len(raw) == row["bytes"] and digest(raw) == row["sha256"]
        entry = next(e for e in manifest["entries"] if e.get("path_utf8") == row["path"])
        assert entry["bytes"] == row["bytes"] and entry["sha256"] == row["sha256"]
    output = {"schema": "krds/supplemental-source-before@1", "manifest_sha256": seal,
              "entries": snapshot(ROOT, manifest, objects), "immutable": immutable(),
              "supplemental_assertions_sha256": supplemental_assertions(),
              "original_evidence": frozen_original_evidence(), "audited_capture_files": len(audited)}
    supplemental_write("source-before.json", output)
    supplemental_write("immutable-before.json", native("immutable", ROOT))
    supplemental_write("immutable-supplement-before.json", native("immutable-supplement", ROOT))
    print(json.dumps({"passed": True, "entries": len(output["entries"]), "audited_capture_files": len(audited), "immutable_files": output["immutable"]["files"]}))


def supplemental_audit(original, manifest, objects):
    captures = json.loads((SUPPLEMENT / "audited-captures.json").read_bytes())
    selected = json.loads((SUPPLEMENT / "selection.json").read_bytes())["files"]
    files = {entry["path_utf8"]: entry for entry in manifest["entries"] if entry["kind"] == "file"}
    assert set(files) == set(selected) == {row["path"] for row in captures}
    for row in captures:
        entry = files[row["path"]]
        assert entry["bytes"] == row["bytes"] and entry["sha256"] == row["sha256"]
        raw = objects[entry["sha256"]]
        assert len(raw) == row["bytes"] and digest(raw) == row["sha256"]
    source = ROOT / "rust/final-integration-audit/lint-blocking-paths.tsv"
    audit_bytes = source.read_bytes()
    audited = list(csv.DictReader(io.StringIO(audit_bytes.decode("utf-8")), delimiter="\t"))
    covered = [row for row in audited if row["scope"] == "prospective" and row["path"] in files]
    assert {row["path"] for row in covered} == set(files)
    assert all(row["input_sha256"] == files[row["path"]]["sha256"] for row in covered)
    archived = {entry["path_utf8"] for item in [original, manifest]
                for entry in item["entries"] if entry["kind"] != "directory"}
    remaining = [row for row in audited if row["path"] not in archived]
    buffer = io.StringIO()
    writer = csv.DictWriter(buffer, fieldnames=audited[0].keys(), delimiter="\t", lineterminator="\n")
    writer.writeheader()
    writer.writerows(remaining)
    encoded = buffer.getvalue().encode("utf-8")
    path = SETUP / "validation/remaining-audited-lint-paths.tsv"
    if path.exists():
        assert path.read_bytes() == encoded, "versioned remaining-path evidence is frozen"
    else:
        path.write_bytes(encoded)
    supplemental_write("audit-coverage.json", {
        "schema": "krds/supplemental-audit-coverage@1", "passed": True,
        "supplied_audit_path": str(source.relative_to(ROOT)), "supplied_audit_sha256": digest(audit_bytes),
        "supplemental_capture_files": len(captures), "supplemental_audited_new_errors": sum(int(row["new_errors"]) for row in covered),
        "combined_archived_prospective_paths": sum(row["scope"] == "prospective" and row["path"] in archived for row in audited),
        "combined_archived_new_errors": sum(int(row["new_errors"]) for row in audited if row["scope"] == "prospective" and row["path"] in archived),
        "remaining_prospective_paths": sum(row["scope"] == "prospective" for row in remaining),
        "remaining_path_table_sha256": digest(encoded), "remaining_are_supplied_audit_findings": True,
    }, SETUP)


def supplemental_after():
    original, original_objects, original_seal = bundle()
    manifest, objects, seal = bundle(SUPPLEMENT / "bundle")
    baseline = json.loads((SUPPLEMENT / "validation/source-before.json").read_bytes())
    original_before = json.loads((VALIDATION / "source-before.json").read_bytes())
    original_after = json.loads((VALIDATION / "decoded-after.json").read_bytes())
    assert seal == baseline["manifest_sha256"] and original_seal == original_before["manifest_sha256"]
    assert immutable() == baseline["immutable"] == original_before["immutable"]
    transition = json.loads((SETUP / "authorized-setup-transition.json").read_bytes())
    assert baseline["supplemental_assertions_sha256"] == transition["from_records_sha256"]
    assert supplemental_assertions() == transition["to_records_sha256"]
    assert frozen_original_evidence() == baseline["original_evidence"]
    stage = Path(tempfile.mkdtemp(prefix="supplemental-proof-", dir=ASSETS / "target"))
    try:
        report = native("materialize", stage)
        assert native("verify", stage) == report
        report = {key: value for key, value in report.items()
                  if key not in ["integration_audit", "lint_base"]}
        original_report = {key: value for key, value in report.items() if key != "supplemental"}
        assert original_report == original_after["materialized"], "main report fields must remain exact"
        assert report["supplemental"]["manifest_sha256"] == seal
        assert snapshot(stage, original, original_objects) == original_before["entries"]
        assert snapshot(stage, manifest, objects) == baseline["entries"]
        assert cli_seed(original, original_objects) == 29
        for item in [original, manifest]:
            for entry in item["entries"]:
                if entry["kind"] != "directory":
                    raw = os.fsencode(ROOT) + b"/" + base64.b64decode(entry["path_base64"])
                    assert not os.path.lexists(raw), "raw comparison input returned to the published tree"
            for tree in item["closed_trees"]:
                raw = os.fsencode(ROOT) + b"/" + base64.b64decode(tree)
                assert not os.path.lexists(raw), "raw closed fixture tree returned to the published tree"
        supplemental_audit(original, manifest, objects)
        output = {"schema": "krds/supplemental-decoded-after@2", "passed": True,
                  "original_manifest_sha256": original_seal, "supplemental_manifest_sha256": seal,
                  "original_report_fields_unchanged": True, "original_evidence_unchanged": True,
                  "native_runtime_path": "", "materialized": report,
                  "original_entries": len(original_before["entries"]), "supplemental_entries": len(baseline["entries"]),
                  "immutable": baseline["immutable"], "supplemental_assertions_sha256": supplemental_assertions(),
                  "original_supplemental_assertions_sha256": baseline["supplemental_assertions_sha256"],
                  "authorized_setup_transition": transition,
                  "all_raw_comparison_inputs_removed": True}
        supplemental_write("decoded-after.json", output, SETUP)
        supplemental_write("immutable-after.json", native("immutable", ROOT), SETUP)
        supplemental_write("immutable-supplement-after.json", native("immutable-supplement", ROOT), SETUP)
        print(json.dumps({"passed": True, "original_entries": output["original_entries"], "supplemental_entries": output["supplemental_entries"], "immutable_files": output["immutable"]["files"]}))
    finally:
        shutil.rmtree(stage)


def previous_supplemental_evidence(directory):
    roots = [SUPPLEMENT, SETUP]
    if directory == LINT_BASE:
        roots.append(INTEGRATION)
    paths = [path for root in roots for path in sorted(root.rglob("*")) if path.is_file()]
    return [{"path": str(path.relative_to(ROOT)), "bytes": path.stat().st_size,
             "sha256": digest(path.read_bytes())} for path in paths]


def late_captures(directory, manifest, objects):
    encoded = (directory / "audited-captures.json").read_bytes()
    captures = json.loads(encoded)
    selected = json.loads((directory / "selection.json").read_bytes())["files"]
    files = {entry["path_utf8"]: entry for entry in manifest["entries"] if entry["kind"] == "file"}
    assert set(files) == set(selected) == {row["path"] for row in captures}
    for row in captures:
        entry = files[row["path"]]
        assert entry["bytes"] == row["bytes"] and entry["sha256"] == row["sha256"]
        assert len(objects[entry["sha256"]]) == row["bytes"]
        assert digest(objects[entry["sha256"]]) == row["sha256"]
        if "mode" in row:
            assert entry["mode"] == row["mode"]
    if directory == LINT_BASE:
        _, original_objects, _ = bundle()
        assert all(objects[row["sha256"]] == original_objects[row["sha256"]] for row in captures)
    return digest(encoded)


def late_deterministic(directory, manifest, seal):
    temporary = Path(tempfile.mkdtemp(prefix="repeated-capture-", dir=ASSETS / "target"))
    try:
        run = subprocess.run([str(BINARY), "capture", "--source", str(ROOT),
                              "--selection", str(directory / "selection.json"),
                              "--output", str(temporary / "bundle")],
                             env={"PATH": ""}, capture_output=True, check=False)
        assert run.returncode == 0, run.stderr.decode("utf-8", "replace")
        paths = sorted(path.relative_to(directory / "bundle")
                       for path in (directory / "bundle").rglob("*") if path.is_file())
        assert paths == sorted(path.relative_to(temporary / "bundle")
                               for path in (temporary / "bundle").rglob("*") if path.is_file())
        for path in paths:
            assert (directory / "bundle" / path).read_bytes() == (temporary / "bundle" / path).read_bytes(), path
        supplemental_write("deterministic-capture.json", {
            "schema": "krds/supplemental-deterministic-capture@1", "passed": True,
            "manifest_sha256": seal, "objects": len(manifest["objects"]),
            "every_manifest_seal_and_gzip_byte_identical": True, "native_runtime_path": "",
        }, directory)
    finally:
        shutil.rmtree(temporary)


def late_before(directory, key):
    manifest, objects, seal = bundle(directory / "bundle")
    captures_sha256 = late_captures(directory, manifest, objects)
    late_deterministic(directory, manifest, seal)
    output = {"schema": f"krds/{key}-source-before@1", "manifest_sha256": seal,
              "entries": snapshot(ROOT, manifest, objects), "immutable": immutable(),
              "captures_sha256": captures_sha256,
              "supplemental_assertions_sha256": supplemental_assertions(),
              "original_evidence": frozen_original_evidence(),
              "previous_supplemental_evidence": previous_supplemental_evidence(directory)}
    supplemental_write("source-before.json", output, directory)
    supplemental_write("immutable-before.json", native("immutable", ROOT), directory)
    supplemental_write("immutable-supplement-before.json", native("immutable-supplement", ROOT), directory)
    print(json.dumps({"passed": True, "archive": key, "source_entries": len(output["entries"]),
                      "immutable_files": output["immutable"]["files"]}))


def late_retire(directory, key):
    manifest, objects, seal = bundle(directory / "bundle")
    baseline = json.loads((directory / "validation/source-before.json").read_bytes())
    assert seal == baseline["manifest_sha256"]
    assert late_captures(directory, manifest, objects) == baseline["captures_sha256"]
    assert snapshot(ROOT, manifest, objects) == baseline["entries"]
    stage = Path(tempfile.mkdtemp(prefix=f"{key}-retirement-", dir=ASSETS / "target"))
    try:
        report = native("materialize", stage)
        assert native("verify", stage) == report
        assert snapshot(stage, manifest, objects) == baseline["entries"]
        selected = [entry for entry in manifest["entries"] if entry["kind"] == "file"]
        for entry in selected:
            path = os.fsencode(ROOT) + b"/" + base64.b64decode(entry["path_base64"])
            os.unlink(path)
        supplemental_write("retirement.json", {
            "schema": "krds/verified-raw-capture-retirement@1", "passed": True,
            "manifest_sha256": seal, "selected_paths": [entry["path_utf8"] for entry in selected],
            "exact_private_decoded_bytes_paths_and_modes_before_removal": True,
            "only_explicit_capture_files_removed": True,
        }, directory)
        print(json.dumps({"passed": True, "archive": key, "retired_files": len(selected)}))
    finally:
        shutil.rmtree(stage)


def late_after(directory, key):
    manifest, objects, seal = bundle(directory / "bundle")
    baseline = json.loads((directory / "validation/source-before.json").read_bytes())
    assert seal == baseline["manifest_sha256"]
    assert late_captures(directory, manifest, objects) == baseline["captures_sha256"]
    assert immutable() == baseline["immutable"]
    assert supplemental_assertions() == baseline["supplemental_assertions_sha256"]
    assert frozen_original_evidence() == baseline["original_evidence"]
    assert previous_supplemental_evidence(directory) == baseline["previous_supplemental_evidence"]
    stage = Path(tempfile.mkdtemp(prefix=f"{key}-proof-", dir=ASSETS / "target"))
    try:
        report = native("materialize", stage)
        assert native("verify", stage) == report
        assert report[key]["manifest_sha256"] == seal
        assert snapshot(stage, manifest, objects) == baseline["entries"]
        original, original_objects, original_seal = bundle()
        original_before = json.loads((VALIDATION / "source-before.json").read_bytes())
        original_after = json.loads((VALIDATION / "decoded-after.json").read_bytes())
        main_report = {name: value for name, value in report.items()
                       if name not in ["supplemental", "integration_audit", "lint_base"]}
        assert main_report == original_after["materialized"]
        assert snapshot(stage, original, original_objects) == original_before["entries"]
        supplemental, supplemental_objects, _ = bundle(SUPPLEMENT / "bundle")
        supplemental_before = json.loads((SUPPLEMENT / "validation/source-before.json").read_bytes())
        supplemental_after = json.loads((SETUP / "validation/decoded-after.json").read_bytes())
        assert snapshot(stage, supplemental, supplemental_objects) == supplemental_before["entries"]
        assert report["supplemental"] == supplemental_after["materialized"]["supplemental"]
        scopes = [original, supplemental, manifest]
        if directory == LINT_BASE:
            integration, integration_objects, _ = bundle(INTEGRATION / "bundle")
            integration_before = json.loads((INTEGRATION / "validation/source-before.json").read_bytes())
            integration_after = json.loads((INTEGRATION / "validation/decoded-after.json").read_bytes())
            assert snapshot(stage, integration, integration_objects) == integration_before["entries"]
            assert report["integration_audit"] == integration_after["materialized"]["integration_audit"]
            scopes.append(integration)
        for scope in scopes:
            for entry in scope["entries"]:
                if entry["kind"] != "directory":
                    path = os.fsencode(ROOT) + b"/" + base64.b64decode(entry["path_base64"])
                    assert not os.path.lexists(path), "raw comparison input returned to the published tree"
            for tree in scope["closed_trees"]:
                path = os.fsencode(ROOT) + b"/" + base64.b64decode(tree)
                assert not os.path.lexists(path), "raw closed fixture tree returned to the published tree"
        if directory == INTEGRATION:
            report.pop("lint_base")
        supplemental_write("decoded-after.json", {
            "schema": f"krds/{key}-decoded-after@1", "passed": True,
            "manifest_sha256": seal, "original_manifest_sha256": original_seal,
            "exact_source_and_decoded_entries": len(baseline["entries"]),
            "captures_sha256": baseline["captures_sha256"], "native_runtime_path": "",
            "materialized": report, "immutable": baseline["immutable"],
            "supplemental_assertions_sha256": baseline["supplemental_assertions_sha256"],
            "original_report_fields_unchanged": True, "all_previous_evidence_unchanged": True,
            "raw_selected_comparison_inputs_removed": True,
            "original_base_objects_exact": directory == LINT_BASE,
        }, directory)
        supplemental_write("immutable-after.json", native("immutable", ROOT), directory)
        supplemental_write("immutable-supplement-after.json", native("immutable-supplement", ROOT), directory)
        print(json.dumps({"passed": True, "archive": key, "entries": len(baseline["entries"]),
                          "immutable_files": baseline["immutable"]["files"]}))
    finally:
        shutil.rmtree(stage)


if __name__ == "__main__":
    {"before": before, "after": after, "supplement-before": supplemental_before,
     "supplement-after": supplemental_after,
     "integration-before": lambda: late_before(INTEGRATION, "integration_audit"),
     "integration-retire": lambda: late_retire(INTEGRATION, "integration_audit"),
     "integration-after": lambda: late_after(INTEGRATION, "integration_audit"),
     "lint-base-before": lambda: late_before(LINT_BASE, "lint_base"),
     "lint-base-retire": lambda: late_retire(LINT_BASE, "lint_base"),
     "lint-base-after": lambda: late_after(LINT_BASE, "lint_base")}[sys.argv[1]]()
