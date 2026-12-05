#!/usr/bin/env python3
"""Record unused byte environments using copied sources and local-only sinks."""
import base64
import hashlib
import http.client
import json
import re
import shutil
import socket
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
NODE = "/opt/homebrew/opt/node@22/bin/node"


def encoded(data):
    return base64.b64encode(data).decode()


def run_summary(script, fixture, raw, binary=None):
    summary = fixture / "summary"
    summary.unlink(missing_ok=True)
    environment = {b"PATH": b"/usr/bin:/bin", b"LC_ALL": b"C", b"GITHUB_STEP_SUMMARY": bytes(summary)}
    for name in re.findall(r"\$OUT_\w+", script.read_text()):
        environment[name[1:].encode()] = b"0"
    if raw:
        environment[b"KRDS_AUDIT_UNUSED"] = b"\xff"
        environment[b"KRDS_UNUSED_\xff"] = b"unused"
    command = ["/bin/bash", "--noprofile", "--norc", "-e", "-o", "pipefail", script]
    if binary:
        command = [binary, "--root", fixture, "ci-summary"]
    result = subprocess.run(command, cwd=fixture, env=environment, capture_output=True, timeout=10)
    return {"status": result.returncode, "stdout": encoded(result.stdout), "stderr": encoded(result.stderr),
            "summary": encoded(summary.read_bytes()) if summary.exists() else None}


def run_server(fixture, raw, port, binary=None):
    environment = {b"PATH": b"/usr/bin:/bin", b"LC_ALL": b"C", b"PORT": str(port).encode(),
                   b"ANTHROPIC_API_KEY": b"fixture-only", b"ANTHROPIC_BASE_URL": b"http://127.0.0.1:9",
                   b"OLLAMA_URL": b"", b"ALLOW_LAN_ACCESS": b"false", b"KRDS_ASSET_ROOT": bytes(fixture / "site")}
    if raw:
        environment[b"KRDS_AUDIT_UNUSED"] = b"\xff"
        environment[b"KRDS_UNUSED_\xff"] = b"unused"
    command = [NODE, fixture / "server.js"] if binary is None else [binary]
    process = subprocess.Popen(command, cwd=fixture, env=environment, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    responses = []
    try:
        for _ in range(100):
            if process.poll() is not None:
                break
            try:
                connection = http.client.HTTPConnection("127.0.0.1", port, timeout=1)
                connection.request("OPTIONS", "/api/generate")
                response = connection.getresponse()
                body = response.read()
                headers = {key.lower(): value for key, value in response.getheaders()
                           if key.lower() not in {"date", "connection", "keep-alive", "content-length", "transfer-encoding"}}
                responses.append({"method": "OPTIONS", "path": "/api/generate", "status": response.status,
                                  "headers": headers, "body": encoded(body)})
                connection.close()
                break
            except (OSError, http.client.HTTPException):
                time.sleep(0.02)
        if responses:
            connection = http.client.HTTPConnection("127.0.0.1", port, timeout=1)
            connection.request("GET", "/.env")
            response = connection.getresponse()
            body = response.read()
            headers = {key.lower(): value for key, value in response.getheaders()
                       if key.lower() not in {"date", "connection", "keep-alive", "content-length", "transfer-encoding"}}
            responses.append({"method": "GET", "path": "/.env", "status": response.status,
                              "headers": headers, "body": encoded(body)})
            connection.close()
    finally:
        if process.poll() is None:
            process.terminate()
        stdout, stderr = process.communicate(timeout=5)
    return {"stdout": encoded(stdout), "stderr": encoded(stderr), "responses": responses}


def main():
    mode = sys.argv[1]
    assert mode in {"record", "verify"}
    out = ROOT / "rust/characterization" / f"raw-env-{mode}.json"
    assert not out.exists()
    scratch = ROOT / "rust/build/raw-env"
    scratch.mkdir(parents=True, exist_ok=True)
    source = (ROOT / "rust/reference-workflows/krds-lint.yml").read_text()
    source = source[source.index("      - name: 워크플로우 요약 작성"):]
    source = source.split("        run: |", 1)[1]
    program = "\n".join(line[10:] if line.startswith("          ") else line for line in source.splitlines())
    program = re.sub(r"\$\{\{ steps\.([^.]+)\.outputs\.([^ ]+) \}\}",
                     lambda match: "$OUT_" + match[1].replace("-", "_") + "_" + match[2], program)
    rows = []
    summary_bytes = None
    with tempfile.TemporaryDirectory(dir=scratch) as directory:
        fixture = Path(directory)
        script = fixture / "summary.sh"
        script.write_text(program)
        for raw in (False, True):
            first = run_summary(script, fixture, raw)
            assert first == run_summary(script, fixture, raw), "original summary does not replay"
            assert first["status"] == 0
            contents = base64.b64decode(first["summary"])
            if summary_bytes is None:
                summary_bytes = contents
            assert contents == summary_bytes
            row = {"kind": "summary", "raw_environment": raw, "original": first}
            if mode == "verify":
                row["rust"] = run_summary(script, fixture, raw, ROOT / "rust/tools/target/release/krds-tools")
                row["matched"] = row["rust"] == first
            rows.append(row)

        server = fixture / "server.js"
        shutil.copyfile(ROOT / "server.js", server)
        (fixture / ".env").write_bytes(b"")
        (fixture / "site").mkdir()
        (fixture / "site/rust-assets.json").write_text("{}")
        with socket.socket() as reservation:
            reservation.bind(("127.0.0.1", 0))
            port = reservation.getsockname()[1]
        native = None
        if mode == "verify":
            native = fixture / "krds-server"
            shutil.copy2(ROOT / "rust/http-host/target/debug/krds-http-host", native)
        for raw in (False, True):
            first = run_server(fixture, raw, port)
            assert first == run_server(fixture, raw, port), "original server does not replay"
            assert len(first["responses"]) == 2 and first["responses"][0]["status"] == 204
            row = {"kind": "startup-http", "raw_environment": raw, "port": port, "original": first}
            if mode == "verify":
                row["rust"] = run_server(fixture, raw, port, native)
                row["matched"] = row["rust"] == first
            rows.append(row)
    if mode == "record":
        destination = ROOT / "rust/tools/tests/fixtures/raw-env-summary.md"
        with destination.open("xb") as file:
            file.write(summary_bytes)
    else:
        assert (ROOT / "rust/tools/tests/fixtures/raw-env-summary.md").read_bytes() == summary_bytes
    report = {"original_replay": "4/4 twice-repeated cases", "rows": rows,
              "inputs": {path: hashlib.sha256((ROOT / path).read_bytes()).hexdigest()
                         for path in ["server.js", "rust/reference-workflows/krds-lint.yml"]}}
    if mode == "verify":
        report["passed"] = all(row["matched"] for row in rows)
    out.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n")
    print(json.dumps({"report": str(out), "cases": len(rows), "passed": report.get("passed", True)}))
    if not report.get("passed", True):
        raise SystemExit(1)


if __name__ == "__main__":
    main()
