#!/usr/bin/env python3
"""Inspect the active worker's release; do not build it or start its services."""
import hashlib
import json
from pathlib import Path
import stat

import audit

prefix = 'rust/release/evidence/'
inputs = {}
for name in ('build-final.stdout.json', 'build-info-final.json',
             'release-manifest-final.json', 'audit-final.json',
             'audit-final-summary.json', 'verify-final.json',
             'verify-final-summary.json'):
    raw, entry = audit.consume(prefix + name, 'working-release-follow-up-evidence')
    inputs[name] = (json.loads(raw), entry)
build, build_entry = inputs['build-final.stdout.json']
info, info_entry = inputs['build-info-final.json']
manifest, manifest_entry = inputs['release-manifest-final.json']
verification, verification_entry = inputs['verify-final.json']
recorded_audit, audit_entry = inputs['audit-final.json']
release = Path(build['release']).resolve()
if not release.is_relative_to(audit.ROOT / 'rust/release/target'):
    raise ValueError('Unexpected working release root')
files, discrepancies = [], []
for expected in manifest['files']:
    path = (release / expected['path']).resolve()
    if not path.is_relative_to(release) or not path.is_file():
        discrepancies.append({'path': expected['path'], 'error': 'absent/outside release'})
        continue
    raw, entry = audit.consume(path, 'working-release-artifact:' + expected['role'])
    mode = stat.S_IMODE(path.stat().st_mode)
    match = (entry['sha256'] == expected['sha256'] and len(raw) == expected['bytes']
             and mode == expected['mode'])
    files.append({'path': expected['path'], 'role': expected['role'],
                  'sha256': entry['sha256'], 'bytes': len(raw), 'mode': mode,
                  'matches': match})
    if not match:
        discrepancies.append(files[-1])
release_manifest = release / 'rust-release-manifest.json'
if not release_manifest.is_file():
    candidates = [p for p in release.iterdir() if p.is_file() and
                  hashlib.sha256(p.read_bytes()).hexdigest() == manifest_entry['sha256']]
    release_manifest = candidates[0] if len(candidates) == 1 else None
if release_manifest is not None:
    _, released_manifest_entry = audit.consume(release_manifest,
                                              'working-release-own-manifest')
    manifest_matches = released_manifest_entry['sha256'] == manifest_entry['sha256']
else:
    manifest_matches = False
actual_paths = {str(p.relative_to(release)) for p in release.rglob('*') if p.is_file()}
expected_paths = {r['path'] for r in manifest['files']}
if release_manifest is not None:
    expected_paths.add(str(release_manifest.relative_to(release)))

current_sources, drift, missing = [], [], []
for name, old in info['sources_after'].items():
    path = audit.ROOT / name
    if not path.is_file():
        missing.append(name)
        continue
    _, entry = audit.consume(path, 'working-release-source-drift-check', snapshot=False)
    current_sources.append({'path': name, 'build_sha256': old['sha256'],
                            'current_sha256': entry['sha256']})
    if old['sha256'] != entry['sha256']:
        drift.append(current_sources[-1])
fixture_checks = []
for name, expected in verification['fixture_sha256'].items():
    path = audit.ROOT / 'rust' / name
    if path.is_file():
        _, entry = audit.consume(path, 'working-release-immutable-fixture-check', snapshot=False)
        fixture_checks.append({'path': name, 'expected_sha256': expected,
                               'sha256': entry['sha256'], 'matches': expected == entry['sha256']})
    else:
        fixture_checks.append({'path': name, 'expected_sha256': expected,
                               'matches': False, 'error': 'not found'})
counts = {}
for key in ('http', 'fresh_validation', 'live', 'maintenance'):
    rows = verification[key]
    counts[key] = {'cases': len(rows), 'passed': sum(r['passed'] for r in rows),
                   'reported_differences': sum(len(r.get('differences', [])) for r in rows)}
lint = verification['lint']['cases']
counts['lint'] = {'cases': len(lint), 'passed': sum(r['passed'] for r in lint),
                  'reported_differences': sum(len(r.get('differences', [])) for r in lint)}
result = {'checked_at': audit.now(), 'input_versions': [e for _, e in inputs.values()],
          'release_root': str(release.relative_to(audit.ROOT)),
          'manifest_sha256': manifest_entry['sha256'], 'target': manifest['target'],
          'files_checked': len(files), 'released_manifest_matches': manifest_matches,
          'file_discrepancies': discrepancies, 'files': files,
          'actual_file_count': len(actual_paths),
          'unexpected_files': sorted(actual_paths - expected_paths),
          'missing_files': sorted(expected_paths - actual_paths),
          'recorded_audit_passed': recorded_audit['passed'],
          'recorded_binding_evidence': recorded_audit['bindings'],
          'build_source_count': len(info['sources_after']),
          'build_changed_inputs': info['changed_inputs'],
          'current_source_drift': drift, 'missing_build_source_paths': missing,
          'current_source_hashes': current_sources, 'internal_site': info['internal_site'],
          'recorded_validation_counts': counts,
          'fixtures_checked': len(fixture_checks),
          'fixture_hashes_all_match': all(r['matches'] for r in fixture_checks),
          'fixture_checks': fixture_checks,
          'limitations': verification['limitations'],
          'qualification': 'Active-worker macOS release snapshot only. All bytes and '
                           'file modes were checked; saved runs were counted without '
                           'launching any services. Recorded build input hashes were '
                           'compared with current files. These finite saved runs do '
                           'not qualify a final common browser, Linux, Windows or '
                           'hosted artifact; any drift is listed explicitly.'}
audit.save('release-evidence-follow-up.json', result)
print(json.dumps({k: v for k, v in result.items()
                  if k not in ('files', 'current_source_hashes', 'fixture_checks',
                               'recorded_binding_evidence', 'input_versions')},
                 ensure_ascii=False, indent=2))
