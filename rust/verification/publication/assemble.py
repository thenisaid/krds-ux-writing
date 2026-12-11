"""Build a clean base-parent candidate without changing the branch or live index."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile

root = Path(__file__).resolve().parents[3]
out = Path(__file__).resolve().parent / "target"
out.mkdir(parents=True, exist_ok=True)
base = "ba286e065f7cb1f27019db3e1518466ac60fe2b0"
known_index_tree = "d81463c1e606fa7de0a59c6e1a075e11fe1e8499"
unsafe_basename = "terminal-internal-token"


def git(*args, env=None, data=None):
    return subprocess.check_output(["git", *args], cwd=root, env=env, input=data,
                                   stderr=subprocess.PIPE).decode().strip()


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


head = git("rev-parse", "HEAD")
branch = git("symbolic-ref", "HEAD")
if branch != "refs/heads/thenisaid/rust-service-migration":
    raise SystemExit("unexpected current branch")
index_path = Path(git("rev-parse", "--git-path", "index"))
if not index_path.is_absolute():
    index_path = root / index_path
index_before = digest(index_path)
index_tree_before = git("write-tree")
if index_tree_before != known_index_tree:
    raise SystemExit("live index changed; preserve and review the new staging")
output = out / "candidate.json"
if output.exists():
    raise SystemExit("refusing existing candidate record")

with tempfile.TemporaryDirectory(prefix="publication-index-", dir=root / "rust/build") as scratch:
    env = {**os.environ, "GIT_INDEX_FILE": str(Path(scratch) / "index")}
    git("read-tree", head, env=env)
    git("add", "--all", env=env)
    tree = git("write-tree", env=env)
    paths = git("ls-tree", "-r", "--name-only", tree).splitlines()
    unsafe = [path for path in paths if Path(path).name == unsafe_basename
              or "/browser-state/" in "/" + path]
    if unsafe:
        raise SystemExit("authentication-state path in candidate: " + repr(unsafe))
    large = [path for path in paths if (root / path).is_file()
             and (root / path).stat().st_size >= 100_000_000]
    if large:
        raise SystemExit("review oversized publication inputs: " + repr(large))
    message = (
        "Port KRDS service and products to Rust and WebAssembly\n\n"
        "Use native HTTP, CLI and maintenance runtimes plus shared Rust browser, "
        "extension and offline logic. Preserve reference inputs and immutable "
        "characterization; ship verified bundles and platform validation.\n"
    ).encode()
    candidate = git("commit-tree", tree, "-p", base, env=env, data=message)
    parents = git("rev-list", "--parents", "-n", "1", candidate).split()[1:]
    published_history = git("log", "--format=%H", candidate, "--",
                            "rust/web-common/characterization/browser/" + unsafe_basename).splitlines()
    if parents != [base] or published_history:
        raise SystemExit("candidate history failed the base-parent publication boundary")
    if git("rev-parse", "HEAD") != head or digest(index_path) != index_before:
        raise SystemExit("live branch/index changed during assembly")
    report = {
        "schema": "krds/publication-candidate@1", "source_head": head,
        "branch": branch, "base": base, "candidate": candidate, "tree": tree,
        "parents": parents, "candidate_paths": len(paths),
        "authentication_state_paths": unsafe, "unsafe_published_path_history": published_history,
        "oversized_inputs": large, "live_index_tree": index_tree_before,
        "live_index_sha256": index_before, "live_index_unchanged": True,
        "branch_unchanged": True,
        "diff_stat": git("diff", "--stat", base, candidate),
    }
    output.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n")
    (out / "candidate.sha256").write_text(candidate + "\n")
    print(json.dumps({key: value for key, value in report.items() if key != "diff_stat"}))
