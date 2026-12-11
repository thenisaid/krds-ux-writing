"""Archive private source and streams without publishing extra Cargo workspaces."""
from pathlib import Path
import hashlib
import json
import stat
import tarfile

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent
BASE = ROOT / "rust/pipeline/evidence"
METHOD = BASE / "hosted-edf9d3c-corrected-native-method-qualification-20261209"


def seal(path):
    metadata = path.lstat()
    assert stat.S_ISREG(metadata.st_mode), str(path)
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return {"bytes": metadata.st_size, "sha256": digest.hexdigest(), "mode": stat.S_IMODE(metadata.st_mode)}


primary = json.loads((OUT / "05-bounded-primary-hosting-source-and-retained-native-results.json").read_bytes())
assert primary["hosting_source_and_retained_result_custody_passed"]
assert primary["actual_100_calls_and_50_pairs_match"]
paths = []
for name in ("hosted-edf9d3c-native-method-repair-20261209",
             "hosted-edf9d3c-platform-input-pin-repair-20261209",
             "hosted-edf9d3c-corrected-native-method-qualification-20261209"):
    directory = BASE / name
    for path in directory.rglob("*"):
        relative = path.relative_to(directory)
        if len(relative.parts) < 2 or relative.parts[0] == "native-target-1" or "__pycache__" in relative.parts:
            continue
        if path.is_file():
            paths.append(path)
paths.sort()
assert paths and not any("native-target-1" in path.parts for path in paths)
before = {str(path.relative_to(ROOT)): seal(path) for path in paths}
destination = OUT / "04-reviewed-private-source-and-command-evidence.tar.gz.asset"
assert not destination.exists()
with destination.open("xb") as output:
    with tarfile.open(fileobj=output, mode="w:gz", dereference=True) as archive:
        for path in paths:
            archive.add(path, arcname=str(path.relative_to(ROOT)), recursive=False)
with tarfile.open(destination, "r:gz") as archive:
    entries = archive.getmembers()
    assert len(entries) == len(before) and len({entry.name for entry in entries}) == len(entries)
    for entry in entries:
        assert entry.isfile() and entry.name in before
        stream = archive.extractfile(entry)
        digest = hashlib.sha256()
        size = 0
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
            size += len(chunk)
        assert {"bytes": size, "sha256": digest.hexdigest(), "mode": entry.mode} == before[entry.name]
after = {str(path.relative_to(ROOT)): seal(path) for path in paths}
assert before == after
report = {"schema": "krds/reviewed-private-source-and-complete-stream-archive@1",
          "archive": {"path": str(destination.relative_to(ROOT)), **seal(destination)},
          "archived_file_count": len(before), "archived_file_bytes": sum(row["bytes"] for row in before.values()),
          "all_file_bytes_modes_and_tar_entries_verified": True, "inputs_before": before, "inputs_after": after,
          "source_and_command_files_not_removed_or_modified": True,
          "private_Cargo_files_preserved_inside_archive_without_adding_canonical_locks": True,
          "dedicated_target_and_incremental_or_dependency_build_cache_archived": False,
          "immutable_consumed_native_binary_remains_a_separate_top_level_input": True, "passed": True}
receipt = OUT / "04-reviewed-private-source-and-command-archive-custody.json"
with receipt.open("x") as stream:
    stream.write(json.dumps(report, ensure_ascii=False, indent=2) + "\n")
print(json.dumps({key: report[key] for key in ("archive", "archived_file_count", "archived_file_bytes", "passed")}))
