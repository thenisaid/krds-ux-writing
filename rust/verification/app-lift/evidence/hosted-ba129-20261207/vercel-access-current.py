#!/usr/bin/env python3
"""Bind the current permitted Vercel observations without guessing a build cause."""
from pathlib import Path
import hashlib
import json

ROOT = Path(__file__).resolve().parents[5]
OUT = Path(__file__).resolve().parent
RAW = ROOT / "rust/build/hosted-ba12907-1"


def seal(path):
    data = path.read_bytes()
    return {"path": str(path.relative_to(ROOT)), "bytes": len(data),
            "sha256": hashlib.sha256(data).hexdigest()}


def main():
    target = OUT / "vercel-access-current-1.json"
    assert not target.exists(), "Refuse an existing observation"
    observations = {}
    for label in ("vercel-deployments-github-1", "vercel-github-state-1",
                  "vercel-current-dashboard-navigation-1"):
        path = RAW / (label + ".json")
        receipt = json.loads(path.read_bytes())
        assert receipt["exit"] == 0 and receipt["timed_out"] is False
        for row in receipt["streams"].values():
            actual = seal(Path(row["path"]))
            assert actual["bytes"] == row["bytes"] and actual["sha256"] == row["sha256"]
        observations[label] = {"receipt": seal(path), "command": receipt["command"],
                               "streams": receipt["streams"]}
    deployments = json.loads((RAW / "vercel-deployments-github-1.stdout").read_bytes())
    assert len(deployments) == 1 and deployments[0]["id"] == 8340964127
    assert deployments[0]["sha"] == "ba129077b9572ee94983487795f2b9e54a6b5ff1"
    statuses = json.loads((RAW / "vercel-github-state-1.stdout").read_bytes())
    assert statuses[0]["state"] == "failure"
    navigation = json.loads((RAW / "vercel-current-dashboard-navigation-1.stdout").read_bytes())
    assert navigation["ok"] is True
    assert navigation["result"]["url"] == "http://secinfo.hmg-corp.io/webfilter_block.html"
    scripts = json.loads((ROOT / "package.json").read_bytes())["scripts"]
    aliases = {name: scripts[name] for name in ("verciel-build", "vercel-build")}
    assert aliases["verciel-build"] == aliases["vercel-build"]
    result = {
        "schema": "krds/vercel-permitted-access@1",
        "head": deployments[0]["sha"], "deployment": deployments[0]["id"],
        "user_error_verbatim": 'Command "npm run verciel-build" exited with 1',
        "scripts": aliases, "github_state": statuses[0]["state"],
        "github_description": statuses[0]["description"],
        "requested_dashboard": observations["vercel-current-dashboard-navigation-1"]["command"],
        "actual_url": navigation["result"]["url"], "actual_title": navigation["result"]["title"],
        "first_internal_build_error_available": False,
        "build_failure_cause_identified": False,
        "observations": observations,
        "qualification": "GitHub reports a failed preview and a log-inspection command; current ordinary browser navigation reaches the enterprise filter. No account, authentication, filter, dashboard setting or provider change was made. Independent migration qualification continues."
    }
    target.open("x").write(json.dumps(result, ensure_ascii=False, indent=2) + "\n")
    print(json.dumps(seal(target)))


if __name__ == "__main__":
    main()
