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
label, expected = sys.argv[1], int(sys.argv[2])
argv = sys.argv[3:]
assert re.fullmatch(r"[0-9]{2}-[a-z0-9-]+", label), label
assert argv
TARGET = ROOT / "rust/pipeline/target"
ENV_OVERRIDES = {
    "GIT_OPTIONAL_LOCKS": "0",
    "RUSTUP_TOOLCHAIN": "1.99.1",
    "CARGO_TARGET_DIR": str(TARGET),
}
ENV = dict(os.environ, **ENV_OVERRIDES)


def digest(raw):
    return hashlib.sha256(raw).hexdigest()


def seal(path):
    assert path.is_file() and not path.is_symlink(), path
    raw = path.read_bytes()
    return {
        "path": str(path.relative_to(ROOT)),
        "bytes": len(raw),
        "sha256": digest(raw),
        "mode": stat.S_IMODE(path.stat().st_mode),
    }


def table():
    names = {row["path"] for row in BEFORE["sources"]}
    for directory in ["rust/pipeline/src", "rust/pipeline/tests"]:
        names.update(str(path.relative_to(ROOT)) for path in (ROOT / directory).rglob("*")
                     if path.is_file())
    for observation in sorted(OUT.glob("primary-source-*.json")):
        primary = json.loads(observation.read_bytes())
        names.update(row["path"] for row in primary["files"])
        names.update(row["path"] for row in primary.get("closure_inputs", []))
    fixture_inputs = json.loads((OUT / "fixture-validator-before.json").read_bytes())
    names.update(row["path"] for row in fixture_inputs["files"])
    for crate in ["app", "server-rs", "generation-core", "http-host", "package", "domain-core"]:
        directory = ROOT / "rust" / crate
        for filename in ["Cargo.toml", "Cargo.lock", "rust-anything.json"]:
            if (directory / filename).is_file():
                names.add(str((directory / filename).relative_to(ROOT)))
        for subdir in ["src", "tests"]:
            for at, dirs, files in os.walk(directory / subdir):
                dirs[:] = [name for name in dirs if name not in ["target", ".git", ".rust-anything", ".tools", "evidence"]]
                names.update(str((Path(at) / name).relative_to(ROOT)) for name in files)
    return [seal(ROOT / name) for name in sorted(names)]


def index():
    path = Path(BEFORE["shared_index"]["absolute_path"])
    return {
        "absolute_path": str(path),
        "bytes": path.stat().st_size,
        "sha256": digest(path.read_bytes()),
    }


def immutable_inputs():
    rows = BEFORE["original_input_seals"] + BEFORE["historical_deliveries"]
    rows += BEFORE["snapshots"] + [BEFORE["report"]]
    return [row["path"] for row in rows if seal(ROOT / row["path"]) != row]


program = shutil.which(argv[0])
assert program, argv[0]
command = {
    "program": program,
    "argv": argv[1:],
    "cwd": str(ROOT),
    "environment_overrides": ENV_OVERRIDES,
    "timeout_seconds": 600,
}
source_before = table()
index_before = index()
assert index_before == BEFORE["shared_index"]
assert not immutable_inputs()
started = datetime.datetime.now(datetime.timezone.utc).isoformat()
clock = time.monotonic()
launch_error = None
exit_code = None
timed_out = False
stdout = OUT / (label + ".stdout")
stderr = OUT / (label + ".stderr")
with stdout.open("xb") as out, stderr.open("xb") as err:
    try:
        completed = subprocess.run(
            [program, *argv[1:]], cwd=ROOT, env=ENV, stdout=out, stderr=err,
            timeout=command["timeout_seconds"], check=False,
        )
        exit_code = completed.returncode
    except subprocess.TimeoutExpired:
        timed_out = True
    except OSError as error:
        launch_error = str(error)
source_after = table()
index_after = index()
changed_immutable = immutable_inputs()
record = {
    "schema": "krds/ba12907-windows-reader-command@1",
    "label": label,
    "command": command,
    "command_sha256": digest(json.dumps(command, sort_keys=True, ensure_ascii=False, separators=(",", ":")).encode()),
    "runner": seal(Path(__file__).resolve()),
    "started_utc": started,
    "duration_seconds": time.monotonic() - clock,
    "exit_code": exit_code,
    "timed_out": timed_out,
    "launch_error": launch_error,
    "expected_exit_for_this_observation": expected,
    "sources_before": source_before,
    "sources_after": source_after,
    "sources_unchanged": source_before == source_after,
    "shared_index_before": index_before,
    "shared_index_after": index_after,
    "shared_index_unchanged": index_before == index_after == BEFORE["shared_index"],
    "changed_immutable_inputs": changed_immutable,
    "stdout": seal(stdout),
    "stderr": seal(stderr),
    "actual_windows_qualification": False,
}
receipt = OUT / (label + ".json")
with receipt.open("xb") as stream:
    stream.write((json.dumps(record, ensure_ascii=False, indent=2) + "\n").encode())
summary = {
    "receipt": seal(receipt),
    "command_sha256": record["command_sha256"],
    "exit_code": exit_code,
    "timed_out": timed_out,
    "sources_unchanged": record["sources_unchanged"],
    "shared_index_unchanged": record["shared_index_unchanged"],
    "changed_immutable_inputs": changed_immutable,
    "test_results": re.findall(r"test result:[^\n]*", stdout.read_text(errors="replace")),
    "stderr_tail": stderr.read_text(errors="replace")[-2000:],
}
print(json.dumps(summary, ensure_ascii=False, indent=2))
sys.exit(0 if exit_code == expected and not timed_out and not launch_error
         and record["sources_unchanged"] and record["shared_index_unchanged"]
         and not changed_immutable else 1)
