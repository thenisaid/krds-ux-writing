from pathlib import Path
import datetime
import hashlib
import json
import os
import stat
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent
BEFORE = json.loads((OUT / "before.json").read_bytes())
READY = json.loads((OUT / "07-fixture-format-source-ready.json").read_bytes())


def digest(raw):
    return hashlib.sha256(raw).hexdigest()


def seal(path, native=False):
    raw = path.read_bytes()
    return {"path": str(path if native else path.relative_to(ROOT)), "bytes": len(raw),
            "sha256": digest(raw), "mode": stat.S_IMODE(path.stat().st_mode)}


def save(name, raw):
    path = OUT / name
    with path.open("xb") as stream:
        stream.write(raw)
    return seal(path)


def index():
    path = Path(BEFORE["shared_index"]["absolute_path"])
    return {"absolute_path": str(path), "bytes": path.stat().st_size,
            "sha256": digest(path.read_bytes())}


patch = ROOT / READY["patch"]["path"]
original = ROOT / BEFORE["published_owned_source"]["snapshot"]["path"]
expected = ROOT / READY["source_snapshot"]["path"]
assert seal(patch) == READY["patch"] and seal(expected) == READY["source_snapshot"]
index_before = index()
assert index_before == BEFORE["shared_index"]
# No repository or inherited Git environment is used in this disposable review.
env = {key: value for key, value in os.environ.items() if not key.startswith("GIT_")}
env["GIT_OPTIONAL_LOCKS"] = "0"
events = []
with tempfile.TemporaryDirectory(prefix="krds-private-fixture-patch-review-") as view:
    copied = Path(view) / READY["current_source"]["path"]
    copied.parent.mkdir(parents=True)
    copied.write_bytes(original.read_bytes())
    copied.chmod(BEFORE["published_owned_source"]["original"]["mode"])
    before = seal(copied, native=True)
    for label, argv in (("check", ["git", "apply", "--check", str(patch)]),
                        ("apply", ["git", "apply", str(patch)])):
        result = subprocess.run(argv, cwd=view, env=env, capture_output=True, check=False)
        events.append({"phase": label, "argv": argv, "cwd": view,
                       "environment_policy": "Remove all inherited GIT_* variables; set only GIT_OPTIONAL_LOCKS=0.",
                       "exit_code": result.returncode,
                       "stdout": save("11-patch-" + label + ".stdout", result.stdout),
                       "stderr": save("11-patch-" + label + ".stderr", result.stderr)})
        assert result.returncode == 0, result.stderr
    after = seal(copied, native=True)
    assert copied.read_bytes() == expected.read_bytes()
    assert after["mode"] == READY["current_source"]["mode"]
    applied = save("patch-applied-exact-source.rs.asset", copied.read_bytes())
index_after = index()
assert index_after == index_before == BEFORE["shared_index"]
record = {"schema": "krds/a762-scoped-fixture-patch-review@1", "parent": BEFORE["parent"],
          "recorded_utc": datetime.datetime.now(datetime.timezone.utc).isoformat(),
          "patch": seal(patch), "published_input": seal(original), "expected_source": seal(expected),
          "private_consumed_before": before, "private_consumed_after": after,
          "applied_source_snapshot": applied, "events": events,
          "applied_source_exactly_matches_final_readiness": True,
          "shared_index_before": index_before, "shared_index_after": index_after,
          "shared_index_unchanged": True, "repository_files_mutated_by_patch_review": False}
identity = save("11-patch-review.json", (json.dumps(record, ensure_ascii=False, indent=2) + "\n").encode())
print(json.dumps({"receipt": identity, "patch": record["patch"],
                  "applied_source_sha256": applied["sha256"], "shared_index_unchanged": True}, indent=2))
