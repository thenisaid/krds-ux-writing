#!/usr/bin/env python3
"""Local byte-argv comparisons; only the audit's empty fixtures are writable."""
import base64
import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import sys
sys.dont_write_bytecode = True
from audit import OUT, ROOT, consume, now, save

observations = []


def run(label, command, cwd=ROOT):
    completed = subprocess.run(command, cwd=cwd, input=b"", capture_output=True, timeout=20)
    observations.append({
        "label": label,
        "argv": [os.fsdecode(arg) if b"\xff" not in os.fsencode(arg) else "<raw byte FF>" for arg in command],
        "exit": completed.returncode,
        "stdout_bytes": len(completed.stdout),
        "stdout_sha256": hashlib.sha256(completed.stdout).hexdigest(),
        "stderr_base64": base64.b64encode(completed.stderr).decode(),
        "stderr_display": completed.stderr.decode(errors="backslashreplace"),
    })


node = shutil.which("node")
consume(node, "argv-reference-node-executable", snapshot=False)
for path in ["bin/krds-lint", "krds-lint.js", "jargon-dictionary.json", "scripts/extract-jargon.js", "principles.md", "jargon-dictionary.js", "rust/tools/src/main.rs", "rust/native-support/src/main.rs", "rust/cli/src/main.rs"]:
    consume(path, "argv-reference-or-native-source", snapshot=False)
for path in ["rust/tools/target/release/krds-tools", "rust/native-support/target/release/krds-native-support", "rust/cli/target/release/krds-lint"]:
    consume(path, "argv-native-executable", snapshot=False)

run("original Node CLI help with invalid trailing byte", [os.fsencode(node), b"bin/krds-lint", b"--help", b"\xff"])
run("Rust CLI help with invalid trailing byte", [os.fsencode(ROOT/"rust/cli/target/release/krds-lint"), b"--help", b"\xff"])
run("original Node extractor dry-run with invalid ignored argument", [os.fsencode(node), b"scripts/extract-jargon.js", b"--dry-run", b"\xff"])
run("Rust maintenance dispatcher extractor with invalid ignored argument", [os.fsencode(ROOT/"rust/tools/target/release/krds-tools"), b"extract-jargon", b"--dry-run", b"\xff"])

source, entry = consume("scripts/switch-ai-mode.sh", "argv-original-shell-source")
fixture = OUT/"argv-fixtures"
original = fixture/"original"
native = fixture/"native"
for root in [original, native]:
    root.mkdir(parents=True, exist_ok=True)
    if (root/".env").exists():
        raise RuntimeError("Probe is single-use: a prior fixture env exists; preserve it")
(original/"scripts").mkdir()
(original/"scripts/switch-ai-mode.sh").write_bytes(source)
consume(original/"scripts/switch-ai-mode.sh", "byte-identical-owned-shell-fixture")
consume("/bin/bash", "argv-reference-shell-executable", snapshot=False)
run("original Bash invalid-byte mode", [b"/bin/bash", os.fsencode(original/"scripts/switch-ai-mode.sh"), b"\xff"], original)
observations[-1]["env_created"] = (original/".env").exists()
observations[-1]["env_bytes"] = (original/".env").stat().st_size if (original/".env").exists() else None
run("Rust native-support invalid-byte mode", [os.fsencode(ROOT/"rust/native-support/target/release/krds-native-support"), b"--root", os.fsencode(native), b"switch-ai-mode", b"\xff"], native)
observations[-1]["env_created"] = (native/".env").exists()
save("argv-observations.json", {"checked_at": now(), "reference_script_sha256": entry["sha256"], "fixture_values": "only absent/empty audit-owned env files", "observations": observations})
for row in observations:
    print(row["label"], "exit=", row["exit"], "stdout_bytes=", row["stdout_bytes"], "env_created=", row.get("env_created", "not applicable"))
