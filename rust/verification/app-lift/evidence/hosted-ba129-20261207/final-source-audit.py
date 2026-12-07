#!/usr/bin/env python3
"""Independently audit published originals and contained native source copies."""
import argparse
import hashlib
import json
from pathlib import Path
import stat
import subprocess
import tomllib


ROOT = Path(__file__).resolve().parents[5]
PARENT = "ba129077b9572ee94983487795f2b9e54a6b5ff1"


def digest(data):
    return hashlib.sha256(data).hexdigest()


def read_ordinary(name):
    relative = Path(name)
    assert not relative.is_absolute() and ".." not in relative.parts, name
    path = ROOT
    for component in relative.parts:
        path = path / component
        mode = path.lstat().st_mode
        assert not stat.S_ISLNK(mode), name
        if path != ROOT / relative:
            assert stat.S_ISDIR(mode), name
    assert stat.S_ISREG(path.lstat().st_mode), name
    raw = path.read_bytes()
    return raw, {"path": name, "bytes": len(raw), "sha256": digest(raw),
                 "mode": stat.S_IMODE(path.lstat().st_mode)}


def published(name):
    raw = subprocess.check_output(["/usr/bin/git", "show", PARENT + ":" + name], cwd=ROOT)
    entry = subprocess.check_output(["/usr/bin/git", "ls-tree", PARENT, "--", name], cwd=ROOT)
    mode = int(entry.split()[0], 8) & 0o777
    return raw, {"path": name, "bytes": len(raw), "sha256": digest(raw), "mode": mode}


def unchanged(row):
    raw, current = read_ordinary(row["path"])
    reference, original = published(row["path"])
    assert current == row == original and raw == reference, row["path"]
    return current


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--out", required=True)
    args = parser.parse_args()
    out = Path(args.out)
    assert not out.exists(), str(out)
    assert subprocess.check_output(["/usr/bin/git", "rev-parse", "HEAD"], cwd=ROOT).decode().strip() == PARENT
    baseline_raw, baseline_identity = read_ordinary(
        "rust/verification/app-lift/evidence/hosted-ba129-20261207/primary-source-audit-1.json")
    baseline = json.loads(baseline_raw)
    assert baseline["parent"] == PARENT and baseline["passed"] is True
    assert baseline["original_slots"] == 33 and baseline["original_cases"] == 6239
    assert len(baseline["original_proof_files"]) == 99
    assert len(baseline["profile_files"]) == 5
    assert len(baseline["published_locks_unchanged"]) == 67
    originals = [unchanged(row) for key in (
        "original_proof_files", "profile_files", "published_locks_unchanged")
        for row in baseline[key]]
    originals.extend([unchanged(baseline["inventory"]), unchanged(baseline["origin"])])
    copies = []
    for pair in baseline["exact_production_copies"]:
        original = unchanged(pair["original"])
        original_bytes, _ = read_ordinary(original["path"])
        shipped_bytes, shipped = read_ordinary(pair["shipped"]["path"])
        assert shipped == pair["shipped"] and original_bytes == shipped_bytes
        assert original["mode"] == shipped["mode"]
        copies.append({"original": original, "shipped": shipped})
    contracts = []
    for directory, expected_names in (
        ("rust/generation-core", {"deep_json", "json_records"}),
        ("rust/http-host", {"asset_root", "body_order", "settings", "transport"}),
    ):
        raw, contract_identity = read_ordinary(directory + "/tests/fixture-contract.json")
        contract = json.loads(raw)
        assert contract["schema"] == "krds/retained-rust-test-fixtures@1"
        assert contract["parent"] == PARENT and contract["package"] == directory
        manifest_raw, manifest_identity = read_ordinary(directory + "/Cargo.toml")
        manifest = tomllib.loads(manifest_raw.decode())
        assert manifest["package"]["autotests"] is False
        targets = {(row["name"], row["path"]) for row in manifest["test"]}
        expected_targets = {(row["name"], row["cargo_path"])
                            for row in contract["original_test_targets"]}
        assert targets == expected_targets and len(manifest["test"]) == len(expected_names)
        assert {row["name"] for row in contract["original_test_targets"]} == expected_names
        original_test_paths = set(subprocess.check_output([
            "/usr/bin/git", "ls-tree", "-r", "--name-only", PARENT,
            "--", directory + "/tests/"], cwd=ROOT).decode().splitlines())
        original_test_paths = {name for name in original_test_paths if name.endswith(".rs")}
        assert original_test_paths == {row["original"] for row in contract["original_test_targets"]}
        retained = []
        for row in contract["original_test_targets"] + contract["fixtures"]:
            original_bytes, original = read_ordinary(row["original"])
            published_bytes, published_identity = published(row["original"])
            shipped_bytes, shipped = read_ordinary(row["shipped"])
            expected = {key: row[key] for key in ("bytes", "sha256", "mode")}
            assert original_bytes == published_bytes == shipped_bytes
            assert {key: original[key] for key in expected} == expected
            assert {key: shipped[key] for key in expected} == expected
            assert original == published_identity
            assert row["shipped"].startswith(directory + "/")
            retained.append({"original": original, "shipped": shipped})
        contracts.append({"contract": contract_identity, "manifest": manifest_identity,
                          "targets": sorted(expected_targets), "retained": retained})
    index_path = subprocess.check_output(["/usr/bin/git", "rev-parse", "--git-path", "index"], cwd=ROOT).decode().strip()
    index = Path(index_path)
    if not index.is_absolute():
        index = ROOT / index
    report = {"schema": "krds/independent-final-source-audit@1", "parent": PARENT,
              "baseline": baseline_identity, "passed": True,
              "original_slots": 33, "original_cases": 6239,
              "original_proof_files": 99, "original_profiles": 5,
              "canonical_original_locks": 67, "published_originals": originals,
              "production_copies": copies, "contracts": contracts,
              "copied_fixture_records_are_new_original_proofs": False,
              "shared_index_sha256": digest(index.read_bytes()),
              "original_runtime_or_gate_executed": False}
    out.parent.mkdir(parents=True, exist_ok=True)
    with out.open("x") as stream:
        json.dump(report, stream, ensure_ascii=False, indent=2)
        stream.write("\n")
    print(json.dumps({key: report[key] for key in (
        "parent", "passed", "original_slots", "original_cases", "original_proof_files",
        "original_profiles", "canonical_original_locks", "original_runtime_or_gate_executed")},
        ensure_ascii=False))


if __name__ == "__main__":
    main()
