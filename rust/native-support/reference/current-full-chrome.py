"""Recheck the final native executable without replacing the twelve-pair evidence."""
from importlib.util import module_from_spec, spec_from_file_location
import hashlib
import json
import os
from pathlib import Path

here = Path(__file__).resolve().parent
spec = spec_from_file_location("full_chrome", here / "full-python-chrome.py")
full = module_from_spec(spec)
spec.loader.exec_module(full)
run = full.RUN
env = {
    **os.environ,
    "PLAYWRIGHT_BROWSERS_PATH": str(here / "playwright-browsers"),
    "KRDS_REAL_CHROMIUM": str(full.CHROMIUM),
    "KRDS_CHROMIUM_EXECUTABLE": str(full.LAUNCHER),
    "TMPDIR": str(run / "profiles"),
    "PYTHON_COLORS": "0",
}
if not env.get("KRDS_REJECT_PROXY", "").startswith("127.0.0.1:"):
    raise RuntimeError("Local reject proxy missing")
before = {
    "site": full.hashes(run / "site"),
    "extension": full.hashes(run / "extension"),
    "source_sha256": hashlib.sha256(full.ORIGINAL.read_bytes()).hexdigest(),
    "native_sha256": hashlib.sha256(full.NATIVE.read_bytes()).hexdigest(),
}
owned = full.server(run / "site", "chrome-followup-current-product")
try:
    pair = full.run_pair("chrome-followup-current-success", run / "extension", env)
finally:
    full.stop_server(owned)
after = {
    "site": full.hashes(run / "site"),
    "extension": full.hashes(run / "extension"),
    "source_sha256": hashlib.sha256(full.ORIGINAL.read_bytes()).hexdigest(),
    "native_sha256": hashlib.sha256(full.NATIVE.read_bytes()).hexdigest(),
}
result = {
    "pairs": 1,
    "exact_pairs": int(all(pair[k] for k in ["stdout_exact", "stderr_exact", "status_exact"])),
    "artifacts_unchanged": before == after,
    "consumed": before,
    "record": pair,
}
(full.EVIDENCE / "chrome-followup-current-full-python-pair.json").write_text(
    json.dumps(result, ensure_ascii=False, indent=2) + "\n"
)
print(json.dumps({k: result[k] for k in ["pairs", "exact_pairs", "artifacts_unchanged"]}, indent=2))
assert result["artifacts_unchanged"] and result["exact_pairs"] == 1
assert pair["original"]["status"] == pair["native"]["status"] == 0
assert not pair["original"]["stderr"] and not pair["native"]["stderr"]
