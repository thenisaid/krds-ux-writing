"""Preserve current hosting failures, candidate inputs and ordinary log access."""
from datetime import datetime, timezone
from pathlib import Path
import hashlib
import json
import os
import shutil
import stat
import subprocess
import time
import zipfile

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent
HEAD = "edf9d3cbad2c2b4ff037597f7167af57dcf364ff"
PIN = ROOT / "rust/pipeline/evidence/hosted-edf9d3c-platform-input-pin-repair-20261209"
METHOD = ROOT / "rust/pipeline/evidence/hosted-edf9d3c-native-method-repair-20261209"
RECOVERY = Path("/Users/7457948/Library/Application Support/orca/agent-session-attachments/a88bf3b5-e651-43cd-8849-40336da3c03b/krds-final-cache-and-storage-recovery-20261209.zip")


def seal(path):
    info = path.lstat()
    assert stat.S_ISREG(info.st_mode), str(path)
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return {"bytes": info.st_size, "sha256": digest.hexdigest(), "mode": stat.S_IMODE(info.st_mode)}


def bind(path):
    return {"path": str(path), **seal(path)}


def run(label, argv, timeout=30):
    before = time.monotonic()
    timed_out = False
    try:
        result = subprocess.run(argv, cwd=ROOT, capture_output=True, timeout=timeout)
        code, stdout, stderr = result.returncode, result.stdout, result.stderr
    except subprocess.TimeoutExpired as error:
        code, stdout, stderr, timed_out = None, error.stdout or b"", error.stderr or b"", True
    streams = {}
    for suffix, data in (("stdout", stdout), ("stderr", stderr)):
        path = OUT / (label + "." + suffix)
        with path.open("xb") as stream:
            stream.write(data)
        streams[suffix] = bind(path)
    receipt = {"argv": argv, "exit_code": code, "timed_out": timed_out,
               "elapsed_seconds": time.monotonic() - before, "streams": streams}
    return receipt, stdout


assert subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT).decode().strip() == HEAD
baseline = json.loads((METHOD / "00-before-functional-source-originals-five-indices-and-first-failures.json").read_bytes())
indices = {row["path"]: {key: row[key] for key in ("bytes", "sha256", "mode")}
           for row in baseline["five_existing_indices_before"].values()}
paths = {*baseline["original_178_before"], *indices,
         "rust/server-rs/src/port.rs", "rust/generation-core/tests/json_records.rs",
         "rust/generation-core/tests/shipped/src/json_records.rs", "rust/pipeline/src/upstream_platform.rs",
         "rust/HANDOFF.md", "rust/MAP.md", "vercel.json",
         "rust/default-build/bootstrap-loader.mjs", "rust/default-build/bootstrap/bootstrap-manifest.json",
         "rust/default-build/bootstrap/krds-build-bootstrap-linux-x64"}
before = {name: seal(ROOT / name) for name in paths}
for name, expected in {**baseline["original_178_before"], **indices}.items():
    assert before[name] == expected, name
recovery = bind(RECOVERY)
assert recovery["bytes"] == 18991324
assert recovery["sha256"] == "4e3135d678532210728eea3408772f6ae6f8405597282a2435d53678b0f4830a"
with zipfile.ZipFile(RECOVERY) as archive:
    assert archive.testzip() is None
    recovery_binding = json.loads(archive.read("binding.json"))
archive_path = PIN / "01-exact-edf-official-platform-artifact.zip.asset"
assert seal(archive_path)["sha256"] == "840db344e92d8bdadf8b0712420f0724850b12ac74cd2f7531356b3db6931695"
old = json.loads((PIN / "01-exact-edf-platform-runtime-successes-and-stale-pin-failure-custody.json").read_bytes())
assert old["head"] == HEAD and old["publisher_digest_verified"] and old["file_count"] == 311
assert old["passed"] and old["workerd_not_executed_by_these_failed_steps"]
for row in old["all_physical_entries"]:
    physical = row["physical"]
    assert seal(ROOT / physical["path"]) == {key: physical[key] for key in ("bytes", "sha256", "mode")}
checks, check_bytes = run("01-exact-public-parent-checks", ["gh", "run", "view", "48133779694", "--repo", "thenisaid/krds-ux-writing", "--json", "headSha,status,conclusion,jobs"])
assert checks["exit_code"] == 0 and json.loads(check_bytes)["headSha"] == HEAD
status, status_bytes = run("01-exact-public-parent-status", ["gh", "api", "repos/thenisaid/krds-ux-writing/commits/" + HEAD + "/status"])
assert status["exit_code"] == 0
vercel = next(row for row in json.loads(status_bytes)["statuses"] if row["context"] == "Vercel")
deployment = "dpl_E3DrgKCssYuqZ6NctP6w13h4pVvL"
assert deployment.removeprefix("dpl_") in vercel["target_url"]
access, access_body = run("01-current-preview-build-events-access", ["curl", "--fail-with-body", "--silent", "--show-error", "--max-time", "20", "https://api.vercel.com/v3/deployments/" + deployment + "/events?builds=1"], timeout=25)
cli = shutil.which("vercel")
if cli:
    cli_access, _ = run("01-current-preview-existing-CLI-access", [cli, "inspect", deployment, "--logs"], timeout=25)
else:
    cli_access = {"existing_CLI_installed": False, "installed_or_account_configuration_changed": False}
after = {name: seal(ROOT / name) for name in paths}
assert before == after and bind(RECOVERY) == recovery
report = {"schema": "krds/current-hosting-failure-input-and-access-observation@1",
          "recorded_utc": datetime.now(timezone.utc).isoformat(), "public_parent": HEAD,
          "checks": checks, "public_preview_status": status, "preview_deployment": deployment,
          "preview_status": {key: vercel[key] for key in ("state", "description", "target_url")},
          "current_preview_build_events_request": access, "existing_CLI_access": cli_access,
          "retained_old_platform_custody": bind(PIN / "01-exact-edf-platform-runtime-successes-and-stale-pin-failure-custody.json"),
          "retained_archive": bind(archive_path), "retained_old_runtime_results": old["runtime_results"],
          "old_three_Vercel_runtime_comparisons_passed": True,
          "old_Rust_gate_rejected_previous_manifest_pin_after_Vercel_comparison": True,
          "old_workerd_not_executed_by_these_failed_steps": True,
          "candidate_original_and_five_index_before": before, "candidate_original_and_five_index_after": after,
          "all_protected_bytes_and_modes_unchanged": True,
          "owner_completed_recovery_archive": recovery, "owner_completed_recovery_binding": recovery_binding,
          "cleanup_repeated": False, "user_reports_preview_diagnostic_JSON_not_visible": True,
          "same_preview_JSON_requested_again": False,
          "older_preview_config_byte_error_assumed_to_apply_to_current_preview": False,
          "current_preview_or_Cloudflare_runtime_qualified": False}
path = OUT / "01-current-hosting-failures-candidate-inputs-and-access-boundaries.json"
with path.open("x") as stream:
    stream.write(json.dumps(report, ensure_ascii=False, indent=2) + "\n")
print(json.dumps({"receipt": bind(path), "preview_state": vercel["state"],
                  "preview_logs_request_exit": access["exit_code"], "preview_logs_request_timed_out": access["timed_out"],
                  "all_protected_bytes_and_modes_unchanged": True,
                  "retained_Vercel_runtime_successes": len(old["runtime_results"]), "retained_workerd_not_executed": True}))
