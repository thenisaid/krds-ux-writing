#!/usr/bin/env python3
"""Reference-only raw argv characterization; all writes stay in owned fixtures."""
import hashlib
import json
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
NODE = "/opt/homebrew/opt/node@22/bin/node"
VARIANTS = [b"\xff", b"\xc0\xaf", b"\xe2\x82", b"\xed\xa0\x80", b"\xf0\x80\x80\x80"]
FIXTURES = ROOT / "rust/tools/tests/fixtures"


def digest(data):
    return hashlib.sha256(data).hexdigest()


def result(argv, cwd):
    process = subprocess.run(argv, cwd=cwd, capture_output=True, timeout=30)
    return process.returncode, process.stdout, process.stderr


def described(output):
    return {"status": output[0], "stdout_bytes": len(output[1]),
            "stdout_sha256": digest(output[1]), "stderr_bytes": len(output[2]),
            "stderr_sha256": digest(output[2])}


def main():
    mode = sys.argv[1]
    assert mode in ("record", "verify")
    records = []
    FIXTURES.mkdir(parents=True, exist_ok=True)
    expected = None
    for raw in VARIANTS:
        command = [NODE, "scripts/extract-jargon.js", "--dry-run", raw]
        first = result(command, ROOT)
        assert first == result(command, ROOT), "original extractor does not replay"
        if expected is None:
            expected = first
        assert first == expected, "ignored original argument changed extractor output"
        row = {"tool": "extract-jargon", "raw_hex": raw.hex(), "original": described(first)}
        if mode == "verify":
            binary = ROOT / "rust/tools/target/release/krds-tools"
            actual = result([binary, "extract-jargon", "--dry-run", raw], ROOT)
            row["rust"] = described(actual)
            row["matched"] = actual == first
        records.append(row)
    if mode == "record":
        for name, data in [("raw-extractor.stdout", expected[1]), ("raw-extractor.stderr", expected[2])]:
            with (FIXTURES / name).open("xb") as file:
                file.write(data)
    else:
        assert (FIXTURES / "raw-extractor.stdout").read_bytes() == expected[1]
        assert (FIXTURES / "raw-extractor.stderr").read_bytes() == expected[2]

    owned = ROOT / "rust/build/raw-argv"
    owned.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=owned) as directory:
        fixture = Path(directory)
        script = fixture / "scripts/switch-ai-mode.sh"
        script.parent.mkdir()
        shutil.copyfile(ROOT / "scripts/switch-ai-mode.sh", script)
        assert digest(script.read_bytes()) == digest((ROOT / "scripts/switch-ai-mode.sh").read_bytes())
        for raw in VARIANTS:
            first = None
            for _ in range(2):
                env_file = fixture / ".env"
                env_file.unlink(missing_ok=True)
                current = result(["/bin/bash", script, raw], fixture)
                assert env_file.is_file() and env_file.read_bytes() == b""
                if first is None:
                    first = current
                assert first == current, "original switch does not replay"
            row = {"tool": "switch-ai-mode", "raw_hex": raw.hex(), "fixture_root": str(fixture),
                   "original": described(first), "env_created_empty": True}
            if mode == "verify":
                for binary, prefix in [
                    (ROOT / "rust/tools/target/release/krds-tools", "tools"),
                    (ROOT / "rust/native-support/target/release/krds-native-support", "support"),
                ]:
                    env_file.unlink(missing_ok=True)
                    actual = result([binary, "--root", fixture, "switch-ai-mode", raw], fixture)
                    created = env_file.is_file() and env_file.read_bytes() == b""
                    row[prefix] = described(actual)
                    row[prefix + "_matched"] = actual == first and created
            records.append(row)
    report = {"original_replay": "10/10 twice-repeated raw argv cases", "rows": records}
    if mode == "verify":
        report["passed"] = all(row.get("matched", row.get("tools_matched") and row.get("support_matched")) for row in records)
    destination = ROOT / f"rust/characterization/raw-argv-{mode}.json"
    with destination.open("x") as file:
        json.dump(report, file, ensure_ascii=False, indent=2)
        file.write("\n")
    print(json.dumps({"report": str(destination), "cases": len(records), "passed": report.get("passed", True)}))
    if not report.get("passed", True):
        raise SystemExit(1)


if __name__ == "__main__":
    main()
