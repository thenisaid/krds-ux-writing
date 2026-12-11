"""Exact diagnostic comparisons; never rewrites a snapshot or a scenario."""
import json
import sys
from pathlib import Path


def differences(left, right, path="$", output=None):
    if output is None:
        output = []
    if type(left) is not type(right):
        output.append({"path": path, "original": left, "actual": right})
    elif isinstance(left, dict):
        for key in dict.fromkeys([*left, *right]):
            if key not in left or key not in right:
                output.append({"path": path + "." + key, "original": left.get(key),
                               "actual": right.get(key), "missing": key not in right})
            else:
                differences(left[key], right[key], path + "." + key, output)
    elif isinstance(left, list):
        if len(left) != len(right):
            output.append({"path": path + ".length", "original": len(left), "actual": len(right)})
        for index, (before, after) in enumerate(zip(left, right)):
            differences(before, after, path + "." + str(index), output)
    elif left != right:
        output.append({"path": path, "original": left, "actual": right})
    return output


root = Path(sys.argv[1])
selection = json.loads((Path(__file__).parent / "common-selection.json").read_text())
comparisons = [("original", "original-replay-a"), ("original-replay-a", "original-replay-b"),
               ("original", "rust"), ("original-replay-a", "rust")]
report = []
for before, after in comparisons:
    cases = []
    for name in selection:
        file = root / before / (name + ".json")
        target = root / after / file.name
        if not target.is_file():
            raise RuntimeError("Missing comparison snapshot: " + str(target))
        baseline = json.loads(file.read_text())
        actual = json.loads(target.read_text())
        delta = differences(baseline, actual)
        cases.append({"name": file.stem, "states": len(baseline), "differences": delta})
    report.append({"before": before, "after": after, "cases": cases})
    print(json.dumps({"before": before, "after": after, "cases": len(cases),
                      "states": sum(case["states"] for case in cases),
                      "failures": [{"name": case["name"], "differences": len(case["differences"]),
                                    "paths": [item["path"] for item in case["differences"][:4]]}
                                   for case in cases if case["differences"]]}, ensure_ascii=False))
(root / "exact-cross-comparison.json").write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n")
