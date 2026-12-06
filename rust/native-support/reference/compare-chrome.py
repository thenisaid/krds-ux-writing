"""Compare real headed native and reference flows on the same final Rust bundle."""
import hashlib
import json
import os
from pathlib import Path
import subprocess

here = Path(__file__).resolve().parent
support = here.parent
root = support.parent.parent
evidence = support / "evidence"
binary = support / "target/release/krds-native-support"


def bundle_hashes():
    extension = root / "rust/extension/dist"
    site = root / "rust/dist/site"
    return {
        "extension": {
            str(p.relative_to(extension)): hashlib.sha256(p.read_bytes()).hexdigest()
            for p in sorted(extension.rglob("*")) if p.is_file()
        },
        "site": {
            name: hashlib.sha256((site / name).read_bytes()).hexdigest()
            for name in ["lint.html", "wasm/boot.js", "wasm/krds_web.js", "wasm/krds_web_bg.wasm"]
        },
    }


before = bundle_hashes()
(evidence / "browser-bundle-before.json").write_text(json.dumps(before, indent=2) + "\n")
native = subprocess.run(
    [str(binary), "--root", str(root), "verify-real-chrome"],
    capture_output=True,
    env={**os.environ, "KRDS_CHROME_EVIDENCE": str(evidence / "chrome-native-final"),
         "KRDS_CDP_TRACE": str(evidence / "cdp-native-final.log")},
)
reference = subprocess.run(["node", str(here / "chrome-playwright.mjs")], capture_output=True)
for name, output in [("chrome-native-final", native), ("chrome-playwright-consumed", reference)]:
    (evidence / f"{name}.stdout").write_bytes(output.stdout)
    (evidence / f"{name}.stderr").write_bytes(output.stderr)
after = bundle_hashes()
(evidence / "browser-bundle-final.json").write_text(json.dumps(after, indent=2) + "\n")
native_context = json.loads((evidence / "chrome-native-final/context-defaults.json").read_text())
reference_context = json.loads((evidence / "chrome-playwright/context-defaults.json").read_text())
result = {
    "bundle_unchanged_during_pair": before == after,
    "extension_files": len(after["extension"]),
    "site_inputs": len(after["site"]),
    "stdout_identical": native.stdout == reference.stdout,
    "stderr_identical": native.stderr == reference.stderr,
    "stderr_empty": native.stderr == reference.stderr == b"",
    "exit_identical": native.returncode == reference.returncode == 0,
    "context_defaults_identical": native_context == reference_context,
    "native_release_sha256": hashlib.sha256(binary.read_bytes()).hexdigest(),
}
(evidence / "chrome-pair.json").write_text(json.dumps(result, indent=2) + "\n")
print(json.dumps(result, indent=2))
raise SystemExit(not all(result[key] for key in [
    "bundle_unchanged_during_pair", "stdout_identical", "stderr_identical", "stderr_empty",
    "exit_identical", "context_defaults_identical",
]))
