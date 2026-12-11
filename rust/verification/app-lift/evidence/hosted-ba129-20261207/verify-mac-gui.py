#!/usr/bin/env python3
"""Verify retained hosted Mac product bytes without starting another GUI run."""
from pathlib import Path, PurePosixPath
import hashlib
import io
import json
import stat
import tarfile
import zipfile

ROOT = Path(__file__).resolve().parents[5]
OUT = Path(__file__).resolve().parent
SOURCE = ROOT / "rust/build/hosted-ba12907-1/mac-gui-archive-1.stdout"
EXPECTED = "c3ffe630ef864f5470adff10e951a6ef2bad2b6aa77e034063e1a7b46a37871e"


def digest(raw):
    return hashlib.sha256(raw).hexdigest()


def safe_name(name):
    path = PurePosixPath(name)
    assert not path.is_absolute() and ".." not in path.parts
    return name


def main():
    target = OUT / "mac-gui-custody-1.json"
    assert not target.exists(), "Refuse an existing custody observation"
    raw = SOURCE.read_bytes()
    assert digest(raw) == EXPECTED
    with zipfile.ZipFile(io.BytesIO(raw)) as archive:
        inventory = {}
        for item in archive.infolist():
            name = safe_name(item.filename)
            assert name not in inventory and stat.S_ISREG(item.external_attr >> 16)
            data = archive.read(item)
            assert len(data) == item.file_size
            inventory[name] = {"bytes": len(data), "sha256": digest(data),
                               "mode": stat.S_IMODE(item.external_attr >> 16)}
        desktop = json.loads(archive.read("macos/desktop.json"))
        package = json.loads(archive.read("macos/desktop-package.json"))["package"]
        smoke = json.loads(archive.read("macos/desktop-smoke.json"))
        assert desktop["passed"] is True and smoke["passed"] is True
        assert desktop["smoke"] == smoke and desktop["package"] == package
        assert desktop["records_sources_locks_unchanged"] is True
        assert desktop["target"] == "aarch64-apple-darwin"
        packed = archive.read("macos/archives/krds-offline-macos-arm64.tar.gz")
        assert len(packed) == package["bytes"] and digest(packed) == package["sha256"]
        assert json.loads(archive.read("macos/archives/krds-offline-macos-arm64.tar.gz.json")) == package
        files = {}
        with tarfile.open(fileobj=io.BytesIO(packed), mode="r:gz") as product:
            for member in product:
                safe_name(member.name)
                prefix = "KRDS Offline.app/"
                assert member.name.startswith(prefix) and member.isfile()
                name = member.name[len(prefix):]
                assert name not in files
                data = product.extractfile(member).read()
                files[name] = {"bytes": len(data), "sha256": digest(data), "mode": member.mode}
        assert files == package["files"]
        assert files["Contents/MacOS/krds-offline"]["sha256"] == desktop["binary_sha256"]
        result = {
            "schema": "krds/hosted-mac-product-custody@1",
            "head": "ba129077b9572ee94983487795f2b9e54a6b5ff1",
            "run": 47768791533, "job": 146460163409, "artifact": 16037434258,
            "zip": {"path": str(SOURCE.relative_to(ROOT)), "bytes": len(raw), "sha256": EXPECTED},
            "passed": True, "zip_files": inventory, "package": package,
            "verified_product_files": files, "hosted_smoke": smoke,
            "qualification": "Retained actual hosted Mac GUI and product bytes; no new GUI execution or new-head qualification claimed. Existing deadline and assertions remain unchanged."
        }
    with target.open("x") as output:
        json.dump(result, output, ensure_ascii=False, indent=2)
        output.write("\n")
    print(json.dumps({"receipt": str(target.relative_to(ROOT)), "sha256": digest(target.read_bytes()),
                      "zip_files": len(inventory), "product_files": len(files), "passed": True}))


if __name__ == "__main__":
    main()
