#!/usr/bin/env python3
"""Retain a command on the reviewed raw-method source without replacing evidence."""
from datetime import datetime, timezone
from pathlib import Path
import hashlib
import json
import os
import subprocess
import sys
import time

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent
BASELINE = ROOT / "rust/pipeline/evidence/hosted-edf9d3c-native-method-repair-20261209/00-before-functional-source-originals-five-indices-and-first-failures.json"
EXPECTED_SOURCE = {
    "rust/pipeline/src/upstream_platform.rs": "3a6af14dfd7bede4ef07e67207b70785325164b8a435a9290e73b15f78d1707f",
    "rust/server-rs/src/port.rs": "673939524c4bb5534a2e49a71ba27ae20436f79da2d458f23d73dcb2c64d2f99",
    "rust/generation-core/tests/json_records.rs": "acf900349bcddfd21dae30cf746fc44178afad898ab73aaa4ae40f3a04287bca",
    "rust/generation-core/tests/shipped/src/json_records.rs": "acf900349bcddfd21dae30cf746fc44178afad898ab73aaa4ae40f3a04287bca",
}


def identity(path):
    path = Path(path)
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return {"bytes": path.stat().st_size, "sha256": digest.hexdigest(),
            "mode": path.stat().st_mode & 0o777}


def snapshot(paths):
    return {path: identity(ROOT / path) for path in paths}


label, *command = sys.argv[1:]
assert label and command and all(c.isalnum() or c in "-_" for c in label)
for suffix in ("json", "stdout", "stderr"):
    assert not (OUT / f"{label}.{suffix}").exists()
baseline = json.loads(BASELINE.read_text())
protected = baseline["protected_404_before"]
original = baseline["original_178_before"]
indices = {row["path"]: {key: value for key, value in row.items() if key != "path"}
           for row in baseline["five_existing_indices_before"].values()}
paths = dict.fromkeys([*protected, *original, *indices, *EXPECTED_SOURCE,
                      str(BASELINE.relative_to(ROOT)), str(Path(__file__).relative_to(ROOT))])
for crate in ("generation-core", "domain-core", "api-shared-rs", "server-rs", "pipeline", "default-build", "release", "web-product/tooling", "package", "research/platform-runner", "native-support/host-profiles"):
    for suffix in ("Cargo.toml", "Cargo.lock"):
        path = ROOT / "rust" / crate / suffix
        if path.is_file():
            paths[str(path.relative_to(ROOT))] = None
    for subtree in ("src", "tests"):
        for path in (ROOT / "rust" / crate / subtree).rglob("*.rs"):
            paths[str(path.relative_to(ROOT))] = None
before = snapshot(paths)
for path, expected in EXPECTED_SOURCE.items():
    assert before[path]["sha256"] == expected and before[path]["mode"] == 0o644
for group in (protected, original, indices):
    for path, expected in group.items():
        if path not in EXPECTED_SOURCE:
            assert before[path] == expected, path
tool_paths = [subprocess.check_output(["rustup", "which", "--toolchain", "1.99.1", tool],
                                      cwd=ROOT, text=True).strip()
              for tool in ("cargo", "rustc", "rustfmt")]
tools_before = {path: identity(path) for path in tool_paths}
started = datetime.now(timezone.utc).isoformat()
start = time.monotonic()
timed_out = False
with (OUT / f"{label}.stdout").open("xb") as stdout, (OUT / f"{label}.stderr").open("xb") as stderr:
    process = subprocess.Popen(command, cwd=ROOT, stdout=stdout, stderr=stderr)
    try:
        exit_code = process.wait(timeout=1800)
    except subprocess.TimeoutExpired:
        timed_out = True
        process.kill()
        exit_code = process.wait()
after = snapshot(paths)
tools_after = {path: identity(path) for path in tool_paths}
target = ROOT / "rust/build/hosted-edf9d3c-platform-pin-1/target/release/deps"
executables = {str(path.relative_to(ROOT)): identity(path)
               for path in (target.iterdir() if target.is_dir() else ())
               if path.is_file() and path.suffix == "" and os.access(path, os.X_OK)
               and path.name.startswith(("krds_pipeline-",))}
receipt = {
    "schema": "krds/reviewed-platform-pin-source-command@1",
    "published_parent": baseline["parent"], "command": command, "cwd": str(ROOT),
    "started_utc": started, "finished_utc": datetime.now(timezone.utc).isoformat(),
    "elapsed_seconds": time.monotonic() - start, "exit_code": exit_code, "timed_out": timed_out,
    "source_and_protected_inputs_before": before, "source_and_protected_inputs_after": after,
    "all_source_original_178_and_five_indices_unchanged": before == after,
    "pinned_tools_before": tools_before, "pinned_tools_after": tools_after,
    "pinned_tools_unchanged": tools_before == tools_after,
    "existing_or_built_release_test_executables": executables,
    "streams": {suffix: {"path": str((OUT / f"{label}.{suffix}").relative_to(ROOT)),
                         **identity(OUT / f"{label}.{suffix}")} for suffix in ("stdout", "stderr")},
    "historical_24_provider_skips_reclassified_as_executed": False,
    "whole_provider_or_migration_qualification_claimed": False,
    "passed": exit_code == 0 and not timed_out and before == after and tools_before == tools_after,
}
path = OUT / f"{label}.json"
with path.open("x") as stream:
    stream.write(json.dumps(receipt, ensure_ascii=False, indent=2) + "\n")
print(json.dumps({key: receipt[key] for key in ("command", "exit_code", "timed_out", "passed", "elapsed_seconds", "streams")}))
print(json.dumps({"receipt": str(path.relative_to(ROOT)), **identity(path)}))
raise SystemExit(0 if receipt["passed"] else (exit_code or 1))
