import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import time

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent
SOURCES = [
    ROOT / "rust/web-common/tooling/native-rs/src/port.rs",
    ROOT / "rust/web-common/tooling/native-rs/cases.jsonl",
    ROOT / "rust/extension/src/icons.rs",
    ROOT / "rust/extension/icons-check/cases.jsonl",
    ROOT / "rust/web-common/tooling/native/Cargo.toml",
    ROOT / "rust/web-common/tooling/native/Cargo.lock",
    OUT / "private/tooling/native-rs/Cargo.toml",
]
SOURCES += sorted((ROOT / "rust/web-common/tooling/native/src").rglob("*.rs"))
SOURCES += [Path(__file__).resolve().parent / "private/tooling/native-rs/src/main.rs"]

def seal(path):
    data = path.read_bytes()
    return {"path": str(path), "bytes": len(data), "sha256": hashlib.sha256(data).hexdigest(), "mode": path.stat().st_mode & 0o777}

def main():
    label, *argv = sys.argv[1:]
    if not label or "/" in label or not argv:
        raise ValueError("command label and argv required")
    before = [seal(path) for path in SOURCES]
    env = os.environ.copy()
    target = OUT / "private-cargo-target"
    overrides = {"RUSTUP_TOOLCHAIN": "1.99.1", "CARGO_TARGET_DIR": str(target), "GIT_OPTIONAL_LOCKS": "0"}
    env.update(overrides)
    description = {"argv": argv, "cwd": str(ROOT), "environment_overrides": overrides}
    start = time.monotonic()
    with (OUT / (label + ".stdout")).open("xb") as stdout, (OUT / (label + ".stderr")).open("xb") as stderr:
        process = subprocess.run(argv, cwd=ROOT, env=env, stdout=stdout, stderr=stderr)
    after = [seal(path) for path in SOURCES]
    receipt = {"schema": "krds/primary-private-diagnostic-command@1", "command": description, "command_sha256": hashlib.sha256(json.dumps(description,sort_keys=True).encode()).hexdigest(), "exit_code": process.returncode, "elapsed_seconds": time.monotonic() - start, "sources_before": before, "sources_after": after, "sources_unchanged": before == after, "streams": {"stdout": seal(OUT/(label+".stdout")), "stderr": seal(OUT/(label+".stderr"))}}
    with (OUT / (label + ".json")).open("x") as output:
        json.dump(receipt,output,indent=2)
        output.write("\n")
    print(json.dumps({key: receipt[key] for key in ["command", "exit_code", "elapsed_seconds", "sources_unchanged", "streams"]},indent=2))
    return process.returncode

if __name__ == "__main__":
    raise SystemExit(main())
