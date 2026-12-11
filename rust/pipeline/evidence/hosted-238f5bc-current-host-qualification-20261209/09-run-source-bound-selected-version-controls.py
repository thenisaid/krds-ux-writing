"""Bind the new test source and real Node executable to its retained invocation."""
from datetime import datetime, timezone
from pathlib import Path
import hashlib
import json
import os
import shutil
import stat
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent
REPORT = OUT / "10-source-bound-selected-version-and-manifest-tamper-controls.json"
TEST = "rust/research/platform-runner/tests/bootstrap-input-version.test.mjs"
MODULE = "rust/research/platform-runner/upstream-runtime-fixtures.mjs"
MANIFEST = "rust/default-build/bootstrap/bootstrap-manifest.json"
NEW = "7e727f17249d73fd018ef4e790844951816f0e751ef371d76813f0dc6297dec0"
OLD = "3e7bc92314724778c9587aa209d8beaf9d5aacb7d9994ec7fe547d707324beae"
before_source = (OUT / "06-before-reference-repair/upstream-runtime-fixtures-before.mjs.asset").read_bytes()
assert before_source.count(OLD.encode()) == 1
assert (ROOT / MODULE).read_bytes() == before_source.replace(OLD.encode(), NEW.encode())
assert hashlib.sha256((ROOT / MANIFEST).read_bytes()).hexdigest() == NEW
manifest = json.loads((ROOT / MANIFEST).read_bytes())
paths = set(manifest["inputs"]) | {manifest["binary"]["path"], TEST, MODULE, MANIFEST,
    ".github/workflows/rust-validation.yml", "rust/pipeline/src/bootstrap.rs",
    "rust/research/platform-runner/runtime-fixtures.mjs",
    "rust/upstream-reference/fd64901/source-manifest.json", "tools/local-server.js"}
node = Path(shutil.which("node")).resolve(strict=True)
paths.add(str(node))
paths.add(str(Path(__file__)))


def binding(path):
    path = Path(path)
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for raw in iter(lambda: stream.read(1048576), b""):
            digest.update(raw)
    return {"path": str(path), "bytes": path.stat().st_size, "sha256": digest.hexdigest(),
            "mode": stat.S_IMODE(path.stat().st_mode)}


def snapshot():
    return {name: binding(ROOT / name) for name in sorted(paths)}


assert not REPORT.exists()
before = snapshot()
assert before[TEST]["sha256"] == "f531d91036b553bd2e2a1ca61b695d84d51f2e47184b08e727b1ce1b9d734025"
stdout_path, stderr_path = OUT / "10-selected-version-controls.stdout", OUT / "10-selected-version-controls.stderr"
command = [str(node), "--test", TEST]
started = datetime.now(timezone.utc).isoformat()
with stdout_path.open("xb") as stdout, stderr_path.open("xb") as stderr:
    result = subprocess.run(command, cwd=ROOT, stdout=stdout, stderr=stderr,
                            timeout=180, check=False, env={**os.environ, "GIT_OPTIONAL_LOCKS": "0"})
after = snapshot()
raw = stdout_path.read_bytes()
assert b"# tests 3\n" in raw and b"# pass 3\n" in raw and b"# fail 0\n" in raw and b"# skipped 0\n" in raw
record = {"schema": "krds/source-bound-reviewed-bootstrap-selection-controls@1",
          "started_utc": started, "finished_utc": datetime.now(timezone.utc).isoformat(),
          "command": command, "cwd": str(ROOT), "exit_code": result.returncode, "timed_out": False,
          "source_and_Node_before": before, "source_and_Node_after": after,
          "all_declared_inputs_unchanged": before == after,
          "stdout": binding(stdout_path), "stderr": binding(stderr_path),
          "exact_source_edit_is_only_the_preapproved_fixed_manifest_selection": True,
          "selected_manifest_sha256": NEW,
          "three_controls_passed_without_skip": result.returncode == 0,
          "actual_Linux_ELF_or_provider_or_preview_execution_claimed": False,
          "passed": result.returncode == 0 and before == after}
REPORT.open("x").write(json.dumps(record, ensure_ascii=False, indent=2) + "\n")
print(json.dumps({"receipt": binding(REPORT), "passed": record["passed"], "controls": 3}))
sys.exit(0 if record["passed"] else 1)
