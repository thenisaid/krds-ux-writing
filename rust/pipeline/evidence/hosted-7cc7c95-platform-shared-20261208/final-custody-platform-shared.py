from pathlib import Path
import datetime
import hashlib
import json
import os
import stat
import subprocess
import sys
import time

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent
PRIOR = ROOT / "rust/pipeline/evidence/hosted-a7623c0-windows-fixture-path-20261208/12-final-delivery.json"
REVIEW_BASELINE = json.loads((ROOT / "rust/pipeline/evidence/hosted-a7623c0-linux-native-lock-review-20261208/01-review-baseline.json").read_bytes())
OLD = json.loads(PRIOR.read_bytes())
EXPECTED = json.loads((OUT / "13-final-platform-shared-source-handoff.json").read_bytes())["expected_and_verified"]
BOUNDARY = ROOT / "rust/build/hosted-a7623c0-1/86-focused-native-lock-custody-controls.json"
CLI = ROOT / "rust/pipeline/target/release/krds-pipeline"
BASE_PATHS = {row["path"] for row in OLD["source_table"]} | set(EXPECTED)
BASE_PATHS |= set(json.loads(BOUNDARY.read_bytes())["source_after"])
SCOPES = {str(Path(row["path"]).parent) for row in OLD["local_path_dependency_manifests"]}
SCOPES.add("rust/pipeline")


def digest(raw):
    return hashlib.sha256(raw).hexdigest()


def seal(path):
    st = path.lstat()
    assert stat.S_ISREG(st.st_mode) and st.st_nlink == 1, path
    raw = path.read_bytes()
    try:
        label = str(path.relative_to(ROOT))
    except ValueError:
        label = str(path)
    return {"path": label, "bytes": len(raw), "sha256": digest(raw), "mode": stat.S_IMODE(st.st_mode)}


def bare(row):
    return {key: row[key] for key in ("bytes", "sha256", "mode")}


def save(name, raw, mode=0o644):
    path = OUT / name
    with path.open("xb") as stream:
        stream.write(raw)
    path.chmod(mode)
    return seal(path)


def copy(path, name):
    original = seal(path)
    return {"original": original, "snapshot": save(name, path.read_bytes(), original["mode"])}


def source_paths():
    paths = set(BASE_PATHS)
    for scope in SCOPES:
        crate = ROOT / scope
        for leaf in ("Cargo.toml", "Cargo.lock", "build.rs"):
            if (crate / leaf).exists():
                paths.add(str((crate / leaf).relative_to(ROOT)))
        for directory in ("src", "tests", "fixtures", "assets"):
            parent = crate / directory
            if not parent.exists():
                continue
            assert not parent.is_symlink()
            for path in parent.rglob("*"):
                assert not path.is_symlink(), path
                if path.is_file():
                    paths.add(str(path.relative_to(ROOT)))
    return sorted(paths)


def capture_sources():
    return {relative: bare(seal(ROOT / relative)) for relative in source_paths()}


def capture_indices():
    return [seal(Path(row["path"]) if Path(row["path"]).is_absolute() else ROOT / row["path"])
            for row in REVIEW_BASELINE["indices"]]


def capture_originals():
    names = {row["path"] for row in REVIEW_BASELINE["original_proof_and_linux_profile_inputs"]}
    names |= {row["path"] for row in REVIEW_BASELINE["canonical_locks"]}
    names |= {row["path"] for row in REVIEW_BASELINE["historical_deliveries"] + REVIEW_BASELINE["historical_delivery_files"]}
    names |= {row["path"] for row in OLD["bootstrap_bundle_inputs"]}
    return {name: bare(seal(ROOT / name)) for name in sorted(names)}


def cli_snapshot(label, phase):
    return copy(CLI, label + ".cli-" + phase + ".asset")


def run_check(label, args):
    sources_before = capture_sources()
    indices_before = capture_indices()
    originals_before = capture_originals()
    for relative, row in EXPECTED.items():
        assert sources_before[relative] == row, relative
    overrides = {"GIT_OPTIONAL_LOCKS": "0", "RUSTUP_TOOLCHAIN": "1.99.1",
                 "CARGO_TARGET_DIR": str(ROOT / "rust/pipeline/target")}
    command = {"program": "/Users/7457948/.cargo/bin/cargo", "argv": ["+1.99.1"] + args,
               "cwd": str(ROOT), "environment_overrides": overrides, "timeout_seconds": 600}
    command_raw = (json.dumps(command, ensure_ascii=True, separators=(",", ":")) + "\n").encode()
    command_seal = save(label + ".command.json.asset", command_raw)
    stdout_path, stderr_path = OUT / (label + ".stdout"), OUT / (label + ".stderr")
    cli_before = cli_snapshot(label, "before")
    started = datetime.datetime.now(datetime.timezone.utc).isoformat()
    tick = time.monotonic()
    exit_code = None
    error = None
    timed_out = False
    environment = os.environ.copy()
    environment.update(overrides)
    with stdout_path.open("xb") as stdout, stderr_path.open("xb") as stderr:
        try:
            process = subprocess.Popen([command["program"]] + command["argv"], cwd=ROOT,
                                       env=environment, stdout=stdout, stderr=stderr)
            print(json.dumps({"label": label, "pid": process.pid, "command_sha256": command_seal["sha256"],
                              "started_utc": started}), flush=True)
            try:
                exit_code = process.wait(timeout=600)
            except subprocess.TimeoutExpired:
                timed_out = True
                process.terminate()
                try:
                    exit_code = process.wait(timeout=10)
                except subprocess.TimeoutExpired:
                    process.kill()
                    exit_code = process.wait()
        except OSError as failure:
            error = str(failure)
    stdout_path.chmod(0o644)
    stderr_path.chmod(0o644)
    sources_after = capture_sources()
    indices_after = capture_indices()
    originals_after = capture_originals()
    cli_after = cli_snapshot(label, "after")
    changed_sources = {name: {"before": sources_before.get(name), "after": sources_after.get(name)}
                       for name in set(sources_before) | set(sources_after)
                       if sources_before.get(name) != sources_after.get(name)}
    record = {"schema": "krds/final-native-lock-custody-check@1", "label": label,
              "command": command, "command_identity": command_seal, "command_sha256": command_seal["sha256"],
              "started_utc": started, "elapsed_seconds": time.monotonic() - tick,
              "exit_code": exit_code, "error": error, "timed_out": timed_out,
              "stdout": seal(stdout_path), "stderr": seal(stderr_path),
              "source_before": sources_before, "source_after": sources_after,
              "source_table_sha256": digest((json.dumps(sources_before, sort_keys=True, separators=(",", ":")) + "\n").encode()),
              "changed_source_inputs": changed_sources, "sources_unchanged": sources_before == sources_after,
              "indices_before": indices_before, "indices_after": indices_after, "both_indices_unchanged": indices_before == indices_after,
              "original_proofs_locks_historical_receipts_bootstrap_before": originals_before,
              "original_proofs_locks_historical_receipts_bootstrap_after": originals_after,
              "all_original_and_bootstrap_inputs_unchanged": originals_before == originals_after,
              "cli_before": cli_before, "cli_after": cli_after,
              "actual_source_identity_handoff": seal(OUT / "13-final-platform-shared-source-handoff.json"),
              "custody_recorder": seal(Path(__file__)),
              "actual_host_runtime_or_path_dependent_gate_invoked": False}
    receipt = save(label + ".json", (json.dumps(record, indent=2) + "\n").encode())
    print(json.dumps({"receipt": receipt, "exit_code": exit_code, "timed_out": timed_out,
                      "source_count": len(sources_after), "sources_unchanged": record["sources_unchanged"],
                      "indices_unchanged": record["both_indices_unchanged"],
                      "originals_unchanged": record["all_original_and_bootstrap_inputs_unchanged"],
                      "cli_after": cli_after["original"]}, indent=2), flush=True)
    assert sources_before == sources_after and indices_before == indices_after and originals_before == originals_after
    return 0 if exit_code == 0 and error is None and not timed_out else 1


if __name__ == "__main__":
    sys.exit(run_check(sys.argv[1], sys.argv[2:]))
