"""Check isolated COW writes and measure the complete parent checkout cost."""
from pathlib import Path
import hashlib
import json
import os
import runpy
import shutil
import stat
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent
COW_PATH = OUT / "21-create-cow-native-pr-view.py"
COW = runpy.run_path(str(COW_PATH))
ENV = {**os.environ, "GIT_OPTIONAL_LOCKS": "0", "GIT_CONFIG_NOSYSTEM": "1"}
ENV.pop("GIT_INDEX_FILE", None)


def git(root, *args):
    return subprocess.check_output(["/usr/bin/git", *args], cwd=root, env=ENV, stderr=subprocess.PIPE)


def identity(path):
    data = path.read_bytes()
    return {"bytes": len(data), "sha256": hashlib.sha256(data).hexdigest(),
            "mode": stat.S_IMODE(path.stat().st_mode), "inode": path.stat().st_ino}


with tempfile.TemporaryDirectory(prefix=".owned-cow-control-", dir=ROOT / "rust/build") as temporary:
    work = Path(temporary)
    original = work / "original"
    candidate = work / "candidate"
    original.mkdir()
    candidate.mkdir()
    git(original, "init", "--quiet")
    for name, data, mode in (("ordinary.asset", b"immutable original\x00\xff\n", 0o644),
                             ("executable.asset", b"original executable\n", 0o755),
                             ("mismatch.asset", b"committed mismatch input\n", 0o644),
                             ("missing.asset", b"committed missing input\n", 0o644)):
        path = original / name
        path.write_bytes(data)
        path.chmod(mode)
    (original / "symbolic.asset").symlink_to("ordinary.asset")
    git(original, "add", "--", "ordinary.asset", "executable.asset", "mismatch.asset", "missing.asset", "symbolic.asset")
    tree = git(original, "write-tree").decode().strip()
    commit = git(original, "-c", "user.name=KRDS COW verification", "-c", "user.email=verification@localhost",
                 "commit-tree", tree, "-m", "Owned COW isolation fixture").decode().strip()
    git(original, "update-ref", "HEAD", commit)
    (original / "mismatch.asset").write_bytes(b"different working input\n")
    (original / "missing.asset").unlink()
    before = {name: identity(original / name) for name in ("ordinary.asset", "executable.asset", "mismatch.asset")}
    original_index_before = identity(original / ".git/index")
    git(candidate, "init", "--quiet")
    shared = COW["share_objects"](original, candidate)
    checkout = COW["checkout"](original, candidate, commit)
    assert checkout["file_count"] == 5 and checkout["full_tree_Git_blob_and_file_mode_identity_verified"]
    methods = {row["path"]: row["materialization"] for row in checkout["all_input_rows"]}
    assert methods["ordinary.asset"] == methods["executable.asset"] == "independent APFS clone"
    assert methods["mismatch.asset"] == methods["missing.asset"] == "Git blob"
    assert os.readlink(candidate / "symbolic.asset") == "ordinary.asset"
    for name in ("ordinary.asset", "executable.asset"):
        assert (candidate / name).stat().st_ino != (original / name).stat().st_ino
        (candidate / name).write_bytes(b"independent changed candidate\n")
        (candidate / name).chmod(0o600)
    after = {name: identity(original / name) for name in before}
    assert before == after and original_index_before == identity(original / ".git/index")
    control = {"passed": True, "original_input_bytes_modes_and_inodes_unchanged": before == after,
               "original_index_unchanged": True, "candidate_write_and_chmod_isolated": True,
               "exact_missing_and_mismatched_Git_blob_fallback_verified": True,
               "symbolic_and_executable_modes_verified": True, "checkout": checkout,
               "shared_objects": shared, "owned_fixture_removed_after_control": True}

head = git(ROOT, "rev-parse", "HEAD").decode().strip()
assert head == "edf9d3cbad2c2b4ff037597f7167af57dcf364ff"
rows = []
total = 0
clone_count = 0
for entry in git(ROOT, "ls-tree", "-rlz", "--full-tree", head).split(b"\0"):
    if not entry:
        continue
    attributes, name = entry.split(b"\t", 1)
    mode, kind, blob, size = attributes.decode().split()
    assert kind == "blob" and mode in ("100644", "100755", "120000")
    size = int(size)
    total += size
    path = ROOT / os.fsdecode(name)
    matching = (mode != "120000" and path.exists() and stat.S_ISREG(path.lstat().st_mode)
                and COW["blob_hash"](path) == blob)
    if matching:
        clone_count += 1
    else:
        rows.append({"path": os.fsdecode(name), "Git_mode": mode, "Git_blob": blob,
                     "bytes": size, "reason": "symlink or absent or different live Git blob"})
report = {"schema": "krds/COW-isolation-and-parent-checkout-preflight@1",
          "adapter_source": {"path": str(COW_PATH.relative_to(ROOT)), **identity(COW_PATH)},
          "control": control, "parent": head, "full_parent_bytes": total,
          "matching_clone_files": clone_count, "Git_blob_fallback_files": rows,
          "Git_blob_fallback_bytes": sum(row["bytes"] for row in rows),
          "free_bytes": shutil.disk_usage(ROOT).free,
          "original_objects_and_inputs_not_modified": True, "passed": True}
destination = OUT / "25-independent-COW-isolation-and-full-parent-checkout-preflight.json"
with destination.open("x") as stream:
    stream.write(json.dumps(report, ensure_ascii=False, indent=2) + "\n")
print(json.dumps({key: report[key] for key in ("parent", "full_parent_bytes", "matching_clone_files", "Git_blob_fallback_bytes", "free_bytes", "passed")}))
print(json.dumps({"report": str(destination.relative_to(ROOT)), **identity(destination)}))
