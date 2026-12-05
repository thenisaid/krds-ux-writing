"""Generate raw input descriptions, never expected product responses."""
import json
from pathlib import Path

root = Path(__file__).resolve().parents[2]
rows = []
for platform in ["native", "vercel", "cloudflare"]:
    bodies = []
    for depth in [64, 512, 2048, 8192, 16384, 32768]:
        nested = "[" * depth + "null" + "]" * depth
        bodies += [f'{{"padding":{nested}}}', f'{{"padding":{nested},"padding":2}}']
    nested = "[" * 8192 + "null" + "]" * 8192
    base = {"agencyName": "공공기관 😀", "agencyType": "지방자치단체", "samples": ["실제 안내문 😀"]}
    for key in ["agencyName", "agencyType", "mode", "samples", "screenType", "toneTarget", "taskBrief", "padding"]:
        fields = {name: json.dumps(value, ensure_ascii=False) for name, value in base.items()}
        fields[key] = nested
        bodies.append("{" + ",".join(json.dumps(name) + ":" + value for name, value in fields.items()) + "}")
    fields = {name: json.dumps(value, ensure_ascii=False) for name, value in base.items()}
    fields["samples"] = f'[{nested},"실제 안내문 😀"]'
    bodies += ["{" + ",".join(json.dumps(name) + ":" + value for name, value in fields.items()) + "}",
               f'{{"padding":{nested}', nested, f'{{"padding":{nested},}}',
               '{"agencyName":{"$utf16":[65]}}', '{"agencyName":{"$object16":[["name","A"]]}}']
    for body in bodies:
        rows.append({"fn": "deepScenario", "args": [{"platform": platform, "input": {
            "kind": "http", "request": {"method": "POST", "path": "/api/generate",
                                          "headers": {"origin": "http://localhost:8300"}, "body": body}}}]})
rows += [{"fn": "deepScenario", "args": [None]}, {"fn": "deepScenario", "args": [{"platform": "unknown"}]}]
destination = root / "rust/characterization/deep-json-inputs.jsonl"
with destination.open("x") as file:
    for row in rows:
        file.write(json.dumps(row, ensure_ascii=False, separators=(",", ":")) + "\n")
print(json.dumps({"cases": len(rows), "destination": str(destination)}))
