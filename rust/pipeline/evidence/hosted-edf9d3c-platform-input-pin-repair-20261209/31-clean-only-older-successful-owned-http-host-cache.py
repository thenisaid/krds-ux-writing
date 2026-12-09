"""Recover only non-executable cache predating a retained successful build."""
from datetime import datetime, timezone
from pathlib import Path
import hashlib
import json
import shutil
import stat
import subprocess

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent
TARGET = ROOT / "rust/http-host/target"
RECEIPT = ROOT / "rust/build/hosted-a7623c0-1/89-locked-current-native-preview-build.json"
BASELINE = ROOT / "rust/pipeline/evidence/hosted-edf9d3c-native-method-repair-20261209/00-before-functional-source-originals-five-indices-and-first-failures.json"


def seal(path):
    info = path.lstat()
    assert stat.S_ISREG(info.st_mode), str(path)
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return {"bytes": info.st_size, "sha256": digest.hexdigest(), "mode": stat.S_IMODE(info.st_mode)}


def binding(path):
    return {"path": str(path), **seal(path)}


receipt = json.loads(RECEIPT.read_bytes())
assert receipt["exit_code"] == 0 and receipt["error"] is None and not receipt["timed_out"]
assert receipt["command"][1] == "CARGO_TARGET_DIR=" + str(TARGET)
assert TARGET.is_dir() and not TARGET.is_symlink() and TARGET.resolve() == TARGET
finished = datetime.fromisoformat(receipt["started_utc"]).timestamp() + receipt["elapsed_seconds"]
lock = TARGET / "release/.cargo-lock"
lsof = subprocess.run(["/usr/sbin/lsof", "-t", str(lock)], capture_output=True)
assert lsof.returncode == 1 and not lsof.stdout and not lsof.stderr
baseline = json.loads(BASELINE.read_bytes())
preserved = {RECEIPT, BASELINE, Path(__file__).resolve()}
for row in receipt["streams"].values():
    path = ROOT / row["path"]
    assert seal(path)["sha256"] == row["sha256"] and seal(path)["bytes"] == row["bytes"]
    preserved.add(path)
for path, expected in baseline["original_178_before"].items():
    path = ROOT / path
    assert seal(path) == expected
    preserved.add(path)
for row in baseline["five_existing_indices_before"].values():
    path = Path(row["path"])
    assert seal(path) == {key: row[key] for key in ("bytes", "sha256", "mode")}
    preserved.add(path)
for path in TARGET.rglob("*"):
    if path.is_file() and not path.is_symlink() and (path.stat().st_mode & 0o111 or path.suffix in (".so", ".dylib", ".dll", ".exe")):
        preserved.add(path)
for directory in ("hosted-edf9d3c-native-method-repair-20261209", "hosted-edf9d3c-platform-input-pin-repair-20261209"):
    for path in (ROOT / "rust/pipeline/evidence" / directory).iterdir():
        if path.is_file() and path.suffix in (".json", ".stdout", ".stderr", ".asset"):
            preserved.add(path)
for name in ("rust/build/primary-final-native/release/krds-tools", "rust/build/primary-final-native/release/krds-lint",
             "rust/pipeline/evidence/hosted-edf9d3c-corrected-native-method-qualification-20261209/actual-corrected-native-method-probe-bin.asset"):
    preserved.add(ROOT / name)
before = {str(path): seal(path) for path in preserved}
selected = []
for path in (TARGET / "release").rglob("*"):
    if not path.is_file() or path.is_symlink() or path.suffix not in (".rlib", ".rmeta", ".o"):
        continue
    info = path.stat()
    if info.st_mtime > finished or info.st_nlink != 1 or info.st_mode & 0o111:
        continue
    assert path not in preserved
    assert not any(parent.is_symlink() for parent in path.parents if parent != ROOT)
    selected.append((path, binding(path)))
assert selected
free_before = shutil.disk_usage(ROOT).free
for path, row in selected:
    assert seal(path) == {key: row[key] for key in ("bytes", "sha256", "mode")}
    path.unlink()
after = {str(path): seal(path) for path in preserved}
assert before == after
report = {"schema": "krds/older-successful-owned-http-host-cache-recovery@1",
          "recorded_utc": datetime.now(timezone.utc).isoformat(), "successful_receipt": binding(RECEIPT),
          "successful_receipt_final_time": finished, "owned_target": str(TARGET),
          "lsof_exit": lsof.returncode, "lsof_stdout": lsof.stdout.decode(), "lsof_stderr": lsof.stderr.decode(),
          "selection": "Only non-executable, single-link rlib/rmeta/object cache older than successful build 89",
          "removed_files": [row for _, row in selected], "removed_count": len(selected),
          "removed_bytes": sum(row["bytes"] for _, row in selected), "free_before_bytes": free_before,
          "free_after_bytes": shutil.disk_usage(ROOT).free, "preserved_before": before, "preserved_after": after,
          "all_preserved_source_receipt_stream_ZIP_original_index_and_executable_bytes_and_modes_unchanged": True,
          "other_workspaces_or_failed_cache_modified": False, "passed": True}
destination = OUT / "32-verified-older-successful-owned-http-host-cache-recovery.json"
with destination.open("x") as stream:
    stream.write(json.dumps(report, ensure_ascii=False, indent=2) + "\n")
print(json.dumps({"receipt": binding(destination), "removed_count": len(selected),
                  "removed_bytes": report["removed_bytes"], "free_after_bytes": report["free_after_bytes"], "passed": True}))
