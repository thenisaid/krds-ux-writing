#!/usr/bin/env python3
"""Review eligible path names, archive names and auth-state keys without values."""
import base64
import importlib.util
import json
from pathlib import Path
import re
import sys
import tarfile

sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location('current_audit', Path(__file__).with_name('audit-current.py'))
a = importlib.util.module_from_spec(spec)
spec.loader.exec_module(a)

NAME = re.compile(r'(?:terminal-internal-token|(?:^|/)(?:auth[-_]?state|browser[-_]?state|daemon[-_]?state|credentials?|internal[-_]?token)(?:[./]|$)|(?:^|/)\.gstack/(?:state|browse[-_]?state)\.json)', re.I)
KEY = re.compile(r'(?P<quote>[\'\"])(?P<key>internalToken|internal_token|orca_internal_token|daemonToken|daemon_token|authToken|auth_token|ORCA_AGENT_TOKEN|ORCA_INTERNAL_TOKEN)(?P=quote)\s*:', re.I)


def main():
    eligible_raw = a.git('ls-files', '--cached', '--others', '--exclude-standard', '-z')
    labels = sorted(set(x.decode('utf-8', 'surrogateescape') for x in eligible_raw.split(b'\0') if x))
    eligible = []
    suspicious_names = []
    auth_keys = []
    skipped = []
    archives = []
    sealed = []
    text_limit = 2_000_000
    for label in labels:
        path = a.ROOT / label
        if not path.exists() or path.is_symlink() or not path.is_file():
            continue
        eligible.append(label)
        if NAME.search(label):
            suspicious_names.append({'path': label, 'evidence': 'eligible sensitive state path exists; contents not read'})
            continue
        if any(p.startswith('.env') or p in ('.netrc', '.npmrc', '.git-credentials', '.pypirc', '.curlrc') for p in path.relative_to(a.ROOT).parts):
            skipped.append({'path': label, 'reason': 'environment or credential path; contents not read'})
            continue
        if label.endswith(('.tar.gz', '.tgz', '.tar')):
            _, entry = a.consume(path, 'public-archive-name-audit', snapshot=False)
            names = []
            links = []
            with tarfile.open(path, 'r|*') as archive:
                for member in archive:
                    names.append(member.name)
                    if member.issym() or member.islnk():
                        links.append({'name': member.name, 'target': member.linkname})
            bad = [name for name in names if NAME.search(name)]
            for link in links:
                if NAME.search(link['target']):
                    bad.append(link['name'])
            archives.append({'archive': entry, 'members': len(names), 'member_names': names,
                             'links': links, 'suspicious_names': sorted(set(bad))})
            continue
        if path.stat().st_size > text_limit:
            skipped.append({'path': label, 'reason': 'text scan byte limit', 'bytes': path.stat().st_size})
            continue
        if path.suffix.lower() not in ('.json', '.jsonl', '.md', '.txt', '.asset', '.stdout', '.log', '.html', '.js', '.mjs', '.cjs', '.py', '.ts', '.yml', '.yaml'):
            continue
        raw = path.read_bytes()
        if b'\0' in raw[:4096]:
            continue
        text = raw.decode('utf-8', 'replace')
        hits = []
        for match in KEY.finditer(text):
            hits.append({'line': text.count('\n', 0, match.start()) + 1, 'key': match.group('key')})
        if hits:
            auth_keys.append({'path': label, 'sha256': a.sha(raw), 'bytes': len(raw), 'keys_only': hits,
                              'values_read_by_model': False, 'values_copied': False})
    for relative in ('bundle', 'supplemental/v1/bundle', 'supplemental/v3/bundle', 'supplemental/v4/bundle'):
        path = a.ROOT / 'rust/fixture-assets' / relative / 'manifest.json'
        raw, entry = a.consume(path, 'sealed-member-name-audit')
        names = []
        targets = []
        for member in json.loads(raw)['entries']:
            name = base64.b64decode(member['path_base64']).decode('utf-8', 'surrogateescape')
            names.append(name)
            if member.get('target_base64'):
                targets.append(base64.b64decode(member['target_base64']).decode('utf-8', 'surrogateescape'))
        sealed.append({'manifest': entry, 'members': len(names), 'suspicious_names': [n for n in names + targets if NAME.search(n)]})
    result = {'schema': 'krds/final-source-review-publication@1', 'at': a.now(),
              'head': a.git('rev-parse', 'HEAD').decode().strip(), 'base': a.BASE,
              'eligible_actual_files': len(eligible), 'suspicious_current_path_names': suspicious_names,
              'auth_state_key_candidates_without_values': auth_keys, 'archives': archives, 'sealed_manifests': sealed,
              'skipped': skipped, 'text_scan_limit_bytes': text_limit,
              'scope': 'Current tracked or eligible untracked files; ignored generated outputs and historical objects are excluded.',
              'historical_token_value': 'Not read, printed, copied or compared.',
              'publication_boundary': 'Coordinator reports local-only historical auth-state commit; final public integration commit must have the original base as its parent.',
              'limitations': ['Names and explicit auth-state key syntax are a finite scan, not universal secret detection.',
                              'Tar member names are inspected without extracting member content.',
                              'Sealed raw fixture objects are not decompressed; embedded members are audited through their manifest names.',
                              'The final public commit and hosted branch do not exist in this audit and cannot be marked accepted.']}
    a.save('publication-check.json', result)
    print(json.dumps({'eligible_actual_files': len(eligible), 'archive_count': len(archives),
                      'archive_members': sum(row['members'] for row in archives),
                      'archive_name_candidates': [{'path':row['archive']['path'],'names':row['suspicious_names']} for row in archives if row['suspicious_names']],
                      'sealed_members': sum(row['members'] for row in sealed),
                      'sealed_name_candidates': [row for row in sealed if row['suspicious_names']],
                      'current_sensitive_path_candidates': suspicious_names,
                      'auth_state_key_candidates_without_values': auth_keys,
                      'skipped_paths': len(skipped)}, indent=2))


if __name__ == '__main__':
    main()
