"""Keep the sealed raw review intact and prepare a readable publication copy."""
from pathlib import Path
import hashlib
import json
import os
import re
import stat
import tarfile

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent
SOURCE = ROOT / "rust/pipeline/evidence/hosted-238f5bc-provider-host-construction-controls-20261209"
RAW = SOURCE / "08-bounded-source-bound-host-construction-controls-review.md"
READABLE = OUT / "13-source-bound-host-construction-review.md"
ARCHIVE = OUT / "archives/238f5bc-sealed-host-control-review.tar.gz"
REPORT = OUT / "13-sealed-host-control-archive-and-readable-copy-custody.json"


def seal(path):
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for raw in iter(lambda: stream.read(1048576), b""):
            digest.update(raw)
    return {"path": str(path.relative_to(ROOT)), "bytes": path.stat().st_size,
            "sha256": digest.hexdigest(), "mode": stat.S_IMODE(path.stat().st_mode)}


assert not ARCHIVE.exists() and not READABLE.exists() and not REPORT.exists()
raw_before = seal(RAW)
text = RAW.read_text()
symbols = ['U+FFFD', 'U+0100', 'U+DC00', 'U+00FF', 'GET', 'HEAD', 'POST', 'SIGKILL',
           'CONNECT', 'OPTIONS', 'HTTP', 'ERR_INVALID_CHAR', 'Socket.connect',
           'ApiEngine::scenario', 'web_headers', 'transport_header']
pattern = r'(?<![A-Za-z0-9_`])(' + '|'.join(re.escape(word) for word in symbols) + r')(?![A-Za-z0-9_`])'
formatted = re.sub(pattern, lambda match: '`' + match.group(1) + '`', text)
assert formatted.replace('`', '') == text
READABLE.open("x").write(formatted)
os.chmod(READABLE, 0o644)
files_before = {str(path.relative_to(SOURCE)): seal(path) for path in SOURCE.rglob('*')
                if path.is_file() and not path.is_symlink()}
with tarfile.open(ARCHIVE, 'w:gz', compresslevel=9) as archive:
    archive.add(SOURCE, arcname=SOURCE.name, recursive=True)
assert seal(RAW) == raw_before
checked = 0
with tarfile.open(ARCHIVE, 'r:gz') as archive:
    entries = archive.getmembers()
    assert len({entry.name for entry in entries}) == len(entries)
    for entry in entries:
        if not entry.isfile():
            continue
        relative = str(Path(entry.name).relative_to(SOURCE.name))
        expected = files_before[relative]
        digest = hashlib.sha256()
        with archive.extractfile(entry) as stream:
            for raw in iter(lambda: stream.read(1048576), b""):
                digest.update(raw)
        assert entry.size == expected['bytes'] and digest.hexdigest() == expected['sha256']
        assert stat.S_IMODE(entry.mode) == expected['mode']
        checked += 1
files_after = {str(path.relative_to(SOURCE)): seal(path) for path in SOURCE.rglob('*')
               if path.is_file() and not path.is_symlink()}
assert files_before == files_after and checked == len(files_before)
assert ARCHIVE.stat().st_size < 100_000_000
record = {'schema': 'krds/sealed-host-review-archive-and-code-formatted-readable-copy@1',
          'raw_review_unchanged': raw_before, 'readable_copy': seal(READABLE),
          'only_change_is_Markdown_code_delimiters_for_technical_identifiers': True,
          'original_first_native_writing_refusal':
              'rust/pipeline/evidence/hosted-4adbd99-bootstrap-diagnostic-implementation-20261209/51-current-immutable-host-review-native-writing-lint-1.json',
          'archive': seal(ARCHIVE), 'archive_regular_files_verified': checked,
          'all_original_owned_source_bytes_and_permissions_before': files_before,
          'all_original_owned_source_bytes_and_permissions_after': files_after,
          'original_24_skips_19_limits_and_first_refusals_reclassified_as_passed': False,
          'full_runtime_external_libraries_or_missing_historical_snapshots_claimed': False,
          'passed': True}
REPORT.open('x').write(json.dumps(record, ensure_ascii=False, indent=2) + '\n')
print(json.dumps({'receipt': seal(REPORT), 'archive': seal(ARCHIVE),
                  'readable_copy': seal(READABLE), 'verified_owned_files': checked, 'passed': True}))
