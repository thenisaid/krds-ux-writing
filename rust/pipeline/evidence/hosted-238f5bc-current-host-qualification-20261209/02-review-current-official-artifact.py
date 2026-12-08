"""Preserve every exact official artifact entry before reading runtime failures."""
from datetime import datetime, timezone
from pathlib import Path, PurePosixPath
import hashlib
import json
import os
import stat
import zipfile

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent
ARCHIVES = OUT / "archives"
DOWNLOAD = ARCHIVES / "16195255891.download.json"
ARCHIVE = ARCHIVES / "16195255891.zip"
DEST = OUT / "official-platform-artifact"
REPORT = OUT / "03-current-official-artifact-complete-byte-custody.json"


def seal(path):
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1048576), b""):
            digest.update(block)
    return {"bytes": path.stat().st_size, "sha256": digest.hexdigest(),
            "mode": stat.S_IMODE(path.stat().st_mode)}


def binding(path):
    return {"path": str(path.relative_to(ROOT)), **seal(path)}


download = json.loads(DOWNLOAD.read_bytes())
assert download["head"] == "238f5bcae0541d854570bab78f5cdd2c198842a3"
assert download["run_id"] == 48114476408
assert download["publisher_SHA256_verified"] and download["exit_code"] == 0
assert seal(ARCHIVE) == {k: download["archive"][k] for k in ["bytes", "sha256", "mode"]}
assert not DEST.exists() and not REPORT.exists()
archive_before = binding(ARCHIVE)
source_before = binding(Path(__file__))
entries = []
with zipfile.ZipFile(ARCHIVE) as archive:
    infos = archive.infolist()
    assert len({entry.filename for entry in infos}) == len(infos)
    for entry in infos:
        path = PurePosixPath(entry.filename)
        assert not path.is_absolute() and ".." not in path.parts
        file_type = stat.S_IFMT(entry.external_attr >> 16)
        assert file_type in [0, stat.S_IFREG, stat.S_IFDIR]
    DEST.mkdir()
    for entry in infos:
        target = DEST.joinpath(*PurePosixPath(entry.filename).parts)
        if entry.is_dir():
            target.mkdir(parents=True, exist_ok=True)
            continue
        raw = archive.read(entry)
        assert len(raw) == entry.file_size
        target.parent.mkdir(parents=True, exist_ok=True)
        with target.open("xb") as stream:
            stream.write(raw)
        mode = stat.S_IMODE(entry.external_attr >> 16) or 0o644
        os.chmod(target, mode)
        physical = binding(target)
        assert physical["sha256"] == hashlib.sha256(raw).hexdigest()
        entries.append({"archive_entry": entry.filename, "uncompressed_bytes": entry.file_size,
                        "CRC32": entry.CRC, "ZIP_external_attributes": entry.external_attr,
                        "physical": physical})
record = {"schema": "krds/current-official-artifact-complete-byte-custody@1",
          "recorded_utc": datetime.now(timezone.utc).isoformat(),
          "head": download["head"], "run_id": download["run_id"],
          "download_receipt": binding(DOWNLOAD), "archive_before": archive_before,
          "archive_after": binding(ARCHIVE), "reviewer_before": source_before,
          "reviewer_after": binding(Path(__file__)), "all_entries": entries,
          "entries": len(infos), "physical_files": len(entries),
          "expanded_bytes": sum(entry.file_size for entry in infos),
          "all_ZIP_entry_CRC_checks_passed": True,
          "every_retained_file_bytes_and_archive_permissions_verified": True,
          "producer_execution_snapshot_or_whole_runtime_qualification_claimed": False}
record["passed"] = record["archive_before"] == record["archive_after"] \
    and record["reviewer_before"] == record["reviewer_after"]
REPORT.open("x").write(json.dumps(record, ensure_ascii=False, indent=2) + "\n")
print(json.dumps({"receipt": binding(REPORT), "passed": record["passed"],
                  "entries": record["entries"], "physical_files": record["physical_files"]}))
