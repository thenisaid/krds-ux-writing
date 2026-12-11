#!/usr/bin/env python3
"""Run a bounded qualification command and preserve complete streams and inputs."""
from datetime import datetime, timezone
from pathlib import Path
import hashlib
import json
import os
import stat
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent
stem, seconds, *command = sys.argv[1:]
assert stem and "/" not in stem and seconds.isdecimal() and command
checkpoint = json.loads((OUT / "00-before-source-and-index-checkpoint.json").read_bytes())
patch = json.loads((OUT / "02-reviewable-source-and-manifest-version.json").read_bytes())


def seal(path):
    raw = path.read_bytes()
    return {"bytes": len(raw), "sha256": hashlib.sha256(raw).hexdigest(),
            "mode": stat.S_IMODE(path.stat().st_mode)}


paths = set(checkpoint["protected_inputs"]) | set(patch["source_files"])
before = {name: seal(ROOT / name) for name in paths}
shared = Path(checkpoint["shared_index"]["path"])
private = ROOT / checkpoint["current_private_index"]["path"]
shared_before, private_before = seal(shared), seal(private)
source_before = seal(Path(__file__))
stdout_path, stderr_path = OUT / (stem + ".stdout"), OUT / (stem + ".stderr")
receipt = OUT / (stem + ".json")
assert not receipt.exists()
started = datetime.now(timezone.utc).isoformat()
with stdout_path.open("xb") as stdout, stderr_path.open("xb") as stderr:
    try:
        result = subprocess.run(command, cwd=ROOT, stdout=stdout, stderr=stderr,
                                timeout=int(seconds), check=False,
                                env={**os.environ, "GIT_OPTIONAL_LOCKS": "0"})
        exit_code, timed_out = result.returncode, False
    except subprocess.TimeoutExpired:
        exit_code, timed_out = None, True
after = {name: seal(ROOT / name) for name in paths}
record = {"schema": "krds/bootstrap-diagnostic-qualification-command@1",
          "command": command, "cwd": str(ROOT), "started_utc": started,
          "finished_utc": datetime.now(timezone.utc).isoformat(),
          "exit_code": exit_code, "timed_out": timed_out,
          "runner_source_before": source_before, "runner_source_after": seal(Path(__file__)),
          "source_inputs_before": before, "source_inputs_after": after,
          "all_source_inputs_unchanged": before == after,
          "shared_index_before": shared_before, "shared_index_after": seal(shared),
          "private_index_before": private_before, "private_index_after": seal(private),
          "stdout": {"path": str(stdout_path.relative_to(ROOT)), **seal(stdout_path)},
          "stderr": {"path": str(stderr_path.relative_to(ROOT)), **seal(stderr_path)}}
record["passed"] = exit_code == 0 and not timed_out and before == after \
    and shared_before == seal(shared) and private_before == seal(private) \
    and record["runner_source_before"] == record["runner_source_after"]
with receipt.open("x") as retained:
    retained.write(json.dumps(record, ensure_ascii=False, indent=2) + "\n")
print(json.dumps({"receipt": {"path": str(receipt.relative_to(ROOT)), **seal(receipt)},
                  "exit_code": exit_code, "timed_out": timed_out, "passed": record["passed"]}))
sys.exit(0 if record["passed"] else 1)
