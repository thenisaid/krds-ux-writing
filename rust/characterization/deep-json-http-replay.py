"""Replay immutable audit observations against the actual release HTTP handler.

The audit's binary emits status/body; its original observations also retain
headers. Existing HTTP transport tests cover those headers independently.
"""
import hashlib
import json
import resource
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
BINARY = ROOT / "rust/build/final-json-probe/release/json-input"
BASELINE = ROOT / "rust/final-audit/json-observations-final.json"


def no_core():
    resource.setrlimit(resource.RLIMIT_CORE, (0, 0))


original = json.loads(BASELINE.read_text())
expectations = {row["label"]: row for row in original["observations"] if row["platform"] == "original"}
inputs = [(f"nested ignored array {depth}", ('{"padding":' + "[" * depth + "null" + "]" * depth + "}").encode()) for depth in (64, 512, 2048, 8192, 16384, 32768)]
inputs += [("literal reserved-marker agency object", b'{"agencyName":{"$utf16":[65]}}'), ("literal object16 agency object", b'{"agencyName":{"$object16":[["name","A"]]}}')]
rows = []
for label, body in inputs:
    expected = expectations[label]
    assert hashlib.sha256(body).hexdigest() == expected["body_sha256"]
    result = subprocess.run([str(BINARY)], input=body, env={"PATH": "", "LANG": "en_US.UTF-8"}, capture_output=True, timeout=10, preexec_fn=no_core)
    try:
        actual = json.loads(result.stdout)
    except ValueError:
        actual = None
    projection = {key: expected["response"][key] for key in ("status", "body")}
    passed = result.returncode == expected["exit"] == 0 and actual == projection and result.stderr == b""
    rows.append({"label": label, "body_sha256": expected["body_sha256"], "expected": projection, "actual": actual, "exit": result.returncode, "stderr": result.stderr.decode(errors="replace"), "passed": passed})
report = {"baseline_sha256": hashlib.sha256(BASELINE.read_bytes()).hexdigest(), "binary_sha256": hashlib.sha256(BINARY.read_bytes()).hexdigest(), "stack_bytes": 2 * 1024 * 1024, "total": len(rows), "passed": sum(row["passed"] for row in rows), "rows": rows}
output = ROOT / "rust/characterization/deep-json-http-replay.json"
output.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n")
print(json.dumps({key: value for key, value in report.items() if key != "rows"}, ensure_ascii=False))
raise SystemExit(0 if report["passed"] == report["total"] else 1)
