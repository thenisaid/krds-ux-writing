"""Keep the native PR selection/delta checks intact while sharing immutable objects."""
from pathlib import Path
import hashlib
import json

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent
BUILD = ROOT / "rust/build/hosted-a7623c0-1"
source = BUILD / "candidate-current-upstream-pr-lint.py"
text = source.read_text()
edits = {
    "import tempfile\n": "import tempfile\nimport runpy\n",
    'BASE = "fd6490132f27a103f29da14e9f5c610231de6669"':
        'BASE = "fd6490132f27a103f29da14e9f5c610231de6669"\nCOW = runpy.run_path(str(ROOT / "rust/pipeline/evidence/hosted-edf9d3c-platform-input-pin-repair-20261209/21-create-cow-native-pr-view.py"))',
    '        git("init", "--quiet", str(source))':
        '        git("init", "--quiet", str(source))\n        object_store = COW["share_objects"](ROOT, source)',
    '        git("checkout", "--quiet", "--detach", frozen, cwd=source)':
        '        candidate_checkout = COW["checkout"](ROOT, source, frozen)',
    '"selection_matches": True, "selected": len(paths), "gate_exit": gate.returncode,':
        '"selection_matches": True, "selected": len(paths), "gate_exit": gate.returncode,\n                  "read_only_shared_objects": object_store, "complete_candidate_checkout": candidate_checkout,',
}
for before, after in edits.items():
    assert text.count(before) == 1, before
    text = text.replace(before, after)
path = BUILD / "candidate-native-method-provider-pin-pr-lint-cow-12.py"
with path.open("x") as stream:
    stream.write(text)
with (OUT / "23-cow-native-pr-adapter.py.asset").open("x") as stream:
    stream.write(text)
print(json.dumps({"original_adapter": str(source.relative_to(ROOT)),
                  "original_sha256": hashlib.sha256(source.read_bytes()).hexdigest(),
                  "derived_adapter": str(path.relative_to(ROOT)), "bytes": path.stat().st_size,
                  "derived_sha256": hashlib.sha256(path.read_bytes()).hexdigest(),
                  "native_selection_delta_and_per_file_checks_changed": False}))
