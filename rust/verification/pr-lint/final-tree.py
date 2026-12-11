#!/usr/bin/env python3
"""Run the unchanged native PR workflow on a frozen, private Git tree.

This is verification infrastructure. It never changes the live Git index,
reference inputs, expected outputs, or native selection/delta implementation.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[3]
BASE = "ba286e065f7cb1f27019db3e1518466ac60fe2b0"


def digest(data):
    return hashlib.sha256(data).hexdigest()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--out", required=True)
    parser.add_argument("--committed", action="store_true")
    args = parser.parse_args()
    out = Path(args.out).absolute()
    out.mkdir(parents=True, exist_ok=False)
    tools = ROOT / "rust/build/primary-final-native/release/krds-tools"
    lint = ROOT / "rust/build/primary-final-native/release/krds-lint"
    for binary in (tools, lint):
        if not binary.is_file():
            raise RuntimeError("Build the pinned native binary first: " + str(binary))
    scratch = ROOT / "rust/build"
    scratch.mkdir(exist_ok=True)
    # Keep desktop metadata writers out of the private verification view.
    with tempfile.TemporaryDirectory(prefix=".pr-lint-", dir=scratch) as work:
        work = Path(work)
        source = work / "source"
        source.mkdir()
        index = work / "index"
        env = {"PATH": "/usr/bin:/bin", "LC_ALL": "C", "GIT_CONFIG_NOSYSTEM": "1"}
        index_env = {**env, "GIT_INDEX_FILE": str(index)}

        def git(*argv, cwd=ROOT, environment=env):
            return subprocess.check_output(["/usr/bin/git", *argv], cwd=cwd,
                                           env=environment, stderr=subprocess.PIPE).decode().strip()

        head = git("rev-parse", "HEAD")
        if args.committed:
            frozen = head
        else:
            git("read-tree", head, environment=index_env)
            git("add", "--all", environment=index_env)
            tree = git("write-tree", environment=index_env)
            commit_env = {**index_env, "GIT_AUTHOR_NAME": "KRDS verification",
                          "GIT_AUTHOR_EMAIL": "verification@localhost",
                          "GIT_COMMITTER_NAME": "KRDS verification",
                          "GIT_COMMITTER_EMAIL": "verification@localhost"}
            frozen = git("commit-tree", tree, "-p", BASE, "-m",
                         "Private final-tree lint snapshot", environment=commit_env)
        git("init", "--quiet", str(source))
        git("fetch", "--quiet", str(ROOT), frozen, BASE, cwd=source)
        git("update-ref", "refs/remotes/origin/main", BASE, cwd=source)
        git("checkout", "--quiet", "--detach", frozen, cwd=source)
        native_env = {**env, "GITHUB_EVENT_NAME": "pull_request",
                      "GITHUB_BASE_REF": "main", "TARGET_FILE": "",
                      "LINT_FILE_LIST": str(out / "changed-files.list"),
                      "LINT_BASE_REF": "origin/main", "GITHUB_OUTPUT": str(out / "collector.output")}
        processes = []

        def run(argv, label, environment=native_env):
            result = subprocess.run([str(arg) for arg in argv], cwd=source,
                                    env=environment, capture_output=True, timeout=60)
            (out / (label + ".stdout")).write_bytes(result.stdout)
            (out / (label + ".stderr")).write_bytes(result.stderr)
            processes.append({"label": label, "argv": [str(arg) for arg in argv],
                              "exit": result.returncode,
                              "stdout_sha256": digest(result.stdout),
                              "stderr_sha256": digest(result.stderr)})
            return result

        collection = run([tools, "--root", source, "ci-changed-files"], "collection")
        if collection.returncode:
            raise RuntimeError("Native PR file collection failed")
        paths = (out / "changed-files.list").read_text().splitlines()
        raw_diff = git("diff", "--name-only", "origin/main...HEAD", cwd=source).splitlines()
        expected = [name.removeprefix("./") for name in raw_diff
                    if name.endswith((".md", ".txt", ".html")) and "node_modules" not in name
                    and name.removeprefix("./") not in ("TRD.md", "DESIGN.md", "design-guide.md")]
        if sorted(paths) != sorted(expected):
            raise RuntimeError("Native selection differs from the unchanged Git workflow")
        native_env["GITHUB_OUTPUT"] = str(out / "delta.output")
        gate = run([tools, "--root", source, "lint-delta-run"], "workflow-delta")
        totals = {}
        names = ("linted_count", "new_errors", "existing_errors", "total_warnings", "fail_count")
        for line in (out / "delta.output").read_text().splitlines():
            key, sep, value = line.partition("=")
            if sep and key in names:
                totals[key] = int(value)
        records = []
        for number, name in enumerate(paths):
            path = source / name
            if not path.is_file():
                records.append({"path": name, "missing": True})
                continue
            result = run([lint, "--json", name], f"file-{number:03d}")
            try:
                issues = json.loads(result.stdout).get("issues", [])
            except (ValueError, UnicodeError):
                issues = []
            command = [tools, "--root", source, "lint-delta", "--pr",
                       out / f"file-{number:03d}.stdout", "--pr-exit", str(result.returncode),
                       "--file", name]
            base = subprocess.run(["/usr/bin/git", "show", BASE + ":" + name], cwd=source,
                                  env=env, capture_output=True)
            if base.returncode:
                command.append("--new-file")
            else:
                base_path = out / f"base-{number:03d}{path.suffix}.asset"
                base_path.write_bytes(base.stdout)
                # The original extension remains necessary for the native reader.
                with tempfile.TemporaryDirectory(prefix="lint-base-", dir=work) as folder:
                    base_input = Path(folder) / ("base" + path.suffix)
                    base_input.write_bytes(base.stdout)
                    old = run([lint, "--json", base_input], f"base-{number:03d}")
                command.extend(["--base", out / f"base-{number:03d}.stdout",
                                "--base-exit", str(old.returncode)])
            delta = run(command, f"delta-{number:03d}")
            status, new, inherited, warnings, score, reason = delta.stdout.decode().strip().split("|", 5)
            records.append({"path": name, "sha256": digest(path.read_bytes()), "status": status,
                            "new_errors": int(new), "existing_errors": int(inherited),
                            "warnings": int(warnings), "score": score, "reason": reason,
                            "errors": [issue for issue in issues if issue.get("severity") == "error"]})
        executed = [row for row in records if not row.get("missing")]
        sums = {"linted_count": len(executed), "new_errors": sum(r["new_errors"] for r in executed),
                "existing_errors": sum(r["existing_errors"] for r in executed),
                "total_warnings": sum(r["warnings"] for r in executed),
                "fail_count": sum(r["status"] == "FAIL" for r in executed)}
        report = {"schema": "krds/final-tree-pr-lint@1", "committed": args.committed,
                  "live_head": head, "frozen_head": frozen, "base": BASE,
                  "selection_matches": True, "selected": len(paths), "gate_exit": gate.returncode,
                  "totals": totals, "per_file_totals": sums, "totals_match": sums == totals,
                  "passed": gate.returncode == 0 and sums == totals,
                  "binaries": {str(p.relative_to(ROOT)): digest(p.read_bytes()) for p in (tools, lint)},
                  "paths": records, "processes": processes}
        (out / "report.json").write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n")
        print(json.dumps({key: value for key, value in report.items() if key not in
                          ("paths", "processes", "binaries")}, ensure_ascii=False))
        raise SystemExit(0 if report["passed"] else 1)


if __name__ == "__main__":
    main()
