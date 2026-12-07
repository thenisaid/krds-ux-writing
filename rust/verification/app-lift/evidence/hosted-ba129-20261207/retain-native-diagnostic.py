#!/usr/bin/env python3
"""Preserve exact local producer refusals and final primary control streams."""
import hashlib
import io
import json
from pathlib import Path
import stat
import tarfile


ROOT = Path(__file__).resolve().parents[5]
OUT = Path(__file__).resolve().parent
BUILD = ROOT / "rust/build/hosted-ba12907-1"
PRODUCER = BUILD / "native-producer-qualification-1"


def digest(raw):
    return hashlib.sha256(raw).hexdigest()


def ordinary(path):
    observed = path.lstat()
    assert stat.S_ISREG(observed.st_mode), str(path)
    raw = path.read_bytes()
    return raw, {
        "path": str(path.relative_to(ROOT)), "bytes": len(raw),
        "sha256": digest(raw), "mode": stat.S_IMODE(observed.st_mode),
    }


def main():
    archive = OUT / "native-diagnostic-retained-1.tar.gz"
    receipt = OUT / "native-diagnostic-retained-1.json"
    assert not archive.exists() and not receipt.exists()
    names = [path for path in PRODUCER.iterdir() if path.is_file()]
    names += [BUILD / name for name in (
        "qualify-native-producer.py", "diagnose-native-producer.py", "capture-command.py",
        "native-lock-source-ready-reply.txt", "primary-progress-note-3.txt",
    )]
    for label in (
        "21-primary-native-lock-format", "22-primary-final-native-lock-format",
        "23-primary-native-lock-controls", "24-independent-final-source-audit",
        "25-primary-app-custody-controls",
    ):
        names += [BUILD / (label + suffix) for suffix in (".json", ".stdout", ".stderr")]
    names += [path for path in (BUILD / "native-lock-review-1").iterdir() if path.is_file()]
    before = json.loads((PRODUCER / "before.json").read_bytes())
    after = json.loads((PRODUCER / "after-producer.json").read_bytes())
    report = json.loads((PRODUCER / "authored-report.json").read_bytes())
    diff = json.loads((PRODUCER / "05-same-view-behavior-diff.stdout").read_bytes())
    corrected = json.loads((PRODUCER / "active-program-custody-2.json").read_bytes())
    assert report["lifted"] is False and report["stage"] is None
    assert after["process"]["exit"] == 1 and not after["process"]["timed_out"]
    assert before["canonical_locks"] == after["canonical_locks"]
    assert len(before["canonical_locks"]) == 67
    assert diff["total"] == 308 and diff["passed"] == 287 and diff["failed"] == 21
    assert corrected["before_sync_observation"] is False
    assert corrected["original_native_locks_not_transformed"] is True
    native_locks = []
    for directory in ("app", "server-rs", "domain-core", "generation-core", "http-host", "package"):
        key = "rust/" + directory + "/Cargo.lock"
        original = before["canonical_locks"][key]
        observed = after["canonical_locks"][key]
        first, _ = ordinary(PRODUCER / (directory + "-before-Cargo.lock.asset"))
        last, _ = ordinary(PRODUCER / (directory + "-after-Cargo.lock.asset"))
        assert first == last and digest(first) == original["sha256"]
        assert len(first) == original["bytes"] and original["mode"] == observed["mode"] == 0o644
        native_locks.append({"path": key, "before": original, "after": observed,
                             "bytes_identical": True, "actual_producer_transformed": False})
    members = []
    with archive.open("xb") as stream, tarfile.open(fileobj=stream, mode="w:gz") as bundle:
        for path in sorted(set(names)):
            raw, identity = ordinary(path)
            name = str(path.relative_to(BUILD))
            info = tarfile.TarInfo(name)
            info.size = len(raw)
            info.mode = identity["mode"]
            info.mtime = 0
            bundle.addfile(info, io.BytesIO(raw))
            members.append({"member": name, "original": identity})
    with tarfile.open(archive, "r:gz") as bundle:
        assert len(bundle.getmembers()) == len(members)
        for row in members:
            item = bundle.getmember(row["member"])
            assert item.isfile() and item.mode == row["original"]["mode"]
            raw = bundle.extractfile(item).read()
            assert len(raw) == row["original"]["bytes"]
            assert digest(raw) == row["original"]["sha256"]
    final = {
        "schema": "krds/retained-native-producer-diagnostics@1",
        "parent": "ba129077b9572ee94983487795f2b9e54a6b5ff1",
        "archive": ordinary(archive)[1], "members": members,
        "actual_local_platform": "macos-arm64", "producer_exit": 1,
        "lifted": False, "stage": None,
        "same_view_diff": {key: diff[key] for key in ("total", "passed", "failed", "missing")},
        "first_difference": "$.resolved absolute original workspace path",
        "actual_native_lock_observations": native_locks,
        "canonical_lock_count": 67, "canonical_locks_unchanged": True,
        "active_program_observation_1_is_prior_to_sync": False,
        "active_program_observation_2_corrects_timing_after_refusal": True,
        "actual_linux_pinned_producer_qualified": False,
        "additional_native_transitions_accepted": False,
        "current_primary_controls": {"new_library_passed": 5, "library_filtered": 29,
                                     "app_integration_passed": 4},
        "source_ready": ordinary(OUT / "native-lock-diagnostic-source-ready-1.json")[1],
        "retained_source_and_streams_verified": True,
    }
    with receipt.open("x") as stream:
        json.dump(final, stream, ensure_ascii=False, indent=2)
        stream.write("\n")
    print(json.dumps({"receipt": ordinary(receipt)[1], "archive": final["archive"],
                      "members": len(members), "lifted": False,
                      "additional_native_transitions_accepted": False}))


if __name__ == "__main__":
    main()
