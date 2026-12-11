"""Original Bash byte/path characterization and exact native process replay.

Records are never replaced. Each command restores only its owned fixture before
execution, and original runs must agree before a case becomes an expectation.
"""
import argparse
import base64
import hashlib
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
WORK = ROOT / "rust/build/ci-byte-boundaries"
WORK.mkdir(parents=True, exist_ok=True)


def b64(data):
    return base64.b64encode(data).decode("ascii")


def program(manual):
    name = "ux-lint.yml" if manual else "krds-lint.yml"
    source = (ROOT / "rust/ci-shell-reference/original" / name).read_text()
    marker = "린팅 결과 요약 출력" if manual else "워크플로우 요약 작성"
    start = source.index("      - name: " + marker)
    start = source.index("        run: |", start) + len("        run: |")
    end = source.find("\n      - name:", start)
    text = "\n".join(line[10:] if line.startswith("          ") else line for line in source[start:end if end >= 0 else len(source)].split("\n"))
    import re
    text = re.sub(r"\$\{\{ steps\.([^.]+)\.outputs\.([^ ]+) \}\}", lambda m: "$OUT_" + m[1].replace("-", "_") + "_" + m[2], text)
    script = WORK / ("original-manual.sh" if manual else "original-summary.sh")
    script.write_text(text)
    return script, hashlib.sha256(source.encode()).hexdigest()


def cases():
    rows = []
    for manual in (False, True):
        for label, suffix, extra, seed in [
            ("normal", b"summary", {}, {}),
            ("unused-byte", b"summary", {b"KRDS_AUDIT_UNUSED": b"\xff"}, {}),
            ("byte-path-ff", b"summary-\xff", {}, {}),
            ("byte-path-overlong", b"summary-\xc0\xaf", {}, {}),
            ("byte-path-surrogate", b"summary-\xed\xa0\x80", {}, {}),
            ("unicode-path", "요약😀".encode(), {}, {}),
            ("space-path", b"summary file", {}, {}),
            ("newline-tail", b"summary\n", {}, {}),
            ("missing-parent", b"missing/summary", {}, {}),
            ("directory-path", b"folder", {}, {b"folder/seed": b"owned"}),
            ("unmatched-glob", b"summary-*", {}, {}),
            ("single-glob", b"summary-*", {}, {b"summary-one": b"before\n"}),
            ("multiple-glob", b"summary-*", {}, {b"summary-one": b"a", b"summary-two": b"b"}),
            ("raw-mode", b"summary", {b"LINT_MODE": b"delta-\xff"}, {}),
            ("raw-report", b"summary", {b"LINT_REPORT": b"line-\xff\nsecond\xc0\xaf"}, {}),
            ("raw-counter", b"summary", {b"OUT_lint_new_errors": b"\xff", b"OUT_lint_total_errors": b"\xff"}, {}),
            ("echo-flag", b"summary", {b"LINT_REPORT": b"-ne"}, {}),
            ("empty-path", None, {b"GITHUB_STEP_SUMMARY": b""}, {}),
            ("unset-path", None, {}, {}),
        ]:
            index = len(rows)
            root = WORK / f"fixture-{index:02}"
            script, source_sha = program(manual)
            values = {b"PATH": b"/usr/bin:/bin", b"LC_ALL": b"C", b"KRDS_CI_SCRIPT_PATH": os.fsencode(script)}
            for name in (b"OUT_changed_files_file_count", b"OUT_lint_new_errors", b"OUT_lint_existing_errors", b"OUT_lint_total_errors", b"OUT_lint_total_warnings", b"OUT_lint_fail_count", b"OUT_lint_issue_files"):
                values[name] = b"0"
            if suffix is not None:
                values[b"GITHUB_STEP_SUMMARY"] = os.fsencode(root) + b"/" + suffix
            if manual:
                values[b"KRDS_CI_SUMMARY_KIND"] = b"manual"
            values.update(extra)
            rows.append({"label": ("manual-" if manual else "default-") + label, "root": str(root), "script": str(script), "source_sha256": source_sha, "env": {b64(k): b64(v) for k, v in values.items()}, "seed": {b64(k): b64(v) for k, v in seed.items()}})
    return rows


def invoke(case, binary=None):
    root = Path(case["root"])
    assert root.parent == WORK and root.name.startswith("fixture-")
    if root.exists():
        shutil.rmtree(root)
    root.mkdir()
    for name, data in case["seed"].items():
        path = os.fsencode(root) + b"/" + base64.b64decode(name)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "wb") as file:
            file.write(base64.b64decode(data))
    values = {base64.b64decode(k): base64.b64decode(v) for k, v in case["env"].items()}
    argv = ["/bin/bash", "--noprofile", "--norc", "-e", "-o", "pipefail", case["script"]] if binary is None else [str(binary), "--root", str(root), "ci-summary"]
    result = subprocess.run(argv, cwd=root, env=values, capture_output=True, timeout=10)
    files = {}
    for directory, _, names in os.walk(os.fsencode(root)):
        for name in names:
            path = directory + b"/" + name
            relative = path[len(os.fsencode(root)) + 1:]
            with open(path, "rb") as file:
                files[b64(relative)] = b64(file.read())
    return {"code": result.returncode, "stdout": b64(result.stdout), "stderr": b64(result.stderr), "files": files}


parser = argparse.ArgumentParser()
parser.add_argument("mode", choices=("record", "verify"))
parser.add_argument("--cases", type=Path, required=True)
parser.add_argument("--binary", type=Path)
parser.add_argument("--report", type=Path)
args = parser.parse_args()
if args.binary:
    args.binary = args.binary.resolve()
if args.mode == "record":
    assert not args.cases.exists(), "immutable records cannot be replaced"
    rows = cases()
    for row in rows:
        first, second = invoke(row), invoke(row)
        assert first == second, row["label"]
        row["expected"] = first
    record = {"platform": sys.platform, "rows": rows, "original_replay": f"{len(rows)}/{len(rows)} twice-repeated cases"}
    args.cases.write_text(json.dumps(record, ensure_ascii=False, indent=2) + "\n")
    print(json.dumps({"platform": sys.platform, "recorded": len(rows), "cases": str(args.cases)}))
    for row in rows:
        print(json.dumps({"label": row["label"], "code": row["expected"]["code"], "stderr_display": base64.b64decode(row["expected"]["stderr"]).decode(errors="backslashreplace"), "names": [base64.b64decode(name).hex() for name in row["expected"]["files"]]}, ensure_ascii=False))
else:
    record = json.loads(args.cases.read_text())
    assert record["platform"] == sys.platform, "record each original OS separately"
    assert args.binary and args.report and not args.report.exists()
    differences = []
    results = []
    for row in record["rows"]:
        actual = invoke(row, args.binary)
        passed = actual == row["expected"]
        results.append({"label": row["label"], "passed": passed, "actual": actual})
        if not passed:
            differences.append({"label": row["label"], "expected": row["expected"], "actual": actual})
    report = {"platform": sys.platform, "binary_sha256": hashlib.sha256(args.binary.read_bytes()).hexdigest(), "record_sha256": hashlib.sha256(args.cases.read_bytes()).hexdigest(), "total": len(results), "passed": sum(row["passed"] for row in results), "differences": differences, "rows": results}
    args.report.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n")
    print(json.dumps({key: value for key, value in report.items() if key not in ("rows", "differences")}))
    raise SystemExit(0 if not differences else 1)
