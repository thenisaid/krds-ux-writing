#!/usr/bin/env python3
"""Retain exact qualified and failed hosted streams with their artifact custody."""
from pathlib import Path, PurePosixPath
import hashlib
import io
import json
import stat
import tarfile
import zipfile

ROOT = Path(__file__).resolve().parents[5]
OUT = Path(__file__).resolve().parent
BUILD = ROOT / "rust/build/hosted-ba12907-1"
HEAD = "ba129077b9572ee94983487795f2b9e54a6b5ff1"


def digest(raw):
    return hashlib.sha256(raw).hexdigest()


def file_seal(path):
    state = path.lstat()
    assert stat.S_ISREG(state.st_mode), path
    hasher = hashlib.sha256()
    with path.open("rb") as stream:
        while chunk := stream.read(1024 * 1024):
            hasher.update(chunk)
    return {"path": str(path.relative_to(ROOT)), "bytes": state.st_size, "sha256": hasher.hexdigest(), "mode": stat.S_IMODE(state.st_mode)}


def main():
    archive = OUT / "retained-observations.tar.gz"
    receipt = OUT / "retained-observations.json"
    assert not archive.exists() and not receipt.exists()
    artifacts = json.loads((BUILD / "artifacts-1.stdout").read_bytes())["artifacts"]
    selected = {
        "linux": ("linux-archive-2.stdout", "krds-linux-x64-", [
            "gates/gates.json", "app-lift/app-lift.json", "app-lift/lift-report.json",
            "app-lift/lift-tool-observation.json", "app-lift/lift-linux-profile-gate.json",
            "app-lift/lift-linux-coverage/composite-gate.json", "app-lift/lift-linux-coverage/coverage-sidecar.json",
            "original-coverage/original-coverage.json", "linux-byte-paths/linux-bytes.json",
            "container/container.json", "default-native/defaults-native.json"]),
        "mac": ("mac-proof-archive-1.stdout", "krds-macos-proofs-arm64-", [
            "gates.json", "reference-tests.json", "reference-vitest.json",
            "original-proof-inventory-before.json", "original-proof-inventory-after.json"]),
        "official": ("official-archive-1.stdout", "krds-official-platforms-linux-x64-", [
            "platform-checks/checks.json", "platform/platform.json", "platform/vercel-runtime.json",
            "platform/cloudflare-runtime.json", "default-platforms/defaults.json",
            "default-platforms/default-vercel-outer.json", "default-platforms/default-vercel-runtime.json",
            "default-platforms/default-cloudflare-runtime.json", "default-bootstrap/isolated-bootstrap.json",
            "default-bootstrap/bootstrap-vercel-runtime.json", "default-bootstrap/runtime-metadata-binding.json"]),
    }
    retained = []
    records = {}
    custody = []
    def append(bundle, name, raw, mode=0o644):
        info = tarfile.TarInfo(name)
        info.size = len(raw)
        info.mode = mode
        info.mtime = 0
        bundle.addfile(info, io.BytesIO(raw))
        retained.append({"member": name, "bytes": len(raw), "sha256": digest(raw), "mode": mode})
    with archive.open("xb") as output, tarfile.open(fileobj=output, mode="w:gz") as bundle:
        for kind, (filename, prefix, members) in selected.items():
            metadata = [a for a in artifacts if a["name"].startswith(prefix)]
            assert len(metadata) == 1
            metadata = metadata[0]
            assert metadata["workflow_run"]["head_sha"] == HEAD and metadata["workflow_run"]["id"] == 47768791533
            seal = file_seal(BUILD / filename)
            assert seal["sha256"] == metadata["digest"].removeprefix("sha256:")
            assert seal["bytes"] == metadata["size_in_bytes"]
            with zipfile.ZipFile(BUILD / filename) as source:
                names = source.namelist()
                assert len(names) == len(set(names)), "Ambiguous archive paths"
                for name in names:
                    path = PurePosixPath(name)
                    assert not path.is_absolute() and ".." not in path.parts and "\\" not in name and "\0" not in name
                custody.append({"kind": kind, "raw_archive": seal, "github_artifact": metadata, "entries": len(names), "artifact_name_checkout_revision_is_distinct_from_pr_head": True})
                for member in members:
                    info = source.getinfo(member)
                    mode = info.external_attr >> 16
                    assert not stat.S_ISLNK(mode) and not info.is_dir()
                    raw = source.read(info)
                    records[kind + "/" + member] = json.loads(raw)
                    append(bundle, kind + "/" + member, raw, stat.S_IMODE(mode))
        for path in sorted(BUILD.iterdir()):
            if path.is_file() and path.name not in {entry[0] for entry in selected.values()} and path.suffix in (".json", ".stdout", ".stderr", ".py", ".txt"):
                append(bundle, "primary-commands/" + path.name, path.read_bytes(), stat.S_IMODE(path.lstat().st_mode))
    matrices = {}
    for kind, name in (("mac", "mac/gates.json"), ("linux", "linux/gates/gates.json")):
        gate = records[name]
        assert gate["passed"] is True and gate["complete"] is True
        assert gate["scheduled_units"] == gate["executed_units"] == 33
        assert gate["scheduled_cases"] == gate["matched_cases"] == 6239
        matrices[kind] = {k: gate[k] for k in ("passed", "complete", "scheduled_units", "executed_units", "scheduled_cases", "matched_cases", "platform", "records_assertions_locks_unchanged")}
    lift = records["linux/app-lift/lift-report.json"]
    assert lift["lifted"] is False
    profile = records["linux/app-lift/lift-linux-profile-gate.json"]
    coverage = records["linux/app-lift/lift-linux-coverage/coverage-sidecar.json"]
    composite = records["linux/app-lift/lift-linux-coverage/composite-gate.json"]
    assert profile["passed"] and profile["inputs_unchanged"] and composite["passed"]
    assert coverage["passed"] and coverage["host"] == "linux" and coverage["case_count"] == 27
    assert coverage["gate_qualification"] is False
    windows = (BUILD / "windows-job-1.stdout").read_text()
    windows_errors = [line for line in windows.splitlines() if "assertion failed:" in line or "test result: FAILED" in line]
    assert any("error.starts_with(&path.display().to_string())" in line for line in windows_errors)
    report = {"schema": "krds/primary-hosted-custody@1", "head": HEAD, "run": 47768791533,
        "prior_cancelled_run_retained_separately": 47768780941, "artifact_custody": custody,
        "retained_archive": file_seal(archive), "retained_members": retained,
        "complete_original_matrices": matrices,
        "linux_app_lift": {"lifted": False, "blockers": lift["blockers"], "native_checklist": [{"name": row["name"], "mark": row["mark"]} for row in lift["checklist"]]},
        "linux_profile_and_independent_coverage": {"profile_passed": True, "composite_passed": True, "coverage_capture_passed": True, "sidecar_alone_is_not_gate_qualification": True, "cases": 27, "coverage": {k: coverage["coverage"][k] for k in ("lines", "reached")}},
        "windows_first_failure_lines": windows_errors,
        "external_vercel": {"owner_original_error": 'Command "npm run verciel-build" exited with 1', "first_internal_build_error_available": False, "scripts_are_same_loader": True,
            "access_error": (BUILD / "vercel-cli-inspect-1.stderr").read_text(), "browser_filter_observation": file_seal(BUILD / "vercel-browser-snapshot-1.stdout")},
        "qualification": "Exact ba129077 observations. Successful whole matrices do not replace failed lift or Windows checks. Patch review and fresh exact-head runtime/product qualification remain required."}
    with receipt.open("x") as stream:
        json.dump(report, stream, ensure_ascii=False, indent=2)
        stream.write("\n")
    print(json.dumps({"receipt": file_seal(receipt), "archive": file_seal(archive), "matrices": matrices, "lifted": False, "windows_qualified": False, "retained_members": len(retained)}))


if __name__ == "__main__":
    main()
