#!/usr/bin/env python3
"""Read-only integration audit; original behavior and hosted gates stay mandatory."""
from pathlib import Path
import datetime
import hashlib
import json
import os
import stat
import subprocess
import sys
import tomllib

ROOT = Path(__file__).resolve().parents[5]
OUT = Path(__file__).resolve().parent
PARENT = "ba129077b9572ee94983487795f2b9e54a6b5ff1"


def digest(raw):
    return hashlib.sha256(raw).hexdigest()


def ordinary(name):
    p = ROOT / name
    p.relative_to(ROOT)
    for parent in (p, *p.parents):
        if parent == ROOT:
            break
        if stat.S_ISLNK(parent.lstat().st_mode):
            raise RuntimeError("Refuse a source alias: " + name)
    mode = p.lstat().st_mode
    if not stat.S_ISREG(mode):
        raise RuntimeError("Refuse a nonordinary input: " + name)
    return p.read_bytes(), stat.S_IMODE(mode)


def seal(name):
    raw, mode = ordinary(name)
    return {"path": name, "bytes": len(raw), "sha256": digest(raw), "mode": mode}


def published(name):
    return subprocess.check_output(["git", "show", PARENT + ":" + name], cwd=ROOT)


def same_published(name):
    raw, _ = ordinary(name)
    if raw != published(name):
        raise RuntimeError("Published input changed: " + name)
    return seal(name)


def require_row(name, row):
    actual = seal(name)
    for key in ("bytes", "sha256", "mode"):
        if actual[key] != row[key]:
            raise RuntimeError("Input identity changed: " + name + " " + key)
    return actual


def main():
    label = sys.argv[1]
    target = OUT / (label + ".json")
    if target.exists():
        raise RuntimeError("Refuse an existing audit receipt")
    index = Path(subprocess.check_output(["git", "rev-parse", "--git-path", "index"], cwd=ROOT).decode().strip())
    if not index.is_absolute():
        index = ROOT / index
    before_index = digest(index.read_bytes())
    inventory_path = "rust/pipeline/proofs/original-inventory.json"
    inventory_seal = same_published(inventory_path)
    inventory = json.loads(ordinary(inventory_path)[0])
    assert inventory_seal["sha256"] == "b58a7df9a257fe4042cd2a0ef3c9b988a0316bff18c6c9f0f631c3dc89e9b02f"
    assert inventory["units"] == len(inventory["proofs"]) == 33
    assert inventory["cases"] == sum(p["cases"] for p in inventory["proofs"]) == 6239
    proof_files = []
    for proof in inventory["proofs"]:
        row = same_published(proof["case_path"])
        assert row["bytes"] == proof["case_bytes"]
        assert row["sha256"] == proof["cases_sha256"]
        proof_files.append(row)
        for leaf in ("recorded-from.json", "rust-anything.json"):
            proof_files.append(same_published(proof["proof"] + "/" + leaf))
    assert len(proof_files) == 99
    origin_path = "rust/native-support/host-profiles/origins.json"
    origin_seal = same_published(origin_path)
    assert origin_seal["sha256"] == "e5992ebb8836a77f610eb464c15cba53de7d8469e5ab420d3508f3c205fd4c26"
    origin = json.loads(ordinary(origin_path)[0])
    profile_files = []
    for key in ("mac", "linux", "capture", "staging", "metadata"):
        row = origin[key]
        require_row(row["path"], row)
        profile_files.append(same_published(row["path"]))
    assert origin["case_count"] == 27 and origin["ok_cases"] == 26 and origin["error_cases"] == 1
    tree = subprocess.check_output(["git", "ls-tree", "-rz", "--full-tree", PARENT], cwd=ROOT)
    locks = []
    for entry in tree.split(b"\0"):
        if entry:
            _, path = entry.split(b"\t", 1)
            name = os.fsdecode(path)
            if name.endswith("/Cargo.lock") or name == "Cargo.lock":
                locks.append(same_published(name))
    contracts = []
    for crate in ("generation-core", "http-host"):
        contract_name = "rust/" + crate + "/tests/fixture-contract.json"
        raw, _ = ordinary(contract_name)
        contract = json.loads(raw)
        assert contract["schema"] == "krds/retained-rust-test-fixtures@1" and contract["parent"] == PARENT
        manifest_name = "rust/" + crate + "/Cargo.toml"
        current = tomllib.loads(ordinary(manifest_name)[0].decode())
        old = tomllib.loads(published(manifest_name).decode())
        assert current["package"]["autotests"] is False
        del current["package"]["autotests"]
        targets = current.pop("test")
        assert current == old, "A native manifest changed beyond its complete explicit test targets"
        assert targets == [{"name": r["name"], "path": r["cargo_path"]} for r in contract["original_test_targets"]]
        records = []
        for row in (*contract["original_test_targets"], *contract["fixtures"]):
            require_row(row["original"], row)
            same_published(row["original"])
            require_row(row["shipped"], row)
            records.append({"original": seal(row["original"]), "shipped": seal(row["shipped"])})
        contracts.append({"contract": seal(contract_name), "manifest": seal(manifest_name), "targets": targets, "original_and_shipped": records})
    copies = []
    for original, shipped in (
        ("rust/api-shared-rs/src/port.rs", "rust/server-rs/src/shared.rs"),
        ("rust/characterization/generation-data.json", "rust/server-rs/src/generation-data.json"),
        ("rust/web/host/boot.asset", "rust/package/src/boot.asset"),
    ):
        original_seal = same_published(original)
        assert ordinary(original) == ordinary(shipped)
        copies.append({"original": original_seal, "shipped": seal(shipped)})
    selected = json.loads((OUT / "closure-inputs-2.json").read_bytes())
    view = Path(selected["view"])
    for row in selected["input_files"]:
        path = view / row["path"]
        assert stat.S_ISREG(path.lstat().st_mode)
        assert digest(path.read_bytes()) == row["sha256"]
        assert stat.S_IMODE(path.lstat().st_mode) == row["mode"]
    assert len(selected["input_files"]) == 80
    for leaf in ("api-shared-rs", "web", "characterization"):
        assert not (view / "rust" / leaf).exists()
    closure_differences = [r["path"] for r in selected["input_files"] if ordinary(r["path"])[0] != (view / r["path"]).read_bytes()]
    assert closure_differences == ["rust/server-rs/src/port.rs"]
    pre_format = (OUT / "server-port-before-fmt.rs.asset").read_bytes()
    assert pre_format == (view / "rust/server-rs/src/port.rs").read_bytes()
    final_port = pre_format.replace(b'serde_json::from_str(include_str!("generation-data.json"))\n            .map_err', b'serde_json::from_str(include_str!("generation-data.json")).map_err')
    assert final_port == ordinary("rust/server-rs/src/port.rs")[0]
    after_index = digest(index.read_bytes())
    assert before_index == after_index
    report = {"schema": "krds/primary-lift-closure-audit@1", "at_utc": datetime.datetime.now(datetime.timezone.utc).isoformat(), "parent": PARENT,
        "passed": True, "inventory": inventory_seal, "original_slots": 33, "original_cases": 6239, "original_proof_files": proof_files,
        "origin": origin_seal, "profile_files": profile_files, "published_locks_unchanged": locks,
        "contracts": contracts, "exact_production_copies": copies,
        "compile_only_source": seal(str((OUT / "closure-inputs-2.json").relative_to(ROOT))),
        "compile_only_files": 80, "final_source_difference": {"path": closure_differences[0], "before_sha256": digest(pre_format), "after": seal(closure_differences[0]), "only_two_rustfmt_line_collapses": True},
        "shared_index_before": before_index, "shared_index_after": after_index, "shared_index_unchanged": True,
        "qualification": "Read-only custody and compile-only source audit. Actual final-head full matrices, fixture custody, native lift and every runtime/product check remain required."}
    with target.open("x") as stream:
        json.dump(report, stream, ensure_ascii=False, indent=2)
        stream.write("\n")
    print(json.dumps({"receipt": str(target.relative_to(ROOT)), "sha256": digest(target.read_bytes()), "original_slots": 33, "original_cases": 6239, "proof_files": len(proof_files), "locks": len(locks), "native_test_targets": sum(len(c["targets"]) for c in contracts), "passed": True}))


if __name__ == "__main__":
    main()
