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
import tomllib

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent
BEFORE = json.loads((OUT / "before.json").read_bytes())
READY = json.loads((OUT / "07-fixture-format-source-ready.json").read_bytes())
PRIMARY = ROOT / "rust/pipeline/evidence/hosted-a7623c0-primary-20261208"
ENV_OVERRIDES = {"GIT_OPTIONAL_LOCKS": "0", "RUSTUP_TOOLCHAIN": "1.99.1",
                 "CARGO_TARGET_DIR": str(ROOT / "rust/pipeline/target")}


def digest(raw):
    return hashlib.sha256(raw).hexdigest()


def seal(path):
    assert path.is_file() and not path.is_symlink(), path
    raw = path.read_bytes()
    return {"path": str(path.relative_to(ROOT)), "bytes": len(raw),
            "sha256": digest(raw), "mode": stat.S_IMODE(path.stat().st_mode)}


def save(name, raw):
    path = OUT / name
    with path.open("xb") as stream:
        stream.write(raw)
    return seal(path)


def source_closure():
    seen = set()

    def visit(manifest):
        manifest = manifest.resolve()
        assert manifest.is_relative_to(ROOT), manifest
        if manifest in seen:
            return
        seen.add(manifest)
        data = tomllib.loads(manifest.read_text())
        tables = [data.get(key, {}) for key in ("dependencies", "dev-dependencies", "build-dependencies")]
        for target in data.get("target", {}).values():
            tables.extend(target.get(key, {}) for key in ("dependencies", "dev-dependencies", "build-dependencies"))
        for table in tables:
            for value in table.values():
                if isinstance(value, dict) and "path" in value:
                    visit(manifest.parent / value["path"] / "Cargo.toml")

    visit(ROOT / "rust/pipeline/Cargo.toml")
    return sorted(seen)


def sources():
    names = {row["path"] for row in BEFORE["source_inputs_before"]}
    directories = {manifest.parent for manifest in source_closure()}
    directories.update(ROOT / "rust" / name for name in ("app", "generation-core", "http-host", "server-rs"))
    for directory in directories:
        for name in ("Cargo.toml", "Cargo.lock", "rust-anything.json", "build.rs"):
            path = directory / name
            if path.is_file():
                names.add(str(path.relative_to(ROOT)))
        for child in ("src", "tests", "examples", "benches"):
            for at, dirs, files in os.walk(directory / child):
                dirs[:] = [name for name in dirs if name not in ("target", "evidence", ".git", ".tools", ".rust-anything")]
                names.update(str((Path(at) / name).relative_to(ROOT)) for name in files)
    return [seal(ROOT / name) for name in sorted(names)]


def index():
    path = Path(BEFORE["shared_index"]["absolute_path"])
    return {"absolute_path": str(path), "bytes": path.stat().st_size,
            "sha256": digest(path.read_bytes())}


def immutable():
    rows = BEFORE["original_input_seals"] + BEFORE["canonical_locks"]
    rows += BEFORE["historical_source_ready_observations"]
    rows += [row["snapshot"] for row in BEFORE["first_windows_command_streams"]]
    rows += [BEFORE["published_owned_source"]["snapshot"], READY["source_snapshot"], READY["patch"]]
    bootstrap = json.loads((PRIMARY / "bootstrap-readonly-source-1.json").read_bytes())
    rows += bootstrap["rows"]
    return [row["path"] for row in rows if seal(ROOT / row["path"]) != row]


def ready_sources():
    platform_path = PRIMARY / "platform-assembly-source-ready-1.json"
    assert digest(platform_path.read_bytes()) == "f41e77b2a626b5c88c0079a33f73ef04c1dad21148cb0201c46922aaa063cc8d"
    platform = json.loads(platform_path.read_bytes())
    expected = [READY["current_source"], BEFORE["primary_current_model"], platform["source"]]
    assert all(seal(ROOT / row["path"]) == row for row in expected)
    return expected


assert subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT,
                               env=dict(os.environ, GIT_OPTIONAL_LOCKS="0"), text=True).strip() == BEFORE["parent"]
if sys.argv[1] == "preflight":
    assert not immutable() and index() == BEFORE["shared_index"]
    expected = ready_sources()
    disk = subprocess.check_output(["df", "-h", "."], cwd=ROOT)
    processes = subprocess.check_output(["ps", "-axo", "pid,ppid,etime,comm"], text=True)
    pattern = re.compile(r"(?:^|/)(?:cargo|rustc|rustfmt|clippy-driver|clang(?:\+\+)?|ld|zig)$")
    active = [line for line in processes.splitlines()[1:] if pattern.search(line.split(None, 3)[-1])]
    assert not active, active
    binary = ROOT / "rust/pipeline/target/release/krds-pipeline"
    binary_before = {"original": seal(binary), "snapshot": save("cli-before-final-build-2.asset", binary.read_bytes())}
    (ROOT / binary_before["snapshot"]["path"]).chmod(stat.S_IMODE(binary.stat().st_mode))
    binary_before["snapshot"] = seal(ROOT / binary_before["snapshot"]["path"])
    primary_rows = []
    for name in ("platform-assembly-source-ready-1.json", "native-metadata-model-source-review-1.json", "bootstrap-readonly-source-1.json"):
        path = PRIMARY / name
        primary_rows.append({"original": seal(path), "snapshot": save("combined-2-" + name + ".asset", path.read_bytes())})
    record = {"schema": "krds/a762-combined-source-preflight@1", "parent": BEFORE["parent"],
              "recorded_utc": datetime.datetime.now(datetime.timezone.utc).isoformat(),
              "source_table": sources(), "local_path_dependency_manifests": [seal(path) for path in source_closure()],
              "required_current_sources": expected, "primary_readiness": primary_rows,
              "disk": save("combined-disk-before-2.stdout", disk), "active_compilers": active,
              "available_bytes": shutil.disk_usage(ROOT).free,
              "target_directory": ENV_OVERRIDES["CARGO_TARGET_DIR"], "existing_target_reused": True,
              "cli_before": binary_before, "shared_index": index(), "immutable_inputs_unchanged": True,
              "bootstrap_rebuilt": False, "actual_windows_qualification": False}
    identity = save("combined-source-preflight-2.json", (json.dumps(record, ensure_ascii=False, indent=2) + "\n").encode())
    print(json.dumps({"receipt": identity, "source_count": len(record["source_table"]),
                      "local_dependency_count": len(record["local_path_dependency_manifests"]),
                      "available_bytes": record["available_bytes"], "active_compilers": active,
                      "cli_before": binary_before["original"]}, indent=2))
    sys.exit(0)

label, argv = sys.argv[1], sys.argv[2:]
assert re.fullmatch(r"[0-9]{2}-[a-z0-9-]+", label) and argv
baseline = json.loads((OUT / "combined-source-preflight-2.json").read_bytes())
expected = ready_sources()
source_before, index_before = sources(), index()
assert source_before == baseline["source_table"], "current source differs from the combined ready baseline"
assert not immutable() and index_before == BEFORE["shared_index"]
program = shutil.which(argv[0])
assert program
command = {"program": program, "argv": argv[1:], "cwd": str(ROOT),
           "environment_overrides": ENV_OVERRIDES, "timeout_seconds": 600}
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
record = {"schema": "krds/a762-combined-source-command@1", "parent": BEFORE["parent"], "label": label,
          "command": command, "command_sha256": digest(json.dumps(command, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode()),
          "runner": seal(Path(__file__).resolve()), "combined_baseline": seal(OUT / "combined-source-preflight-2.json"),
          "started_utc": started, "elapsed_seconds": time.monotonic() - clock, "exit_code": exit_code,
          "error": error, "timed_out": timed_out,
          "sources_before": source_before, "sources_after": source_after,
          "sources_unchanged": source_before == source_after,
          "required_current_sources": expected,
          "shared_index_before": index_before, "shared_index_after": index_after,
          "shared_index_unchanged": index_before == index_after == BEFORE["shared_index"],
          "changed_immutable_inputs": changed_immutable, "stdout": seal(stdout), "stderr": seal(stderr),
          "actual_windows_qualification": False, "bootstrap_rebuilt": False}
receipt = save(label + ".json", (json.dumps(record, ensure_ascii=False, indent=2) + "\n").encode())
print(json.dumps({"receipt": receipt, "command_sha256": record["command_sha256"],
                  "exit_code": exit_code, "timed_out": timed_out,
                  "sources_unchanged": record["sources_unchanged"],
                  "shared_index_unchanged": record["shared_index_unchanged"],
                  "changed_immutable_inputs": changed_immutable,
                  "test_results": re.findall(r"test result:[^\n]*", stdout.read_text(errors="replace")),
                  "stderr_tail": stderr.read_text(errors="replace")[-1600:]}, indent=2))
sys.exit(0 if exit_code == 0 and not timed_out and error is None and record["sources_unchanged"]
         and record["shared_index_unchanged"] and not changed_immutable else 1)
