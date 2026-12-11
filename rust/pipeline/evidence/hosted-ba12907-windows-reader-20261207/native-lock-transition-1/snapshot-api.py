from pathlib import Path
import datetime
import hashlib
import json
import stat
import subprocess

ROOT = Path(__file__).resolve().parents[5]
OUT = Path(__file__).resolve().parent
NAMES = [
    "rust/pipeline/src/lift_fixture_custody.rs",
    "rust/pipeline/src/app.rs",
    "rust/pipeline/src/bootstrap.rs",
    "rust/pipeline/src/lib.rs",
    "rust/pipeline/tests/lift_module_custody.rs",
]


def seal(path):
    raw = path.read_bytes()
    assert path.is_file() and not path.is_symlink(), path
    return {"path": str(path.relative_to(ROOT)), "bytes": len(raw),
            "sha256": hashlib.sha256(raw).hexdigest(),
            "mode": stat.S_IMODE(path.stat().st_mode)}


rows = []
for name in NAMES:
    source = ROOT / name
    dest = OUT / ("unformatted-" + name.replace("/", "-") + ".asset")
    raw = source.read_bytes()
    with dest.open("xb") as stream:
        stream.write(raw)
    dest.chmod(stat.S_IMODE(source.stat().st_mode))
    assert dest.read_bytes() == raw
    rows.append({"source": seal(source), "snapshot": seal(dest)})
index_path = Path(subprocess.check_output(
    ["git", "rev-parse", "--git-path", "index"], cwd=ROOT, text=True).strip())
index = {"absolute_path": str(index_path), "bytes": index_path.stat().st_size,
         "sha256": hashlib.sha256(index_path.read_bytes()).hexdigest()}
head = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip()
assert head == "ba129077b9572ee94983487795f2b9e54a6b5ff1"
record = {"schema": "krds/native-fixture-lock-api-before-format@1", "parent": head,
          "recorded_utc": datetime.datetime.now(datetime.timezone.utc).isoformat(),
          "files": rows, "shared_index": index,
          "scope": "unformatted two-lock validator and minimal call sites before API delivery",
          "actual_windows_qualification": False, "actual_lift_qualification": False}
receipt = OUT / "unformatted-api-source-1.json"
with receipt.open("xb") as stream:
    stream.write((json.dumps(record, ensure_ascii=False, indent=2) + "\n").encode())
print(json.dumps({"receipt": seal(receipt), "files": rows, "shared_index": index}, indent=2))
