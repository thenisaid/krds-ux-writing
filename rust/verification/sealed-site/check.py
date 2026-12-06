"""Record only explicit, secret-free validation commands and source inputs."""
import argparse
import hashlib
import json
import os
import pathlib
import subprocess
import time

parser = argparse.ArgumentParser()
parser.add_argument("label")
parser.add_argument("command", nargs=argparse.REMAINDER)
args = parser.parse_args()
command = args.command[1:] if args.command[:1] == ["--"] else args.command
root = pathlib.Path(__file__).resolve().parents[3]
out = pathlib.Path(__file__).resolve().parent
stdout_path = out / (args.label + ".stdout")
stderr_path = out / (args.label + ".stderr")
for path in (stdout_path, stderr_path):
    if path.exists():
        raise SystemExit("refusing existing command output: " + str(path))
environment = {
    key: os.environ[key] for key in ("HOME", "PATH", "TMPDIR", "RUSTUP_HOME", "CARGO_HOME")
    if key in os.environ
}
environment.update({
    "LANG": "en_US.UTF-8", "CARGO_NET_OFFLINE": "true", "CARGO_BUILD_JOBS": "2",
    "CARGO_TARGET_DIR": str(root / "rust/build/app-lift-target"),
    "CARGO_TERM_COLOR": "never", "KRDS_ASSET_ROOT": str(root / "rust/dist/final-coercion-internal/site"),
})
started = time.monotonic()
with stdout_path.open("xb") as stdout, stderr_path.open("xb") as stderr:
    result = subprocess.run(command, cwd=root, env=environment, stdout=stdout, stderr=stderr, timeout=1800)
record = {
    "command": command, "cwd": str(root), "environment_keys": sorted(environment),
    "exit_code": result.returncode, "seconds": time.monotonic() - started,
}
for channel, path in (("stdout", stdout_path), ("stderr", stderr_path)):
    data = path.read_bytes()
    record[channel] = {"path": str(path.relative_to(root)), "bytes": len(data), "sha256": hashlib.sha256(data).hexdigest()}
(out / (args.label + ".command.json")).write_text(json.dumps(record, indent=2) + "\n")
print(json.dumps({"label": args.label, "exit_code": result.returncode, "seconds": record["seconds"]}))
raise SystemExit(result.returncode)
