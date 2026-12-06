"""Compare exact original summary interpolation with explicit counter inputs."""
import base64
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]
BASE = "ba286e065f7cb1f27019db3e1518466ac60fe2b0"
COUNTERS = ["OUT_changed_files_file_count", "OUT_lint_new_errors",
            "OUT_lint_existing_errors", "OUT_lint_total_warnings", "OUT_lint_fail_count"]
workflow = subprocess.check_output(["git", "show", BASE + ":.github/workflows/krds-lint.yml"], cwd=ROOT)
section = workflow.decode().split("      - name: 워크플로우 요약 작성", 1)[1].split("        run: |", 1)[1]
template = "\n".join(line[10:] if line.startswith("          ") else line for line in section.splitlines())
pattern = re.compile(r"\$\{\{ steps\.([^.]+)\.outputs\.([^ ]+) \}\}")
names = ["OUT_" + match[1].replace("-", "_") + "_" + match[2] for match in pattern.finditer(template)]
assert names == COUNTERS, "Original workflow counter contract changed"
binary = Path(sys.argv[1]).resolve()
out = ROOT / "rust/verification/ci-summary-counter-boundaries"
out.mkdir(exist_ok=False)


def encode(value):
    return base64.b64encode(value).decode()


def run(fixture, program, value, raw, original):
    summary = fixture / "summary"
    summary.unlink(missing_ok=True)
    env = {b"PATH": b"/usr/bin:/bin", b"LC_ALL": b"C", b"GITHUB_STEP_SUMMARY": os.fsencode(summary)}
    env.update({name.encode(): value.encode() for name in COUNTERS})
    if raw:
        env[b"KRDS_AUDIT_UNUSED"] = b"\xff"
        env[b"KRDS_UNUSED_\xff"] = b"unused"
    command = (["/bin/bash", "--noprofile", "--norc", "-e", "-o", "pipefail", program]
               if original else [binary, "--root", fixture, "ci-summary"])
    result = subprocess.run(command, cwd=fixture, env=env, capture_output=True, timeout=15)
    data = summary.read_bytes() if summary.exists() else None
    return {"exit": result.returncode, "stdout": encode(result.stdout), "stderr": encode(result.stderr),
            "summary_base64": encode(data) if data is not None else None}


records = []
goldens = {}
with tempfile.TemporaryDirectory(dir=out) as private:
    fixture = Path(private)
    for value in ["", "0"]:
        # GitHub resolves each original expression before the Bash step runs.
        program = fixture / "original-summary.sh"
        program.write_text(pattern.sub(lambda _match: value, template))
        for raw in [False, True]:
            before = run(fixture, program, value, raw, True)
            repeated = run(fixture, program, value, raw, True)
            assert before == repeated and before["exit"] == 0, "Original did not replay exactly"
            actual = run(fixture, program, value, raw, False)
            assert before == actual, "Native summary differs for exact original counter inputs"
            data = base64.b64decode(before["summary_base64"])
            if value in goldens:
                assert goldens[value] == data
            goldens[value] = data
            records.append({"counters": {key: value for key in COUNTERS}, "raw_unused_environment": raw,
                            "original": before, "original_repeat": repeated, "rust": actual,
                            "matched": True, "program_sha256": hashlib.sha256(program.read_bytes()).hexdigest()})
blank_hash = hashlib.sha256(goldens[""]).hexdigest()
assert blank_hash == "5853d54cbe768b770e4f286147d368586a80cb00b0be5f0b9607b2299792014b"
zero = ROOT / "rust/tools/tests/fixtures/raw-env-summary-zero.asset"
with zero.open("xb") as file:
    file.write(goldens["0"])
report = {"schema": "krds/ci-summary-counter-boundaries@1", "passed": True,
          "base": BASE, "original_workflow_sha256": hashlib.sha256(workflow).hexdigest(),
          "native_binary_sha256": hashlib.sha256(binary.read_bytes()).hexdigest(),
          "original_replay": "8/8", "native_replay": "4/4", "records": records,
          "immutable_blank_fixture_sha256": blank_hash,
          "added_zero_fixture_sha256": hashlib.sha256(goldens["0"]).hexdigest()}
(out / "report.json").write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n")
print(json.dumps({"passed": True, "original_replay": "8/8", "native_replay": "4/4",
                  "blank_bytes": len(goldens[""]), "zero_bytes": len(goldens["0"]),
                  "recorded_blank_fixture_unchanged": True}))
