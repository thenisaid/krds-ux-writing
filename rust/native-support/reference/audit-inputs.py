"""Audit only public source/data and the owned characterization artifacts."""
import hashlib
import json
from pathlib import Path

here = Path(__file__).resolve().parent
root = here.parents[2]
expected = json.loads((here / "original-sha256.json").read_text())
originals = {}
for name, digest in expected.items():
    originals[name] = {
        "sha256": digest,
        "product_unchanged": hashlib.sha256((root / name).read_bytes()).hexdigest() == digest,
        "reference_identical": hashlib.sha256((here / "original" / name).read_bytes()).hexdigest() == digest,
    }
proofs = {}
for unit in ["owl", "switch", "chrome", "owl-json", "owl-error"]:
    crate = here.parent / "proof" / f"{unit}-rs"
    records = [json.loads(line) for line in (crate / "cases.jsonl").read_text().splitlines()]
    proofs[unit] = {
        "records": len(records),
        "cases_sha256": hashlib.sha256((crate / "cases.jsonl").read_bytes()).hexdigest(),
        "gate_passed": (crate / ("gate.log" if unit in ["owl-json", "owl-error"] else "followup-gate.log")).read_text().endswith("Gate passed.\n"),
        "diff": json.loads((crate / ("diff.json" if unit in ["owl-json", "owl-error"] else "followup-diff.json")).read_text()),
    }
switch_records = [json.loads(line) for line in (here.parent / "proof/switch-rs/cases.jsonl").read_text().splitlines()]
proofs["switch"]["argv_steps"] = sum(len(case["args"][0].get("steps", [[]])) for case in switch_records)
result = {"originals": originals, "proofs": proofs,
          "lockfiles": [str(p.relative_to(here.parent)) for p in [here.parent / "Cargo.lock", *(here.parent / "proof").glob("*/Cargo.lock")]]}
(here.parent / "evidence/followup-input-audit-details.json").write_text(json.dumps(result, indent=2) + "\n")
print(json.dumps({"unchanged_originals": sum(v["product_unchanged"] for v in originals.values()),
                  "identical_reference_copies": sum(v["reference_identical"] for v in originals.values()),
                  "gated_proofs": sum(v["gate_passed"] for v in proofs.values()),
                  "records": {key: value["records"] for key, value in proofs.items()},
                  "switch_argv_steps": proofs["switch"]["argv_steps"],
                  "lockfiles": len(result["lockfiles"])}, indent=2))
assert all(v["product_unchanged"] and v["reference_identical"] for v in originals.values())
assert all(v["gate_passed"] and v["diff"]["passed"] == v["records"] for v in proofs.values())
assert len(result["lockfiles"]) == 6
