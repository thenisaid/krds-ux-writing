#!/usr/bin/env python3
"""Record source, prior-audit and shared-index integrity without Git writes."""
import hashlib
import json
from pathlib import Path
import sys
sys.dont_write_bytecode = True
from audit import BASE, OUT, ROOT, consume, git, now, save

PREVIOUS = '47fd56389984294b53f110cd9fe0df468196f246'

def tree(revision, *paths):
    records = []
    for row in git('ls-tree', '-r', '-z', revision, '--', *paths).split(b'\0'):
        if not row:
            continue
        meta, name = row.split(b'\t', 1)
        mode, kind, oid = meta.decode().split()
        records.append((name.decode(), mode, kind, oid))
    return records

def blob_oid(raw):
    return hashlib.sha1(b'blob ' + str(len(raw)).encode() + b'\0' + raw).hexdigest()

def main():
    label = sys.argv[1] if len(sys.argv) > 1 else 'initial'
    index = Path(git('rev-parse', '--git-path', 'index').decode().strip())
    if not index.is_absolute():
        index = ROOT / index
    index_raw = index.read_bytes() if index.exists() else b''
    previous = []
    for name, mode, kind, oid in tree(PREVIOUS, 'rust/final-audit', 'rust/final-audit-report.md'):
        path = ROOT / name
        raw = path.read_bytes() if path.is_file() else None
        previous.append({'path': name, 'recorded_blob': oid,
                         'sha256': hashlib.sha256(raw).hexdigest() if raw is not None else None,
                         'matches': raw is not None and blob_oid(raw) == oid})
    previous_names = {row['path'] for row in previous}
    extra = [path.decode() for path in git('ls-files', '--others', '--exclude-standard', '-z',
                                         '--', 'rust/final-audit').split(b'\0') if path]
    originals = []
    for name, mode, kind, oid in tree(BASE):
        if name.startswith('rust/') or kind != 'blob':
            continue
        # Never consume environment/credential material. Example files are source contracts.
        if (Path(name).name == '.env' or Path(name).name.startswith('.env.')
            and not Path(name).name.endswith(('example', 'sample'))):
            originals.append({'path': name, 'skipped': 'environment material'})
            continue
        path = ROOT / name
        raw = path.read_bytes() if path.is_file() else None
        originals.append({'path': name, 'base_blob': oid,
                          'sha256': hashlib.sha256(raw).hexdigest() if raw is not None else None,
                          'matches_base': raw is not None and blob_oid(raw) == oid})
    result = {'captured_at': now(), 'base': BASE, 'head': git('rev-parse', 'HEAD').decode().strip(),
              'index': {'path': str(index), 'bytes': len(index_raw),
                        'sha256': hashlib.sha256(index_raw).hexdigest()},
              'previous_audit_commit': PREVIOUS, 'previous_audit': previous,
              'previous_audit_additional_files': sorted(extra), 'originals': originals}
    save(f'integrity-{label}.json', result)
    print(json.dumps({'head': result['head'], 'index': result['index'],
                      'previous_audit_files': len(previous),
                      'previous_audit_mismatches': [r['path'] for r in previous if not r['matches']],
                      'previous_audit_additional_files': extra,
                      'base_files': len(originals),
                      'current_source_changes': [r['path'] for r in originals if r.get('matches_base') is False]}, indent=2))

if __name__ == '__main__':
    main()
