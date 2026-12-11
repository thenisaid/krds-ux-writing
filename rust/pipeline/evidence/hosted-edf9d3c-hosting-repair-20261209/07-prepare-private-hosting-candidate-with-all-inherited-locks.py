"""Stage only reviewed hosting files in a fresh index; preserve every parent entry."""
from pathlib import Path
import hashlib
import json
import os
import stat
import subprocess

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent
BUILD = ROOT / "rust/build/hosted-a7623c0-1"
HEAD = "edf9d3cbad2c2b4ff037597f7167af57dcf364ff"
INDEX = BUILD / "publication-index-hosting-method-pin-13"
ENV = {**os.environ, "GIT_OPTIONAL_LOCKS": "0"}
ENV.pop("GIT_INDEX_FILE", None)
PRIVATE = {**ENV, "GIT_INDEX_FILE": str(INDEX)}


def git(*args, environment=ENV):
    return subprocess.check_output(["git", *args], cwd=ROOT, env=environment)


def seal(path):
    info = path.lstat()
    assert stat.S_ISREG(info.st_mode), str(path)
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return {"bytes": info.st_size, "sha256": digest.hexdigest(), "mode": stat.S_IMODE(info.st_mode)}


def tree_rows(tree):
    rows = {}
    for entry in git("ls-tree", "-rz", "--full-tree", tree).split(b"\0"):
        if entry:
            attributes, name = entry.split(b"\t", 1)
            mode, kind, blob = attributes.decode().split()
            rows[os.fsdecode(name)] = {"mode": mode, "kind": kind, "blob": blob}
    return rows


assert git("rev-parse", "HEAD").decode().strip() == HEAD
assert git("branch", "--show-current").decode().strip() == "thenisaid/rust-service-migration"
assert not INDEX.exists() and not INDEX.is_symlink()
checkpoint_path = OUT / "05-bounded-primary-hosting-source-and-retained-native-results.json"
checkpoint = json.loads(checkpoint_path.read_bytes())
assert checkpoint["hosting_source_and_retained_result_custody_passed"]
archive_path = OUT / "04-reviewed-private-source-and-command-archive-custody.json"
archive = json.loads(archive_path.read_bytes())
assert archive["passed"] and archive["all_file_bytes_modes_and_tar_entries_verified"]
indices = {row["path"]: {key: row[key] for key in ("bytes", "sha256", "mode")}
           for row in checkpoint["five_existing_indices"].values()}
indices['/Users/7457948/orca/workspaces/KRDS/rust-service-migration/rust/build/hosted-a7623c0-1/publication-index-hosting-method-pin-12'] = {'bytes': 5419586, 'sha256': '64b4dee901d040498219cf9e50717fbc9569a2054a3d808361ad323bb653c61c', 'mode': 420}
assert all(seal(Path(path)) == expected for path, expected in indices.items())
files = set(checkpoint["reviewed_sources"])
for name in ("hosted-edf9d3c-native-method-repair-20261209",
             "hosted-edf9d3c-platform-input-pin-repair-20261209",
             "hosted-edf9d3c-corrected-native-method-qualification-20261209",
             "hosted-edf9d3c-hosting-repair-20261209"):
    directory = ROOT / "rust/pipeline/evidence" / name
    for path in directory.iterdir():
        if path.is_file():
            files.add(str(path.relative_to(ROOT)))
files = sorted(files)
assert all("native-target-1" not in Path(name).parts and "__pycache__" not in Path(name).parts for name in files)
assert not any(name.endswith("/Cargo.lock") for name in files)
seals = {name: seal(ROOT / name) for name in files}
assert all(row["bytes"] < 100_000_000 and row["mode"] in (0o644, 0o755) for row in seals.values())
assert all(seals[name] == expected for name, expected in checkpoint["reviewed_sources"].items())
git("read-tree", HEAD, environment=PRIVATE)
for start in range(0, len(files), 100):
    git("add", "--force", "--", *files[start:start + 100], environment=PRIVATE)
tree = git("write-tree", environment=PRIVATE).decode().strip()
parent = tree_rows(HEAD)
candidate = tree_rows(tree)
removed = sorted(set(parent) - set(candidate))
changed = sorted(name for name in parent if candidate.get(name) != parent[name])
added = sorted(set(candidate) - set(parent))
assert not removed and set(changed) == set(checkpoint["reviewed_sources"])
assert all(name in files for name in added)
parent_lock_paths = sorted(name for name in parent if name.endswith("/Cargo.lock"))
candidate_lock_paths = sorted(name for name in candidate if name.endswith("/Cargo.lock"))
assert parent_lock_paths == candidate_lock_paths and len(parent_lock_paths) == 69
assert sum(name.endswith("/Cargo.lock") for name in checkpoint["original_178_and_canonical_67_locks"]) == 67
for name, row in seals.items():
    data = (ROOT / name).read_bytes()
    expected = {"mode": "100755" if row["mode"] == 0o755 else "100644", "kind": "blob",
                "blob": hashlib.sha1(b"blob " + str(len(data)).encode() + b"\0" + data).hexdigest()}
    assert candidate[name] == expected, name
assert {name: seal(ROOT / name) for name in files} == seals
assert all(seal(Path(path)) == expected for path, expected in indices.items())
message = BUILD / "publication-hosting-method-pin-13-commit-message.txt"
with message.open("x") as stream:
    stream.write("Repair provider version gate and request construction\n\n"
                 "Bind the downstream Rust gate to the reviewed Vercel bootstrap manifest while retaining exact input and mutation checks.\n"
                 "Preserve raw method admission and host-specific dispatch for Vercel and Cloudflare, with five additive regressions and retained actual native comparisons.\n")
record = {"schema": "krds/explicit-reviewed-private-hosting-candidate@1", "parent": HEAD,
          "parent_tree": git("rev-parse", "HEAD^{tree}").decode().strip(), "tree": tree,
          "private_index": str(INDEX), "private_index_seal": seal(INDEX),
          "five_previous_indices": indices, "files": files, "file_seals": seals,
          "changed_existing_paths": changed, "added_paths": added, "removed_paths": removed,
          "all_other_parent_Git_blobs_and_modes_preserved": True, "canonical_lock_count": 67,
          "total_inherited_lock_path_count": len(parent_lock_paths), "all_inherited_lock_paths_unchanged": True,
          "source_checkpoint": {"path": str(checkpoint_path.relative_to(ROOT)), **seal(checkpoint_path)},
          "private_archive_custody": {"path": str(archive_path.relative_to(ROOT)), **seal(archive_path)},
          "commit_message": {"path": str(message.relative_to(ROOT)), **seal(message)},
          "native_PR_check_and_fresh_hosting_CI_pending": True}
receipt = BUILD / "publication-hosting-method-pin-13-candidate.json"
with receipt.open("x") as stream:
    stream.write(json.dumps(record, ensure_ascii=False, indent=2) + "\n")
print(json.dumps({"candidate": str(receipt.relative_to(ROOT)), "candidate_sha256": seal(receipt)["sha256"],
                  "tree": tree, "files": len(files), "changed_existing": changed,
                  "new_evidence_files": len(added), "canonical_locks": 67,
                  "all_previous_indices_unchanged": True, "all_other_parent_Git_blobs_and_modes_preserved": True}))
