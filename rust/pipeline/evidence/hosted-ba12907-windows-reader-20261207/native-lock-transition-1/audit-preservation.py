from pathlib import Path
import hashlib
import json
import os
import re
import stat
import subprocess

ROOT = Path(__file__).resolve().parents[5]
OUT = Path(__file__).resolve().parent
EVIDENCE = OUT.parent
BASE = "ba129077b9572ee94983487795f2b9e54a6b5ff1"
BEFORE = json.loads((EVIDENCE / "before.json").read_bytes())


def digest(raw):
    return hashlib.sha256(raw).hexdigest()


def encoded(value):
    return json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode()


def seal(path):
    assert path.is_file() and not path.is_symlink(), path
    raw = path.read_bytes()
    return {"path": str(path.relative_to(ROOT)), "bytes": len(raw),
            "sha256": digest(raw), "mode": stat.S_IMODE(path.stat().st_mode)}


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT,
                                   env=dict(os.environ, GIT_OPTIONAL_LOCKS="0"))


def save_json(path, value):
    with path.open("xb") as stream:
        stream.write((json.dumps(value, ensure_ascii=False, indent=2) + "\n").encode())
    return seal(path)


parser = {"re": re}
parser_path = EVIDENCE / "initial/test-span-parser.py.asset"
exec(compile(parser_path.read_text(), str(parser_path), "exec"), parser)
spans = parser["rust_test_spans"]


def source_table():
    runner = EVIDENCE / "run-check.py"
    namespace = {"__file__": str(runner)}
    import sys
    original = sys.argv
    sys.argv = [str(runner), "99-read-only-table", "0", "true"]
    try:
        exec(compile(runner.read_text().split("\nprogram =", 1)[0], str(runner), "exec"), namespace)
        return namespace["table"]()
    finally:
        sys.argv = original


def audit():
    assert git("rev-parse", "HEAD").decode().strip() == BASE
    shared_index = Path(BEFORE["shared_index"]["absolute_path"])
    observed_index = {"absolute_path": str(shared_index), "bytes": shared_index.stat().st_size,
                      "sha256": digest(shared_index.read_bytes())}
    assert observed_index == BEFORE["shared_index"]
    immutable_rows = BEFORE["original_input_seals"] + BEFORE["historical_deliveries"]
    immutable_rows += BEFORE["snapshots"] + [BEFORE["report"]]
    for row in immutable_rows:
        assert seal(ROOT / row["path"]) == row, row["path"]
    preserved_jobs = []
    for observation in BEFORE["actual_job_logs"]:
        identity = observation["identity"]
        assert seal(ROOT / identity["path"]) == identity
        preserved_jobs.append(observation)
    for revision, rows in BEFORE["published_test_bodies"].items():
        for row in rows:
            body = spans((ROOT / row["path"]).read_bytes())[row["name"]]
            assert len(body) == row["bytes"] and digest(body) == row["sha256"], (revision, row)
    definitions = []
    for directory in ["rust/pipeline/src", "rust/pipeline/tests"]:
        for path in sorted((ROOT / directory).rglob("*.rs")):
            definitions.extend({"path": str(path.relative_to(ROOT)), "name": name,
                                "bytes": len(body), "sha256": digest(body)}
                               for name, body in spans(path.read_bytes()).items())
    corpus = [row for row in BEFORE["original_input_seals"]
              if row["path"].endswith("cases.jsonl") and "/switch-linux-rs/" not in row["path"]]
    assert len(corpus) == 33
    assert sum(sum(bool(line.strip()) for line in (ROOT / row["path"]).read_bytes().splitlines())
               for row in corpus) == 6239
    linux = [row for row in BEFORE["original_input_seals"] if "/switch-linux-rs/" in row["path"]]
    assert len(linux) == 3
    linux_cases = next(row for row in linux if row["path"].endswith("cases.jsonl"))
    assert sum(bool(line.strip()) for line in (ROOT / linux_cases["path"]).read_bytes().splitlines()) == 27
    original_proof_files = [row for row in BEFORE["original_input_seals"] if row not in linux]
    assert len(original_proof_files) == 99
    fixture_contracts = []
    for directory, contract_hash, manifest_hash, target_names in [
        ("rust/generation-core", "389c635f1360fdd81fa5a8ac5012d97849250282e847c890fecdafe9e3d427a7",
         "733237c397753fa43639eb909e891913e8fd9c6d0e9516ff7137a1387a8a9722", ["deep_json", "json_records"]),
        ("rust/http-host", "0a2b3d207ab7dd048b897f7bb04168ce329e5c353529a262a37e435fbbcab0ac",
         "550ab526078c4c88289b99e35cc838673148e1e5170183acb45719e302f84dbe", ["asset_root", "body_order", "settings", "transport"]),
    ]:
        contract_file = ROOT / directory / "tests/fixture-contract.json"
        manifest_file = ROOT / directory / "Cargo.toml"
        assert seal(contract_file)["sha256"] == contract_hash
        assert seal(manifest_file)["sha256"] == manifest_hash
        contract = json.loads(contract_file.read_bytes())
        assert sorted(row["name"] for row in contract["original_test_targets"]) == sorted(target_names)
        original_copies = []
        for row in contract["original_test_targets"] + contract["fixtures"]:
            original, shipped = ROOT / row["original"], ROOT / row["shipped"]
            published_bytes = git("show", BASE + ":" + row["original"])
            assert original.read_bytes() == shipped.read_bytes() == published_bytes
            assert len(published_bytes) == row["bytes"] and digest(published_bytes) == row["sha256"]
            assert seal(original)["mode"] == seal(shipped)["mode"] == row["mode"]
            published_mode = int(git("ls-tree", BASE, "--", row["original"]).split()[0], 8) & 0o777
            assert published_mode == row["mode"]
            original_copies.append({"original": seal(original), "shipped": seal(shipped),
                                    "published_bytes_and_mode_unchanged": True})
        fixture_contracts.append({"directory": directory, "contract": seal(contract_file),
                                  "manifest": seal(manifest_file), "target_names": target_names,
                                  "original_and_copied_inputs": original_copies})
    bootstrap = []
    for name, hash_value in [
        ("rust/default-build/bootstrap/bootstrap-manifest.json", "3576ab8655195462caa6ae1a3655e59a113e551e7a966e1b1521985637a93841"),
        ("rust/default-build/bootstrap/krds-build-bootstrap-linux-x64", "50bd538dcdc023e61a13e4dd921590bfeb6fbd7758c342bd377dd1d868b964f6"),
        ("rust/default-build/bootstrap-loader.mjs", "463395d10db2933ad836bc2bb8c1b89b0c9c96d17bba4b2167b713268bd3da50"),
    ]:
        observed = seal(ROOT / name)
        assert observed["sha256"] == hash_value
        bootstrap.append(observed)
    manifest = json.loads((ROOT / "rust/default-build/bootstrap/bootstrap-manifest.json").read_bytes())
    assert len(manifest["inputs"]) == 11
    for name, row in manifest["inputs"].items():
        observed = seal(ROOT / name)
        assert observed["bytes"] == row["bytes"] and observed["sha256"] == row["sha256"]
        bootstrap.append(observed)
    locked_canonical = []
    for row in BEFORE["sources"]:
        if row["path"].endswith("Cargo.lock") or row["path"].startswith(".github/workflows/"):
            assert seal(ROOT / row["path"]) == row, row["path"]
            locked_canonical.append(row)
        if row["path"].startswith("rust/pipeline/src/") and row["path"] not in [
            "rust/pipeline/src/bootstrap.rs", "rust/pipeline/src/app.rs", "rust/pipeline/src/lib.rs"
        ]:
            assert seal(ROOT / row["path"]) == row, row["path"]
    all_canonical_locks = []
    for entry in git("ls-tree", "-rz", "--full-tree", BASE).split(b"\0"):
        if not entry:
            continue
        metadata, raw_path = entry.split(b"\t", 1)
        name = raw_path.decode()
        if not name.endswith("Cargo.lock"):
            continue
        mode = int(metadata.split()[0], 8) & 0o777
        raw = git("show", BASE + ":" + name)
        actual = seal(ROOT / name)
        assert actual["bytes"] == len(raw) and actual["sha256"] == digest(raw)
        assert actual["mode"] == mode
        all_canonical_locks.append(actual)
    assert len(all_canonical_locks) == 67
    archive_receipt = json.loads((OUT / "pre-correction-custody.json").read_bytes())
    assert seal(ROOT / archive_receipt["archive"]["path"]) == archive_receipt["archive"]
    for row in [archive_receipt["retained_cli_snapshot"],
                {"path": "rust/pipeline/evidence/hosted-ba12907-windows-reader-20261207/reader-source-ready.json",
                 "sha256": "bf81cee868747c6af022d35b78e3c9693aa065399a504b31a4da85acb8dc2f05", "mode": 0o644}]:
        actual = seal(ROOT / row["path"])
        assert actual["sha256"] == row["sha256"] and actual["mode"] == row["mode"]
    assert seal(ROOT / "rust/pipeline/src/bootstrap.rs")["sha256"] == "c92298a10c8e64c85d3477b2c81ee80884a7b554f2f4a62ff0452d0f09882c78"
    return {"schema": "krds/ba12907-immutable-input-audit@1", "parent": BASE,
            "audit_source": seal(Path(__file__).resolve()),
            "shared_index_before": BEFORE["shared_index"], "shared_index_after": observed_index,
            "shared_index_unchanged": True, "original_proof_files": original_proof_files,
            "original_bridge_slots": 33, "original_bridge_cases": 6239,
            "linux_profile_files": linux, "linux_profile_cases": 27,
            "published_test_bodies": BEFORE["published_test_bodies"],
            "current_test_definitions": definitions,
            "all_published_test_bodies_and_original_proof_files_unchanged": True,
            "fixture_contracts": fixture_contracts, "canonical_locks_and_workflows": locked_canonical,
            "all_67_canonical_published_locks": all_canonical_locks,
            "bootstrap_inputs_and_bundle": bootstrap, "job_logs_with_custody_limits": preserved_jobs,
            "historical_deliveries": BEFORE["historical_deliveries"], "original_report": BEFORE["report"],
            "initial_snapshots": BEFORE["snapshots"], "pre_correction_custody": seal(OUT / "pre-correction-custody.json"),
            "historical_receipt14_cli": archive_receipt["retained_cli_snapshot"],
            "all_20_second_gui_deadlines_unchanged": True,
            "actual_windows_qualification": False, "actual_hosted_after_lift_qualification": False}


if __name__ == "__main__":
    report = audit()
    identity = save_json(OUT / "independent-preservation-audit-1.json", report)
    print(json.dumps({"receipt": identity, "definitions": len(report["current_test_definitions"]),
                      "published_body_counts": {revision: len(rows) for revision, rows in report["published_test_bodies"].items()},
                      "original_proof_files": len(report["original_proof_files"]),
                      "canonical_locks_and_workflows": len(report["canonical_locks_and_workflows"]),
                      "shared_index_unchanged": report["shared_index_unchanged"]}, indent=2))
