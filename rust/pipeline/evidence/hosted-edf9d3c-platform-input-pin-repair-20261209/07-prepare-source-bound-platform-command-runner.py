"""Derive a separately versioned command recorder for the independent pipeline edit."""
from pathlib import Path
import hashlib
import json

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent
source = ROOT / "rust/pipeline/evidence/hosted-edf9d3c-native-method-repair-20261209/09-run-source-bound-method-command.py"
text = source.read_text()
edits = {
    'BASELINE = OUT / "00-before-functional-source-originals-five-indices-and-first-failures.json"':
        'BASELINE = ROOT / "rust/pipeline/evidence/hosted-edf9d3c-native-method-repair-20261209/00-before-functional-source-originals-five-indices-and-first-failures.json"',
    'EXPECTED_SOURCE = {': 'EXPECTED_SOURCE = {\n    "rust/pipeline/src/upstream_platform.rs": "3a6af14dfd7bede4ef07e67207b70785325164b8a435a9290e73b15f78d1707f",',
    'for crate in ("generation-core", "domain-core", "api-shared-rs", "server-rs")':
        'for crate in ("generation-core", "domain-core", "api-shared-rs", "server-rs", "pipeline", "default-build", "release", "web-product/tooling", "package", "research/platform-runner", "native-support/host-profiles")',
    'hosted-edf9d3c-native-method-core-1': 'hosted-edf9d3c-platform-pin-1',
    '("krds_generation_core-", "deep_json-", "json_records-")': '("krds_pipeline-",)',
    'krds/reviewed-raw-method-source-command@1': 'krds/reviewed-platform-pin-source-command@1',
}
for before, after in edits.items():
    assert text.count(before) == 1, before
    text = text.replace(before, after)
path = OUT / "08-run-source-bound-platform-command.py"
with path.open("x") as stream:
    stream.write(text)
print(json.dumps({"source": str(source.relative_to(ROOT)),
                  "source_sha256": hashlib.sha256(source.read_bytes()).hexdigest(),
                  "derived": str(path.relative_to(ROOT)), "bytes": path.stat().st_size,
                  "sha256": hashlib.sha256(path.read_bytes()).hexdigest()}))
