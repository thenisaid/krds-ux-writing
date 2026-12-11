from pathlib import Path
import datetime
import hashlib
import json
import os
import re
import shutil
import stat
import subprocess
import sys
import time

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent
BEFORE = json.loads((OUT / "before.json").read_bytes())
label, expected, argv = sys.argv[1], int(sys.argv[2]), sys.argv[3:]
assert re.fullmatch(r"[0-9]{2}-[a-z0-9-]+", label) and argv
ENV_OVERRIDES = {"GIT_OPTIONAL_LOCKS": "0", "RUSTUP_TOOLCHAIN": "1.99.1",
                 "CARGO_TARGET_DIR": str(ROOT / "rust/pipeline/target")}


def digest(raw):
    return hashlib.sha256(raw).hexdigest()


def seal(path):
    assert path.is_file() and not path.is_symlink(), path
    raw = path.read_bytes()
    return {"path": str(path.relative_to(ROOT)), "bytes": len(raw),
            "sha256": digest(raw), "mode": stat.S_IMODE(path.stat().st_mode)}


def sources():
    names = {row["path"] for row in BEFORE["source_inputs_before"]}
    for crate in ["app", "domain-core", "generation-core", "http-host", "server-rs", "package", "pipeline"]:
        directory = ROOT / "rust" / crate
        for name in ["Cargo.toml", "Cargo.lock", "rust-anything.json"]:
            if (directory / name).is_file():
                names.add(str((directory / name).relative_to(ROOT)))
        for subdir in ["src", "tests"]:
            for at, dirs, files in os.walk(directory / subdir):
                dirs[:] = [name for name in dirs if name not in ["target", "evidence", ".git", ".tools", ".rust-anything"]]
                names.update(str((Path(at) / name).relative_to(ROOT)) for name in files)
    return [seal(ROOT / name) for name in sorted(names)]


def immutable():
    rows = BEFORE["original_input_seals"] + BEFORE["canonical_locks"]
    rows += BEFORE["historical_source_ready_observations"]
    rows += [row["snapshot"] for row in BEFORE["first_windows_command_streams"]]
    rows += [BEFORE["published_owned_source"]["snapshot"]]
    return [row["path"] for row in rows if seal(ROOT / row["path"]) != row]


def index():
    path = Path(BEFORE["shared_index"]["absolute_path"])
    return {"absolute_path": str(path), "bytes": path.stat().st_size, "sha256": digest(path.read_bytes())}


assert subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT,
                               env=dict(os.environ, GIT_OPTIONAL_LOCKS="0"), text=True).strip() == BEFORE["parent"]
program = shutil.which(argv[0])
assert program
command = {"program": program, "argv": argv[1:], "cwd": str(ROOT),
           "environment_overrides": ENV_OVERRIDES, "timeout_seconds": 600}
source_before, index_before = sources(), index()
assert not immutable() and index_before == BEFORE["shared_index"]
clock = time.monotonic()
exit_code, error, timed_out = None, None, False
stdout, stderr = OUT / (label + ".stdout"), OUT / (label + ".stderr")
started = datetime.datetime.now(datetime.timezone.utc).isoformat()
with stdout.open("xb") as out, stderr.open("xb") as err:
    try:
        result = subprocess.run([program, *argv[1:]], cwd=ROOT, env=dict(os.environ, **ENV_OVERRIDES),
                                stdout=out, stderr=err, timeout=600, check=False)
        exit_code = result.returncode
    except subprocess.TimeoutExpired:
        timed_out = True
    except OSError as failure:
        error = str(failure)
source_after, index_after = sources(), index()
changed_immutable = immutable()
record = {"schema": "krds/a762-fixture-path-command@1", "label": label,
          "command": command, "command_sha256": digest(json.dumps(command, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode()),
          "runner": seal(Path(__file__).resolve()), "started_utc": started,
          "elapsed_seconds": time.monotonic() - clock, "exit_code": exit_code,
          "error": error, "timed_out": timed_out,
          "sources_before": source_before, "sources_after": source_after,
          "sources_unchanged": source_before == source_after,
          "shared_index_before": index_before, "shared_index_after": index_after,
          "shared_index_unchanged": index_before == index_after == BEFORE["shared_index"],
          "changed_immutable_inputs": changed_immutable, "stdout": seal(stdout), "stderr": seal(stderr),
          "actual_windows_qualification": False}
receipt = OUT / (label + ".json")
with receipt.open("xb") as stream:
    stream.write((json.dumps(record, ensure_ascii=False, indent=2) + "\n").encode())
print(json.dumps({"receipt": seal(receipt), "command_sha256": record["command_sha256"],
                  "exit_code": exit_code, "timed_out": timed_out,
                  "sources_unchanged": record["sources_unchanged"],
                  "shared_index_unchanged": record["shared_index_unchanged"],
                  "changed_immutable_inputs": changed_immutable,
                  "test_results": re.findall(r"test result:[^\n]*", stdout.read_text(errors="replace")),
                  "stderr_tail": stderr.read_text(errors="replace")[-1800:]}, indent=2))
sys.exit(0 if exit_code == expected and not timed_out and error is None and record["sources_unchanged"]
         and record["shared_index_unchanged"] and not changed_immutable else 1)
