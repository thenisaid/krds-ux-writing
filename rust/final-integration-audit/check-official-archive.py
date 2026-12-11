#!/usr/bin/env python3
"""Hash archived official captures against their unchanged previous plain bytes."""
import io
import json
from pathlib import PurePosixPath
import sys
import tarfile
sys.dont_write_bytecode = True
from audit import OUT, consume, now, observe, save

def main():
    manifest_raw, manifest_entry = consume('rust/pipeline/references/official-snapshots.json',
                                           'official-archive-integrity')
    manifest = json.loads(manifest_raw)
    raw, archive_entry = consume('rust/pipeline/references/official-snapshots.tar.gz',
                                'official-archive-integrity', snapshot=False)
    expected = {r['path']: r for r in manifest['files']}
    original = json.loads((OUT / 'lint-results.json').read_text())['results']['prospective']['paths']
    original_hashes = {r['path'].removeprefix('rust/pipeline/references/'): r.get('input_sha256')
                      for r in original if r['path'].startswith('rust/pipeline/references/')}
    rows, names = [], []
    with tarfile.open(fileobj=io.BytesIO(raw), mode='r:gz') as archive:
        for member in archive.getmembers():
            parts = PurePosixPath(member.name).parts
            if not member.isfile() or len(parts) != 2 or parts[0] != 'official-reference-bytes' or parts[1] not in expected:
                rows.append({'name': member.name, 'unexpected': True})
                continue
            name = parts[1]
            names.append(name)
            content = archive.extractfile(member).read()
            entry = observe('archived-official:' + name, content, 'official-archive-member-integrity',
                            archive_sha256=archive_entry['sha256'])[1]
            declared = expected[name]
            rows.append({'name': member.name, 'input': entry,
                         'matches_manifest': entry['sha256'] == declared['sha256'] and len(content) == declared['bytes'],
                         'matches_previous_plain_capture': entry['sha256'] == original_hashes.get(name)})
    passed = (archive_entry['sha256'] == manifest['archive_sha256'] and len(rows) == len(expected)
              and set(names) == set(expected)
              and all(r.get('matches_manifest') and r.get('matches_previous_plain_capture') for r in rows))
    save('official-archive-integrity.json', {'at': now(), 'manifest': manifest_entry,
         'archive': archive_entry, 'passed': passed, 'rows': rows,
         'method': 'Read archive members in memory; no extraction or input writes.',
         'analyzer_correction': 'Initial check assumed flat members; actual archive has the explicit official-reference-bytes prefix.'})
    print(json.dumps({'passed': passed, 'members': len(rows), 'archive_sha256': archive_entry['sha256']}))

if __name__ == '__main__':
    main()
