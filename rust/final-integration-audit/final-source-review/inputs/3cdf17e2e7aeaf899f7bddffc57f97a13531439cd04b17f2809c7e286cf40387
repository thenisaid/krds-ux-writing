#!/usr/bin/env python3
"""Hash original sources, records and opaque compressed fixture objects only."""
import base64
from collections import Counter
import importlib.util
import json
from pathlib import Path
import sys

sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location('current_audit', Path(__file__).with_name('audit-current.py'))
a = importlib.util.module_from_spec(spec)
spec.loader.exec_module(a)


def sensitive(path):
    return any(part.startswith('.env') or part in ('terminal-internal-token', 'auth-state.json', 'browser-state.json')
               for part in Path(path).parts)


def main():
    bundles = []
    archived = {}
    violations = []
    for relative in ('bundle', 'supplemental/v1/bundle', 'supplemental/v3/bundle', 'supplemental/v4/bundle'):
        root = a.ROOT / 'rust/fixture-assets' / relative
        data, entry = a.consume(root / 'manifest.json', 'sealed-fixture-manifest')
        seal_bytes, seal = a.consume(root / 'manifest.sha256', 'sealed-fixture-anchor')
        manifest = json.loads(data)
        if entry['sha256'] != seal_bytes.decode().strip():
            violations.append('Manifest seal mismatch: ' + relative)
        objects = []
        for digest, expected in manifest['objects'].items():
            compressed, state = a.consume(root / 'objects' / (digest + '.gz'), 'opaque-compressed-fixture', snapshot=False)
            match = state['sha256'] == expected['gzip_sha256'] and len(compressed) == expected['gzip_bytes']
            objects.append({'raw_sha256': digest, 'compressed': state, 'matches': match})
            if not match:
                violations.append('Compressed object seal mismatch: ' + relative + ': ' + digest)
        entries = []
        for item in manifest['entries']:
            raw_path = base64.b64decode(item['path_base64'], validate=True)
            if raw_path.startswith(b'/') or b'\0' in raw_path or any(part in (b'', b'.', b'..') for part in raw_path.split(b'/')):
                violations.append('Unsafe sealed member path: ' + item['path_base64'])
            path = raw_path.decode('utf-8', 'surrogateescape')
            if item['kind'] == 'file':
                archived[path] = item
            entries.append({'path_base64': item['path_base64'], 'path_utf8': item.get('path_utf8'),
                            'kind': item['kind'], 'sha256': item.get('sha256'), 'bytes': item.get('bytes')})
        bundles.append({'path': str(root.relative_to(a.ROOT)), 'manifest': entry, 'anchor': seal,
                        'entries': len(entries), 'counts': dict(Counter(item['kind'] for item in manifest['entries'])),
                        'objects': objects, 'members': entries})
    immutable = []
    for label in ('rust/fixture-assets/immutable-records.json', 'rust/fixture-assets/supplemental/v2/immutable-records.json'):
        raw, seal = a.consume(label, 'immutable-record-seal')
        for expected in json.loads(raw):
            path = a.ROOT / expected['path']
            if sensitive(path):
                immutable.append({'path': expected['path'], 'skipped_sensitive': True})
                continue
            if path.is_file() and not path.is_symlink():
                data, entry = a.consume(path, 'immutable-record-or-assertion', snapshot=False)
                match = entry['sha256'] == expected['sha256'] and len(data) == expected['bytes']
                status = 'physical exact' if match else 'physical differs'
            else:
                entry = archived.get(expected['path'])
                match = entry is not None and entry['sha256'] == expected['sha256'] and entry['bytes'] == expected['bytes']
                status = 'sealed representation exact' if match else 'missing or differing sealed representation'
            immutable.append({'path': expected['path'], 'expected': expected, 'actual': entry,
                              'status': status, 'matches': match, 'seal_sha256': seal['sha256']})
            if not match:
                violations.append('Immutable record mismatch: ' + expected['path'])
    original = []
    for row in a.git('ls-tree', '-r', '-z', a.BASE).split(b'\0'):
        if not row:
            continue
        header, path_raw = row.split(b'\t', 1)
        label = path_raw.decode()
        mode, kind, blob = header.decode().split()
        suffix = Path(label).suffix
        if not (suffix in ('.js', '.mjs', '.cjs', '.ts', '.py', '.sh', '.ps1') or label.startswith('tests/')):
            continue
        if sensitive(label) or kind != 'blob':
            continue
        base = a.git('cat-file', 'blob', blob)
        path = a.ROOT / label
        if path.is_file() and not path.is_symlink():
            data, entry = a.consume(path, 'base-original-runtime-and-tests', snapshot=False)
            match = data == base
        else:
            entry = archived.get(label)
            match = entry is not None and entry['sha256'] == a.sha(base) and entry['bytes'] == len(base)
        original.append({'path': label, 'base_git_blob': blob, 'base_sha256': a.sha(base),
                         'base_bytes': len(base), 'actual': entry, 'matches': match})
        if not match:
            violations.append('Original runtime/test source differs: ' + label)
    history_bytes, history_input = a.consume('rust/documentation-evidence/integrity-after.json', 'prior-historical-evidence-anchor')
    history = []
    for expected in json.loads(history_bytes)['rows']:
        label = expected['path']
        if not (label.startswith(('rust/final-audit/', 'rust/final-integration-audit/'))
                or label in ('rust/final-audit-report.md', 'rust/final-integration-audit-report.md')):
            continue
        if label.startswith('rust/final-integration-audit/final-source-review/') or sensitive(label):
            continue
        path = a.ROOT / label
        if path.is_file() and not path.is_symlink():
            data, entry = a.consume(path, 'preserved-historical-audit', snapshot=False)
            match = entry['sha256'] == expected['sha256'] and len(data) == expected['bytes']
            status = 'physical exact' if match else 'physical differs'
        else:
            entry = archived.get(label)
            match = entry is not None and entry['sha256'] == expected['sha256'] and entry['bytes'] == expected['bytes']
            status = 'sealed representation exact' if match else 'missing or differing sealed representation'
        history.append({'path': label, 'prior': expected, 'actual': entry, 'status': status, 'matches': match})
    result = {'schema': 'krds/final-source-review-integrity@1', 'at': a.now(), 'base': a.BASE,
              'head': a.git('rev-parse', 'HEAD').decode().strip(), 'bundles': bundles,
              'immutable_records': immutable, 'original_sources': original,
              'historical_evidence_anchor': history_input, 'historical_audit': history,
              'violations': violations,
              'limitations': ['Compressed fixture objects are hashed without decompressing or materializing their raw inputs.',
                              'Archived raw-byte equality is compared through the independently sealed manifest, not a new replay.',
                              'Known runtime authentication-state paths are not read or copied.'],
              'passed': not violations}
    a.save('integrity-check.json', result)
    print(json.dumps({'head': result['head'], 'bundles': [{k:b[k] for k in ('path','entries','counts')} for b in bundles],
                      'opaque_objects_checked': sum(len(b['objects']) for b in bundles),
                      'immutable_records': len(immutable), 'immutable_statuses': dict(Counter(r.get('status') for r in immutable)),
                      'original_runtime_and_test_sources': len(original), 'original_mismatches': [r['path'] for r in original if not r['matches']],
                      'historical_audit_files': len(history), 'historical_statuses': dict(Counter(r['status'] for r in history)),
                      'historical_differences': [r['path'] for r in history if not r['matches']],
                      'violations': violations, 'passed': result['passed']}, indent=2))


if __name__ == '__main__':
    main()
