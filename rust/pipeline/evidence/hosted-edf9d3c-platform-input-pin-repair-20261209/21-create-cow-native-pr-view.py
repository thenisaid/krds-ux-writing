"""Create a complete, byte-verified candidate checkout with independent APFS clones."""
from pathlib import Path, PurePosixPath
import ctypes
import hashlib
import os
import shutil
import stat
import subprocess


def git(root, *args):
    env = {**os.environ, "GIT_OPTIONAL_LOCKS": "0", "GIT_CONFIG_NOSYSTEM": "1"}
    env.pop("GIT_INDEX_FILE", None)
    return subprocess.check_output(["/usr/bin/git", *args], cwd=root, env=env, stderr=subprocess.PIPE)


def blob_hash(path):
    digest = hashlib.sha1()
    digest.update(b"blob " + str(path.stat().st_size).encode() + b"\0")
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def share_objects(root, repository):
    common = Path(os.fsdecode(git(root, "rev-parse", "--path-format=absolute", "--git-common-dir")).strip())
    objects = common / "objects"
    assert objects.is_dir()
    destination = repository / ".git/objects/info/alternates"
    with destination.open("x") as stream:
        stream.write(str(objects) + "\n")
    return {"read_only_original_object_store": str(objects), "original_index_not_changed": True}


def clone_file(source, destination):
    libc = ctypes.CDLL(None, use_errno=True)
    clone = libc.clonefile
    clone.argtypes = (ctypes.c_char_p, ctypes.c_char_p, ctypes.c_int)
    clone.restype = ctypes.c_int
    result = clone(os.fsencode(source), os.fsencode(destination), 0)
    if result:
        error = ctypes.get_errno()
        raise OSError(error, os.strerror(error), str(source))


def checkout(root, repository, commit):
    free_before = shutil.disk_usage(root).free
    rows = []
    for item in git(repository, "ls-tree", "-rz", "--full-tree", commit).split(b"\0"):
        if not item:
            continue
        attributes, name = item.split(b"\t", 1)
        mode, kind, expected_blob = attributes.decode().split()
        relative = PurePosixPath(os.fsdecode(name))
        assert not relative.is_absolute() and ".." not in relative.parts and relative.parts[0] != ".git"
        assert kind == "blob" and mode in ("100644", "100755", "120000")
        target = repository.joinpath(*relative.parts)
        source = root.joinpath(*relative.parts)
        target.parent.mkdir(parents=True, exist_ok=True)
        assert not os.path.lexists(target)
        method = "Git blob"
        if mode == "120000":
            body = git(repository, "cat-file", "blob", expected_blob)
            os.symlink(body, os.fsencode(target))
            actual_blob = hashlib.sha1(b"blob " + str(len(body)).encode() + b"\0" + body).hexdigest()
            size = len(body)
        else:
            matching = source.exists() and stat.S_ISREG(source.lstat().st_mode) and blob_hash(source) == expected_blob
            if matching:
                source_before = source.stat()
                clone_file(source, target)
                assert source.stat().st_ino != target.stat().st_ino
                assert source.stat().st_size == source_before.st_size
                assert source.stat().st_mtime_ns == source_before.st_mtime_ns
                method = "independent APFS clone"
            else:
                body = git(repository, "cat-file", "blob", expected_blob)
                with target.open("xb") as stream:
                    stream.write(body)
            target.chmod(0o755 if mode == "100755" else 0o644)
            actual_blob = blob_hash(target)
            size = target.stat().st_size
            assert stat.S_IMODE(target.stat().st_mode) == (0o755 if mode == "100755" else 0o644)
        assert actual_blob == expected_blob, str(relative)
        rows.append({"path": str(relative), "Git_mode": mode, "Git_blob": expected_blob,
                     "bytes": size, "materialization": method})
    git(repository, "update-ref", "--no-deref", "HEAD", commit)
    git(repository, "read-tree", commit)
    git(repository, "update-index", "--refresh")
    git(repository, "diff", "--quiet", "HEAD", "--")
    return {"schema": "krds/complete-candidate-COW-checkout@1", "commit": commit,
            "tree": git(repository, "rev-parse", "HEAD^{tree}").decode().strip(),
            "file_count": len(rows), "total_bytes": sum(row["bytes"] for row in rows),
            "full_tree_Git_blob_and_file_mode_identity_verified": True,
            "ordinary_independent_clones_used_instead_of_hardlinks": True,
            "free_before_bytes": free_before, "free_after_bytes": shutil.disk_usage(root).free,
            "all_input_rows": rows}
