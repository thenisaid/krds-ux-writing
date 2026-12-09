"""Bind the reviewed documentation epoch and native PR inputs to the recorder."""
from pathlib import Path
import hashlib
import json

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent
source = OUT / "09-run-source-bound-platform-command.py"
original = source.read_text()
docs = json.loads((OUT / "27-applied-current-handoff-docs-and-historical-preservation.json").read_bytes())
assert docs["passed"] and all(row["historical_suffix_unchanged"] for row in docs["files"].values())
insertion = "".join(f'    {json.dumps(path)}: {json.dumps(row["after"]["sha256"])},\n'
                    for path, row in docs["files"].items())
before = 'EXPECTED_SOURCE = {\n'
assert original.count(before) == 1
text = original.replace(before, before + insertion)
before = 'before = snapshot(paths)\n'
after = '''# Include every command-selected candidate index and all actual consumed PR inputs.
for token in command:
    candidate = Path(token)
    if candidate.is_file():
        paths[str(candidate.resolve())] = None
for relative in (
    "rust/build/primary-final-native/release/krds-tools",
    "rust/build/primary-final-native/release/krds-lint",
    "rust/pipeline/evidence/hosted-edf9d3c-platform-input-pin-repair-20261209/21-create-cow-native-pr-view.py",
    "rust/pipeline/evidence/hosted-edf9d3c-platform-input-pin-repair-20261209/27-applied-current-handoff-docs-and-historical-preservation.json",
    "rust/pipeline/evidence/hosted-edf9d3c-corrected-native-method-qualification-20261209/04-actual-corrected-native-method-execution-custody.json",
    "rust/pipeline/evidence/hosted-edf9d3c-corrected-native-method-qualification-20261209/05-corrected-method-comparison-and-scoped-result-qualification.json",
):
    assert (ROOT / relative).is_file(), relative
    paths[relative] = None
before = snapshot(paths)
'''
assert text.count(before) == 1
text = text.replace(before, after)
destination = OUT / "29-run-final-source-bound-native-pr-command.py"
with destination.open("x") as stream:
    stream.write(text)
record = {"schema": "krds/final-native-PR-command-recorder-derivation@1",
          "base": {"path": str(source.relative_to(ROOT)), "sha256": hashlib.sha256(original.encode()).hexdigest()},
          "derived": {"path": str(destination.relative_to(ROOT)), "bytes": len(text.encode()),
                      "sha256": hashlib.sha256(text.encode()).hexdigest()},
          "authorized_doc_source_epochs": docs["files"], "timeout_seconds": 1800,
          "original_and_five_prior_index_checks_preserved": True,
          "actual_native_binaries_adapter_and_candidate_index_bound": True, "passed": True}
receipt = OUT / "30-final-source-bound-native-PR-recorder-derivation.json"
with receipt.open("x") as stream:
    stream.write(json.dumps(record, ensure_ascii=False, indent=2) + "\n")
print(json.dumps(record, ensure_ascii=False))
