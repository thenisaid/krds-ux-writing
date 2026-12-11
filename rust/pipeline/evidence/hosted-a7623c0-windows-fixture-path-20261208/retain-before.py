from pathlib import Path
import datetime
import hashlib
import json
import os
import re
import stat
import subprocess

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent
BASE = "a7623c083f70c942c5574b1f55a88e2fff6357ff"
ENV = dict(os.environ, GIT_OPTIONAL_LOCKS="0")


def digest(raw):
    return hashlib.sha256(raw).hexdigest()


def seal(path):
    assert path.is_file() and not path.is_symlink(), path
    raw = path.read_bytes()
    return {"path": str(path.relative_to(ROOT)), "bytes": len(raw),
            "sha256": digest(raw), "mode": stat.S_IMODE(path.stat().st_mode)}


def save(path, raw):
    with path.open("xb") as stream:
        stream.write(raw)
    return seal(path)


def copy(path, filename):
    destination = OUT / filename
    save(destination, path.read_bytes())
    destination.chmod(stat.S_IMODE(path.stat().st_mode))
    assert destination.read_bytes() == path.read_bytes()
    return {"original": seal(path), "snapshot": seal(destination)}


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT, env=ENV)


assert git("rev-parse", "HEAD").decode().strip() == BASE
source = ROOT / "rust/pipeline/src/lift_fixture_custody.rs"
published = git("show", BASE + ":rust/pipeline/src/lift_fixture_custody.rs")
assert source.read_bytes() == published
assert digest(published) == "e6d85ca573c0a0214fc8af4583990bed97abecf08c5b2760a881cab63b01285c"
old = json.loads((ROOT / "rust/pipeline/evidence/hosted-ba12907-windows-reader-20261207/before.json").read_bytes())
originals = old["original_input_seals"]
for row in originals:
    assert seal(ROOT / row["path"]) == row
locks = []
for entry in git("ls-tree", "-rz", "--full-tree", BASE).split(b"\0"):
    if not entry:
        continue
    metadata, raw_name = entry.split(b"\t", 1)
    name = raw_name.decode()
    if not name.endswith("Cargo.lock"):
        continue
    raw = git("show", BASE + ":" + name)
    observed = seal(ROOT / name)
    assert observed["bytes"] == len(raw) and observed["sha256"] == digest(raw)
    assert observed["mode"] == (int(metadata.split()[0], 8) & 0o777)
    locks.append(observed)
assert len(locks) == 67
index_path = Path(git("rev-parse", "--git-path", "index").decode().strip())
index = {"absolute_path": str(index_path), "bytes": index_path.stat().st_size,
         "sha256": digest(index_path.read_bytes())}
streams = []
for prefix in ["12-windows-complete-rest-log", "10-windows-current-job-log"]:
    for suffix in [".json", ".stdout", ".stderr"]:
        path = ROOT / "rust/build/hosted-a7623c0-1" / (prefix + suffix)
        streams.append(copy(path, "first-" + path.name + ".asset"))
assert streams[1]["original"]["bytes"] == 88343
assert streams[1]["original"]["sha256"] == "9b075a8ee6beefcb67733513acc9bd5c1a6289a1f771863216e450a9a159c2a3"
primary_review = ROOT / "rust/pipeline/evidence/hosted-a7623c0-primary-20261208/native-metadata-model-source-review-1.json"
primary = json.loads(primary_review.read_bytes())
assert seal(ROOT / primary["current_source"]["path"]) == primary["current_source"]
unowned = []
for directory in ["rust/pipeline/src", "rust/pipeline/tests", "rust/default-build/src", "rust/default-build/bootstrap"]:
    unowned.extend(seal(path) for path in sorted((ROOT / directory).rglob("*")) if path.is_file())
body_scope = {"re": re}
parser_path = ROOT / "rust/pipeline/evidence/hosted-ba12907-windows-reader-20261207/initial/test-span-parser.py.asset"
exec(compile(parser_path.read_text(), str(parser_path), "exec"), body_scope)
spans = body_scope["rust_test_spans"]
body = spans(published)["cargo_paths_must_consume_the_exact_contained_source"]
disk = subprocess.check_output(["df", "-h", "."], cwd=ROOT)
processes = subprocess.check_output(["ps", "-axo", "pid,ppid,etime,comm"], text=True)
pattern = re.compile(r"(?:^|/)(?:cargo|rustc|rustfmt|clippy-driver|clang(?:\+\+)?|ld|zig)$")
compilers = [line for line in processes.splitlines()[1:] if pattern.search(line.split(None, 3)[-1])]
record = {
    "schema": "krds/a762-windows-fixture-path-before@1", "parent": BASE,
    "run": 47880214277, "windows_job": 146842602510,
    "recorded_utc": datetime.datetime.now(datetime.timezone.utc).isoformat(),
    "published_owned_source": copy(source, "fixture-custody-published-a762.rs.asset"),
    "affected_test": {"name": "cargo_paths_must_consume_the_exact_contained_source",
                      "bytes": len(body), "sha256": digest(body)},
    "first_windows_command_streams": streams,
    "windows_result": {"library_passed": 32, "library_failed": 2, "ignored": 0, "filtered": 0,
                       "product_artifact_produced": False, "original_integration_and_gui_executed": False,
                       "actual_failed_native_path_spelling_in_log": False},
    "canonical_locks": locks, "original_input_seals": originals,
    "shared_index": index, "source_inputs_before": unowned,
    "primary_model_review": copy(primary_review, "primary-native-model-review.asset"),
    "primary_current_model": primary["current_source"],
    "disk_before": save(OUT / "disk-before.stdout", disk),
    "active_compilers_before": compilers,
    "historical_source_ready_observations": [
        seal(ROOT / "rust/pipeline/evidence/hosted-ba12907-windows-reader-20261207/native-lock-transition-1/integrated-final-delivery.json"),
        seal(ROOT / "rust/pipeline/evidence/hosted-ba12907-windows-reader-20261207/native-lock-transition-1/two-lock-api-source-ready-1.json")],
    "actual_windows_qualification": False,
}
identity = save(OUT / "before.json", (json.dumps(record, ensure_ascii=False, indent=2) + "\n").encode())
print(json.dumps({"receipt": identity, "owned_source": seal(source), "shared_index": index,
                  "canonical_locks": len(locks), "active_compilers": compilers}, indent=2))
