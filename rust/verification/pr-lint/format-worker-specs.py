"""Format authored worker prose; captured inputs and commands are read-only."""
import hashlib
import json
from pathlib import Path
import subprocess

root = Path(__file__).resolve().parents[3]
binary = root / "rust/cli/target/release/krds-lint"
results = []
for name in ["rust/workers/documentation.md", "rust/workers/product-final.md"]:
    path = root / name
    before = path.read_bytes()
    report = subprocess.run([binary, "--json", path], capture_output=True, check=False)
    issues = [i for i in json.loads(report.stdout)["issues"] if i["severity"] == "error"]
    lines = before.decode().splitlines(keepends=True)
    for issue in sorted(issues, key=lambda i: (i["line"], i["col"]), reverse=True):
        assert issue["type"] == "english-only-label", "Unexpected prose issue"
        row = issue["line"] - 1
        encoded = lines[row].encode("utf-16-le")
        prefix = encoded[:(issue["col"] - 1) * 2].decode("utf-16-le")
        index = len(prefix)
        text = issue["match"]
        assert lines[row][index:index + len(text)] == text
        lines[row] = lines[row][:index] + "`" + text + "`" + lines[row][index + len(text):]
    after = "".join(lines).encode()
    path.write_bytes(after)
    final = subprocess.run([binary, "--json", path], capture_output=True, check=False)
    summary = json.loads(final.stdout)["summary"]
    assert summary["errors"] == 0
    results.append({"path": name, "before_sha256": hashlib.sha256(before).hexdigest(),
                    "after_sha256": hashlib.sha256(after).hexdigest(),
                    "formatted_identifiers": len(issues), "summary": summary})
(root / "rust/verification/pr-lint/worker-spec-formatting.json").write_text(
    json.dumps(results, ensure_ascii=False, indent=2) + "\n")
print(json.dumps({"files": len(results), "errors": 0}))
