"""Immutable original Bash/native workflow-operation byte observations.

Uses only constructed environments, owned paths and an inert local vercel sink.
The sink records argv bytes and emits fixture bytes; it never contacts a service.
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
WORK = ROOT / "rust/build/ci-ops-byte-boundaries"
WORK.mkdir(parents=True, exist_ok=True)


def encoded(data):
    return base64.b64encode(data).decode("ascii")


def program(tool):
    source = (ROOT / "rust/reference-workflows/deploy-vercel.yml").read_bytes()
    label = "Vercel Production 배포" if tool == "deploy-capture" else "배포 결과 요약"
    text = source.decode()
    start = text.index("      - name: " + label + "\n")
    start = text.index("        run: |\n", start) + len("        run: |\n")
    lines = []
    for line in text[start:].split("\n"):
        if line.strip() and not line.startswith("          "):
            break
        lines.append(line[10:] if line.startswith("          ") else line)
    body = "\n".join(lines)
    for name, replacement in [
        ("secrets.VERCEL_TOKEN", "$VERCEL_TOKEN"),
        ("github.ref_name", "$KRDS_REF_NAME"),
        ("github.sha", "$KRDS_SHA"),
        ("steps.deploy.outputs.deploy_url", "$KRDS_DEPLOY_URL"),
    ]:
        body = body.replace("${{ " + name + " }}", replacement)
    path = WORK / ("original-" + tool + ".sh")
    path.write_text(body)
    return path, hashlib.sha256(source).hexdigest()


def scenarios(command_errors=False):
    rows = []
    for tool in ("deploy-summary", "deploy-capture"):
        for label, suffix, extra, seed in [
            ("normal", b"output", {}, {}),
            ("unused-byte", b"output", {b"KRDS_AUDIT_UNUSED": b"\xff"}, {}),
            ("byte-path-ff", b"output-\xff", {}, {}),
            ("byte-path-overlong", b"output-\xc0\xaf", {}, {}),
            ("unicode-path", "요약😀".encode(), {}, {}),
            ("space-path", b"output file", {}, {}),
            ("newline-tail", b"output\n", {}, {}),
            ("missing-parent", b"missing/output", {}, {}),
            ("directory-path", b"folder", {}, {b"folder/seed": b"owned"}),
            ("unmatched-glob", b"output-*", {}, {}),
            ("single-glob", b"output-*", {}, {b"output-one": b"before\n"}),
            ("multiple-glob", b"output-*", {}, {b"output-one": b"a", b"output-two": b"b"}),
            ("raw-ref", b"output", {b"KRDS_REF_NAME": b"branch-\xff"}, {}),
            ("raw-sha", b"output", {b"KRDS_SHA": b"sha-\xff"}, {}),
            ("raw-url", b"output", {b"KRDS_DEPLOY_URL": b"url-\xff\nsecond"}, {}),
            ("raw-vercel-output", b"output", {b"KRDS_SINK_BYTES": b"URL-\xff\r\n\n"}, {}),
            ("vercel-error", b"output", {b"KRDS_SINK_CODE": b"7", b"KRDS_SINK_ERROR": b"error-\xff"}, {}),
            ("empty-path", b"", {}, {}),
        ]:
            index = len(rows)
            root = WORK / f"fixture-{index:02}"
            script, source_hash = program(tool)
            values = {
                b"PATH": os.fsencode(root / "sink") + b":/usr/bin:/bin",
                b"LC_ALL": b"C",
                b"KRDS_CI_SCRIPT_PATH": os.fsencode(script),
                b"VERCEL_TOKEN": b"inert-fixture-token",
                b"KRDS_REF_NAME": b"feature",
                b"KRDS_SHA": b"abc123",
                b"KRDS_DEPLOY_URL": b"https://fixture.invalid",
                b"KRDS_SINK_BYTES": b"https://fixture.invalid\n",
                b"KRDS_SINK_ERROR": b"",
                b"KRDS_SINK_CODE": b"0",
            }
            key = b"GITHUB_OUTPUT" if tool == "deploy-capture" else b"GITHUB_STEP_SUMMARY"
            values[key] = os.fsencode(root) + b"/" + suffix if suffix else b""
            values.update(extra)
            rows.append({
                "label": tool + "-" + label, "tool": tool, "root": str(root),
                "script": str(script), "source_sha256": source_hash,
                "env": {encoded(k): encoded(v) for k, v in values.items()},
                "seed": {encoded(k): encoded(v) for k, v in seed.items()},
            })
    if command_errors:
        base = next(row for row in rows if row["label"] == "deploy-capture-normal")
        import copy
        extra = []
        for index, mode in enumerate(("missing", "denied"), 40):
            row = copy.deepcopy(base)
            row["root"] = str(WORK / f"fixture-{index:02}")
            row["label"] = "deploy-capture-command-" + mode
            values = {base64.b64decode(k): base64.b64decode(v) for k, v in row["env"].items()}
            values[b"GITHUB_OUTPUT"] = os.fsencode(Path(row["root"]) / "output")
            values[b"PATH"] = (b"" if mode == "missing" else os.fsencode(Path(row["root"]) / "sink") + b":") + b"/usr/bin:/bin"
            values[b"KRDS_SINK_DISABLED"] = mode.encode()
            row["env"] = {encoded(k): encoded(v) for k, v in values.items()}
            extra.append(row)
        return extra
    return rows


def invoke(case, binary=None):
    root = Path(case["root"])
    assert root.parent == WORK and root.name.startswith("fixture-")
    if root.exists():
        shutil.rmtree(root)
    (root / "sink").mkdir(parents=True)
    sink = root / "sink/vercel"
    sink.write_text("#!/bin/sh\nprintf '%s\\0' \"$@\" > trace\nprintf '%s' \"$KRDS_SINK_BYTES\"\nprintf '%s' \"$KRDS_SINK_ERROR\" >&2\nexit \"$KRDS_SINK_CODE\"\n")
    sink.chmod(0o755)
    for name, data in case["seed"].items():
        path = os.fsencode(root) + b"/" + base64.b64decode(name)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "wb") as file:
            file.write(base64.b64decode(data))
    environment = {base64.b64decode(k): base64.b64decode(v) for k, v in case["env"].items()}
    if environment.get(b"KRDS_SINK_DISABLED") == b"denied":
        sink.chmod(0o644)
    argv = ["/bin/bash", "--noprofile", "--norc", "-e", "-o", "pipefail", case["script"]] if binary is None else [str(binary), "--root", str(root), "ci-" + case["tool"]]
    result = subprocess.run(argv, cwd=root, env=environment, capture_output=True, timeout=10)
    files = {}
    for directory, _, names in os.walk(os.fsencode(root)):
        for name in names:
            path = directory + b"/" + name
            relative = path[len(os.fsencode(root)) + 1:]
            if relative.startswith(b"sink/"):
                continue
            with open(path, "rb") as file:
                files[encoded(relative)] = encoded(file.read())
    return {"code": result.returncode, "stdout": encoded(result.stdout), "stderr": encoded(result.stderr), "files": files}


parser = argparse.ArgumentParser()
parser.add_argument("mode", choices=("record", "verify"))
parser.add_argument("--cases", required=True, type=Path)
parser.add_argument("--binary", type=Path)
parser.add_argument("--report", type=Path)
parser.add_argument("--command-errors", action="store_true")
args = parser.parse_args()
if args.mode == "record":
    assert not args.cases.exists(), "immutable records cannot be overwritten"
    rows = scenarios(args.command_errors)
    for row in rows:
        first, second = invoke(row), invoke(row)
        assert first == second, row["label"]
        row["expected"] = first
    args.cases.write_text(json.dumps({"platform": sys.platform, "rows": rows}, ensure_ascii=False, indent=2) + "\n")
    print(json.dumps({"platform": sys.platform, "recorded": len(rows), "twice_repeated": True}))
else:
    assert args.binary and args.report and not args.report.exists()
    records = json.loads(args.cases.read_text())
    assert records["platform"] == sys.platform, "original OS must match"
    binary = args.binary.resolve()
    results = []
    for row in records["rows"]:
        actual = invoke(row, binary)
        results.append({"label": row["label"], "passed": actual == row["expected"], "expected": row["expected"], "actual": actual})
    report = {
        "platform": sys.platform,
        "binary_sha256": hashlib.sha256(binary.read_bytes()).hexdigest(),
        "records_sha256": hashlib.sha256(args.cases.read_bytes()).hexdigest(),
        "total": len(results), "passed": sum(row["passed"] for row in results),
        "rows": results,
    }
    args.report.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n")
    print(json.dumps({key: value for key, value in report.items() if key != "rows"}))
    print("differing_labels=" + ",".join(row["label"] for row in results if not row["passed"]))
    sys.exit(0 if report["passed"] == report["total"] else 1)
