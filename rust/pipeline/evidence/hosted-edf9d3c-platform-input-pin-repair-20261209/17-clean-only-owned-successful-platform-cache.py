"""Recover space only from regenerable cache of the completed primary core command."""
from datetime import datetime, timezone
from pathlib import Path
import hashlib
import json
import os
import shutil
import subprocess

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent
METHOD = ROOT / "rust/pipeline/evidence/hosted-edf9d3c-native-method-repair-20261209"
TARGET = ROOT / "rust/build/hosted-edf9d3c-platform-pin-1/target"


def seal(path):
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return {"bytes": path.stat().st_size, "sha256": digest.hexdigest(),
            "mode": path.stat().st_mode & 0o777}


def binding(path):
    return {"path": str(path.relative_to(ROOT)), **seal(path)}


receipt_path = OUT / "16-reviewed-platform-pin-full-strict-release-clippy-1.json"
receipt = json.loads(receipt_path.read_text())
assert receipt["passed"] and receipt["exit_code"] == 0 and not receipt["timed_out"]
assert receipt["command"][1] == "CARGO_TARGET_DIR=" + str(TARGET)
assert receipt["all_source_original_178_and_five_indices_unchanged"]
assert TARGET.is_dir() and not TARGET.is_symlink() and TARGET.resolve() == TARGET
finished = datetime.fromisoformat(receipt["finished_utc"]).timestamp()
lock = TARGET / "release/.cargo-lock"
lsof = subprocess.run(["/usr/sbin/lsof", "-t", str(lock)], capture_output=True)
assert lsof.returncode == 1 and not lsof.stdout and not lsof.stderr, lsof.stderr
baseline = json.loads((METHOD / "00-before-functional-source-originals-five-indices-and-first-failures.json").read_text())
paths = {*(path for path in TARGET.rglob("*") if path.is_file() and path.stat().st_mode & 0o111),*(ROOT / path for path in baseline["original_178_before"]),
         *(Path(row["path"]) for row in baseline["five_existing_indices_before"].values()),
         *(ROOT / path for path in receipt["existing_or_built_release_test_executables"]),
         receipt_path,
         METHOD / "10-final-raw-method-core-original-900-and-five-controls-2.json",
         METHOD / "10-final-raw-method-core-original-900-and-five-controls-2.stdout",
         METHOD / "10-final-raw-method-core-original-900-and-five-controls-2.stderr",
         METHOD / "12-final-raw-method-shared-core-strict-release-clippy-1.stdout",
         METHOD / "12-final-raw-method-shared-core-strict-release-clippy-1.stderr"}
preserved_before = {str(path): seal(path) for path in paths}
for path, expected in receipt["existing_or_built_release_test_executables"].items():
    assert seal(ROOT / path) == expected, path
selected = []
for path in (TARGET / "release").rglob("*"):
    if not path.is_file() or path.is_symlink() or path.suffix not in (".rlib", ".rmeta", ".o"):
        continue
    metadata = path.stat()
    if metadata.st_mtime > finished or metadata.st_nlink != 1:
        continue
    assert not metadata.st_mode & 0o111
    assert path not in paths
    assert not any(parent.is_symlink() for parent in path.parents if parent != ROOT)
    selected.append((path, binding(path)))
assert selected
free_before = shutil.disk_usage(ROOT).free
for path, expected in selected:
    assert seal(path) == {key: expected[key] for key in ("bytes", "sha256", "mode")}
    path.unlink()
preserved_after = {str(path): seal(path) for path in paths}
assert preserved_before == preserved_after
assert all(not path.exists() for path, _ in selected)
record = {"schema": "krds/verified-owned-successful-platform-cache-recovery@1",
          "recorded_utc": datetime.now(timezone.utc).isoformat(), "successful_receipt": binding(receipt_path),
          "owned_target": str(TARGET), "lsof_return_code": lsof.returncode,
          "lsof_complete_stdout": lsof.stdout.decode(), "lsof_complete_stderr": lsof.stderr.decode(),
          "selection": "Only non-executable single-link rlib/rmeta/object files older than the successful receipt",
          "deleted_files": [row for _, row in selected], "file_count": len(selected),
          "deleted_bytes": sum(row["bytes"] for _, row in selected),
          "free_before_bytes": free_before, "free_after_bytes": shutil.disk_usage(ROOT).free,
          "preserved_before": preserved_before, "preserved_after": preserved_after,
          "all_consumed_platform_test_binaries_originals_indices_and_complete_streams_unchanged": True,
          "other_targets_failed_evidence_original_ZIPs_or_sources_deleted": False, "passed": True}
report = OUT / "18-verified-owned-successful-platform-cache-recovery.json"
with report.open("x") as stream:
    stream.write(json.dumps(record, indent=2) + "\n")
print(json.dumps({"receipt": binding(report), "passed": True,
                  "deleted_bytes": record["deleted_bytes"], "free_after_bytes": record["free_after_bytes"]}))
