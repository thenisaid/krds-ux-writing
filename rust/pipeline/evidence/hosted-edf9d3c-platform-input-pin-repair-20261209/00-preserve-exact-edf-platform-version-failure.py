"""Preserve the exact EDF runtime successes and subsequent stale-pin failures."""
from datetime import datetime, timezone
from pathlib import Path, PurePosixPath
import hashlib
import json
import os
import stat
import zipfile

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent
BUILD = ROOT / "rust/build/hosted-a7623c0-1"
OLD_SOURCE = ROOT / "rust/pipeline/src/upstream_platform.rs"
EXPECTED_ARCHIVE = "840db344e92d8bdadf8b0712420f0724850b12ac74cd2f7531356b3db6931695"
EXPECTED_OLD_SOURCE = "dc6ff0ae93d6147b4ac452929decbeafc263b8d6e2ca4df86b79bdfeff8fa327"
REVIEWED_MANIFEST = "7e727f17249d73fd018ef4e790844951816f0e751ef371d76813f0dc6297dec0"
PREVIOUS_MANIFEST = "3e7bc92314724778c9587aa209d8beaf9d5aacb7d9994ec7fe547d707324beae"


def identity(path):
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return {"bytes": path.stat().st_size, "sha256": digest.hexdigest(),
            "mode": stat.S_IMODE(path.stat().st_mode)}


def binding(path):
    return {"path": str(path.relative_to(ROOT)), **identity(path)}


archive = BUILD / "73-current-edf-official-platform-artifact-1.stdout"
download = BUILD / "73-current-edf-official-platform-artifact-1.json"
log = BUILD / "74-current-edf-official-platform-full-job-log-1.stdout"
log_receipt = BUILD / "74-current-edf-official-platform-full-job-log-1.json"
report = OUT / "01-exact-edf-platform-runtime-successes-and-stale-pin-failure-custody.json"
assert not report.exists()
assert identity(archive)["sha256"] == EXPECTED_ARCHIVE
assert identity(OLD_SOURCE)["sha256"] == EXPECTED_OLD_SOURCE
for receipt in (download, log_receipt):
    command = json.loads(receipt.read_text())
    assert command["exit_code"] == 0 and not command["timed_out"]
source_before = binding(OLD_SOURCE)
archive_before = binding(archive)
with (OUT / "01-original-edf-upstream-platform.rs.asset").open("xb") as stream:
    stream.write(OLD_SOURCE.read_bytes())
with (OUT / "01-exact-edf-official-platform-job.log.asset").open("xb") as stream:
    stream.write(log.read_bytes())
archive_copy = OUT / "01-exact-edf-official-platform-artifact.zip.asset"
with archive.open("rb") as source, archive_copy.open("xb") as target:
    for chunk in iter(lambda: source.read(1024 * 1024), b""):
        target.write(chunk)
assert identity(archive_copy) == identity(archive)
dest = OUT / "01-exact-edf-official-platform-artifact"
assert not dest.exists()
entries = []
runtime_results = []
with zipfile.ZipFile(archive) as zip_source:
    infos = zip_source.infolist()
    assert len(infos) == len({entry.filename for entry in infos})
    for entry in infos:
        relative = PurePosixPath(entry.filename)
        assert not relative.is_absolute() and ".." not in relative.parts
        assert stat.S_IFMT(entry.external_attr >> 16) in (0, stat.S_IFREG, stat.S_IFDIR)
        path = dest.joinpath(*relative.parts)
        if entry.is_dir():
            path.mkdir(parents=True, exist_ok=True)
            continue
        raw = zip_source.read(entry)
        assert len(raw) == entry.file_size
        path.parent.mkdir(parents=True, exist_ok=True)
        with path.open("xb") as stream:
            stream.write(raw)
        os.chmod(path, stat.S_IMODE(entry.external_attr >> 16) or 0o644)
        observed = binding(path)
        assert observed["sha256"] == hashlib.sha256(raw).hexdigest()
        entries.append({"entry": entry.filename, "CRC32": entry.CRC,
                        "ZIP_external_attributes": entry.external_attr, "physical": observed})
        if entry.filename.startswith("pipeline/target/ci/") and entry.filename.endswith("runtime.json"):
            value = json.loads(raw)
            native = value["upstream"]["native_before"]
            assert value["passed"] and not value["failures"]
            assert native == value["upstream"]["native_after"]
            assert value["upstream"]["source_before"] == value["upstream"]["source_after"]
            assert native["bootstrap"]["sha256"] == REVIEWED_MANIFEST
            assert native["vercel"]["sha256"] == "38531a84249e653db4d3bb6d22c90af845685995015e9f10ee666b00ee4bcec3"
            assert value["artifact"]["originalRuntimeFallbacks"] == 0
            scope = entry.filename.rsplit("/", 1)[0]
            commands = json.loads(zip_source.read(scope + "/commands.json"))
            runtime_event = commands["events"][-1]
            assert runtime_event["exit_code"] == 0 and not runtime_event["timed_out"]
            runtime_results.append({
                "receipt": observed, "native_bootstrap": native["bootstrap"], "native_vercel": native["vercel"],
                "actual_runtime_command": runtime_event, "passed": True,
                "original_and_supplement_case_count": len(value["cases"]), "explicit_skips": value["skipped"],
                "upstream_fixtures": len(value["upstream_cases"]), "upstream_requests": value["upstream"]["planned_requests"],
                "originalRuntimeFallbacks": 0,
                "first_following_pipeline_error": "the approved native builder or sealed package input version differs",
                "following_pipeline_process_exit": 2,
                "old_guard_manifest": PREVIOUS_MANIFEST, "observed_reviewed_manifest": REVIEWED_MANIFEST,
                "workerd_execution_reached": False,
            })
assert len(runtime_results) == 3
assert log.read_text().count("the approved native builder or sealed package input version differs") == 3
baseline_path = ROOT / "rust/pipeline/evidence/hosted-edf9d3c-native-method-repair-20261209/00-before-functional-source-originals-five-indices-and-first-failures.json"
baseline = json.loads(baseline_path.read_text())
protected = {path: identity(ROOT / path) for path in baseline["protected_404_before"]
             if path not in baseline["source_before"]}
original = {path: identity(ROOT / path) for path in baseline["original_178_before"]}
indices = {name: {"path": row["path"], **identity(Path(row["path"]))}
           for name, row in baseline["five_existing_indices_before"].items()}
assert protected == {path: row for path, row in baseline["protected_404_before"].items()
                     if path not in baseline["source_before"]}
assert original == baseline["original_178_before"]
assert indices == baseline["five_existing_indices_before"]
record = {
    "schema": "krds/exact-edf-platform-stale-pin-failure-custody@1", "recorded_utc": datetime.now(timezone.utc).isoformat(),
    "head": "edf9d3cbad2c2b4ff037597f7167af57dcf364ff", "run_id": 48133779694, "job_id": 147716723068,
    "GitHub_checkout_merge_commit": "b40589cd268d436a03499a71083db8bf555fe080",
    "GitHub_checkout_and_published_HEAD_tree": "0b50e7547525da3a6668ee9b987bd73e8759a891",
    "artifact_id": 16202062913, "publisher_digest_verified": True, "download_receipt": binding(download),
    "log_receipt": binding(log_receipt), "retained_archive": binding(archive_copy), "retained_log": binding(OUT / "01-exact-edf-official-platform-job.log.asset"),
    "archive_before": archive_before, "archive_after": binding(archive),
    "pipeline_source_before": source_before, "pipeline_source_after": binding(OLD_SOURCE),
    "all_physical_entries": entries, "file_count": len(entries), "runtime_results": runtime_results,
    "all_other_protected_inputs": protected, "original_178": original, "five_indices": indices,
    "pipeline_three_steps_remain_failed": True, "workerd_not_executed_by_these_failed_steps": True,
    "historical_24_skips_or_external_preview_qualified": False,
    "passed": archive_before == binding(archive) and source_before == binding(OLD_SOURCE),
}
with report.open("x") as stream:
    stream.write(json.dumps(record, ensure_ascii=False, indent=2) + "\n")
print(json.dumps({"receipt": binding(report), "passed": record["passed"],
                  "file_count": len(entries), "successful_Vercel_runtime_reports_before_stale_pin_refusal": 3}))
