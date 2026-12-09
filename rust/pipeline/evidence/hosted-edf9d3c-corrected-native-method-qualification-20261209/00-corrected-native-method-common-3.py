"""Custody helpers restricted to this new corrected-source review directory."""
import datetime
import hashlib
import json
import os
from pathlib import Path
import subprocess

OUT = Path(__file__).resolve().parent
ROOT = OUT.parents[3]
OLD = ROOT / "rust/pipeline/evidence/hosted-238f5bc-native-method-counterpart-20261209"
OLD_HOST = ROOT / "rust/pipeline/evidence/hosted-238f5bc-provider-host-construction-controls-20261209"
PRIMARY = ROOT / "rust/pipeline/evidence/hosted-edf9d3c-native-method-repair-20261209"
HEAD = "edf9d3cbad2c2b4ff037597f7167af57dcf364ff"
PORT_SHA256 = "673939524c4bb5534a2e49a71ba27ae20436f79da2d458f23d73dcb2c64d2f99"
TEST_SHA256 = "acf900349bcddfd21dae30cf746fc44178afad898ab73aaa4ae40f3a04287bca"
TASK = "task_e9aa3a42c051"
DISPATCH = "ctx_a433f30e1e92"
PRIVATE = OUT / "probe"
FROZEN = OUT / "frozen-source"
TARGET = OUT / "native-target-1"
RUST_TOOLCHAIN = Path("/Users/7457948/.rustup/toolchains/1.99.1-aarch64-apple-darwin")
CARGO = RUST_TOOLCHAIN / "bin/cargo"
RUSTC = RUST_TOOLCHAIN / "bin/rustc"
RUSTDOC = RUST_TOOLCHAIN / "bin/rustdoc"
MINIMUM_FREE_BEFORE_BUILD = 1024 * 1024 * 1024

def utc():
    return datetime.datetime.now(datetime.timezone.utc).isoformat()

def load(path):
    return json.loads(Path(path).read_bytes())

def absolute(path):
    path = Path(path)
    return path if path.is_absolute() else ROOT / path

def seal(path):
    path = absolute(path)
    before = path.stat()
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        while chunk := stream.read(1024 * 1024):
            digest.update(chunk)
    after = path.stat()
    assert (before.st_size, before.st_mtime_ns, before.st_mode) == (after.st_size, after.st_mtime_ns, after.st_mode), str(path)
    relative = str(path.relative_to(ROOT)) if path.is_relative_to(ROOT) else str(path)
    return {"path": relative, "bytes": after.st_size, "sha256": digest.hexdigest(), "mode": after.st_mode & 0o7777}

def equal(first, second):
    return all(first[key] == second[key] for key in ("bytes", "sha256", "mode"))

def checked(path, expected):
    actual = seal(path)
    assert equal(actual, expected), {"actual": actual, "expected": expected}
    return actual

def preserve(rows):
    return {name: checked(row.get("path", name), row) for name, row in rows.items()}

def emit(path, raw, mode=0o644):
    path = absolute(path)
    assert path.is_relative_to(OUT), str(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("xb") as stream:
        stream.write(raw)
    path.chmod(mode)
    return seal(path)

def dump(name, payload):
    return emit(OUT / name, (json.dumps(payload, indent=2, ensure_ascii=True) + "\n").encode())

def snapshot(path, destination, expected=None):
    path = absolute(path)
    before = checked(path, expected) if expected is not None else seal(path)
    body = path.read_bytes()
    copy = emit(destination, body, before["mode"])
    after = checked(path, before)
    assert equal(copy, before)
    return {"source_before": before, "source_after": after, "immutable_copy": copy}

def command(label, argv, kind="read_only_audit", overrides=None, exact_environment=None, stdin=None, timeout=60):
    additions = {"GIT_OPTIONAL_LOCKS": "0", "GIT_NO_LAZY_FETCH": "1", "PYTHONDONTWRITEBYTECODE": "1"}
    if overrides:
        additions.update(overrides)
    environment = dict(os.environ, **additions) if exact_environment is None else dict(exact_environment)
    started = utc()
    timed_out = False
    try:
        result = subprocess.run(argv, cwd=ROOT, env=environment, input=stdin, capture_output=True, timeout=timeout)
        stdout, stderr, exit_code = result.stdout, result.stderr, result.returncode
    except subprocess.TimeoutExpired as error:
        stdout, stderr, exit_code, timed_out = error.stdout or b"", error.stderr or b"", None, True
    stdout_seal = emit(OUT / "commands" / (label + ".stdout"), stdout)
    stderr_seal = emit(OUT / "commands" / (label + ".stderr"), stderr)
    stdin_seal = emit(OUT / "commands" / (label + ".stdin"), stdin) if stdin is not None else None
    receipt = dump("commands/" + label + ".json", {"argv": argv, "cwd": str(ROOT), "kind": kind,
        "started_utc": started, "finished_utc": utc(), "environment_overrides": additions,
        "exact_environment": exact_environment, "stdin": stdin_seal,
        "exit_code": exit_code, "timeout": timed_out, "stdout": stdout_seal, "stderr": stderr_seal})
    return {"receipt": receipt, "exit_code": exit_code, "timeout": timed_out,
        "stdout": stdout_seal, "stderr": stderr_seal}, stdout

class Verifier:
    """Only reuse a hash while exact file metadata is unchanged in this audit."""
    def __init__(self):
        self.observed = {}

    def identity(self, path):
        path = absolute(path)
        info = path.stat()
        signature = (info.st_size, info.st_mtime_ns, info.st_mode)
        old = self.observed.get(str(path))
        if old is None or old[0] != signature:
            value = seal(path)
            after = path.stat()
            assert signature == (after.st_size, after.st_mtime_ns, after.st_mode)
            self.observed[str(path)] = (signature, value)
        return self.observed[str(path)][1]

    def check(self, path, expected):
        actual = self.identity(path)
        assert equal(actual, expected), {"actual": actual, "expected": expected}
        return actual

    def rows(self, rows):
        return {name: self.check(row.get("path", name), row) for name, row in rows.items()}

    def finish(self):
        for path, (signature, _) in self.observed.items():
            info = Path(path).stat()
            assert signature == (info.st_size, info.st_mtime_ns, info.st_mode), path

def compiler_environment():
    return {"RUSTC": str(RUSTC), "RUSTDOC": str(RUSTDOC), "RUSTUP_TOOLCHAIN": "1.99.1",
        "CARGO_NET_OFFLINE": "true", "CARGO_TERM_COLOR": "never", "CARGO_INCREMENTAL": "0",
        "CARGO_BUILD_JOBS": "2", "CARGO_TARGET_DIR": str(TARGET), "RUSTFLAGS": "", "CARGO_ENCODED_RUSTFLAGS": ""}

PIPELINE_PATH = "rust/pipeline/src/upstream_platform.rs"

def current_preservation(baseline, verifier=None):
    """Keep the frozen pipeline source distinct from its authorized live epoch."""
    verifier = Verifier() if verifier is None else verifier
    rows = baseline["all_407_current_expected_source_rows_before"]
    other = {path: verifier.check(path, expected) for path, expected in rows.items() if path != PIPELINE_PATH}
    assert len(other) == 406
    snapshot_row = baseline["private_pipeline_source_before_primary_guard_edit"]["immutable_copy"]
    frozen = verifier.check(snapshot_row["path"], snapshot_row)
    assert equal(frozen, rows[PIPELINE_PATH])
    live = seal(PIPELINE_PATH)
    same = equal(live, rows[PIPELINE_PATH])
    candidate = baseline["separate_primary_pipeline_pin_candidate"]["immutable_copy"]
    verifier.check(candidate["path"], candidate)
    matches_candidate = equal(live, candidate)
    assert same or matches_candidate, {"unbound_live_pipeline_epoch": live, "expected_original": rows[PIPELINE_PATH], "expected_primary_candidate": candidate}
    return {"all_406_other_current_rows_exact": other,
        "frozen_original_pipeline_guard_source_exact": frozen,
        "original_pipeline_live_source_before": rows[PIPELINE_PATH],
        "actual_live_pipeline_source_observed": live,
        "live_pipeline_byte_equality_to_original_freeze": same,
        "one_authorized_primary_pipeline_epoch_transition_observed": not same,
        "live_pipeline_equals_exact_separately_authorized_candidate": matches_candidate,
        "authorized_pipeline_candidate_identity": candidate,
        "later_live_pipeline_epoch_not_consumed_or_qualified_by_method_probe": True,
        "all_407_frozen_rows_preserved_with_pipeline_version_separate": True}


