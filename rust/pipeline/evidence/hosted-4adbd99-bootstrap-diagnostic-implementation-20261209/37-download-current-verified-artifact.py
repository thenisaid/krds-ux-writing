"""Download each exact-head artifact once and verify its publisher digest."""
from datetime import datetime, timezone
from pathlib import Path
import hashlib
import json
import os
import stat
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent
CURRENT = ROOT / "rust/pipeline/evidence/hosted-238f5bc-current-host-qualification-20261209"
HEAD = "238f5bcae0541d854570bab78f5cdd2c198842a3"
RUN = 48114476408
artifact_id = int(sys.argv[1])
metadata_path = ROOT / sys.argv[2]
publisher = json.loads(metadata_path.read_bytes())
artifact = next(row for row in publisher["artifacts"] if row["id"] == artifact_id)
assert artifact["workflow_run"]["id"] == RUN and artifact["workflow_run"]["head_sha"] == HEAD
assert not artifact["expired"] and artifact["digest"].startswith("sha256:")


def seal(path):
    raw = path.read_bytes()
    return {"bytes": len(raw), "sha256": hashlib.sha256(raw).hexdigest(),
            "mode": stat.S_IMODE(path.stat().st_mode)}


def binding(path):
    return {"path": str(path.relative_to(ROOT)), **seal(path)}


CURRENT.mkdir(exist_ok=True)
target = CURRENT / "archives"
target.mkdir(exist_ok=True)
archive = target / (str(artifact_id) + ".zip")
stderr = target / (str(artifact_id) + ".download.stderr")
command = ["gh", "api", "repos/thenisaid/krds-ux-writing/actions/artifacts/" + str(artifact_id) + "/zip"]
started = datetime.now(timezone.utc).isoformat()
assert not archive.exists() and not stderr.exists()
with archive.open("xb") as output, stderr.open("xb") as errors:
    result = subprocess.run(command, cwd=ROOT, env={**os.environ, "GIT_OPTIONAL_LOCKS": "0"},
                            stdout=output, stderr=errors, timeout=900, check=False)
archive_seal = seal(archive)
verified = result.returncode == 0 and archive_seal["sha256"] == artifact["digest"][7:]
record = {"schema": "krds/exact-current-publisher-artifact-custody@1",
          "head": HEAD, "run_id": RUN, "artifact": artifact,
          "publisher_metadata": binding(metadata_path), "command": command,
          "started_utc": started, "finished_utc": datetime.now(timezone.utc).isoformat(),
          "exit_code": result.returncode, "archive": binding(archive),
          "stderr": binding(stderr), "publisher_SHA256_verified": verified,
          "downloaded_once_without_replacing_any_existing_archive": True,
          "archive_size_matches_metadata": archive_seal["bytes"] == artifact["size_in_bytes"],
          "artifact_runtime_or_full_current_head_qualification_claimed": False}
receipt = target / (str(artifact_id) + ".download.json")
receipt.open("x").write(json.dumps(record, ensure_ascii=False, indent=2) + "\n")
print(json.dumps({"receipt": binding(receipt), "archive": binding(archive),
                  "publisher_SHA256_verified": verified, "exit_code": result.returncode}))
raise SystemExit(0 if verified else 1)
