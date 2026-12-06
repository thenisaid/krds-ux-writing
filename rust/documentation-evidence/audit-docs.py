#!/usr/bin/env python3
"""Capture exact native document lint and read-only source/evidence integrity."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import time

ROOT = Path(__file__).resolve().parents[2]
OUT = Path(__file__).resolve().parent
BINARY = ROOT / 'rust/cli/target/release/krds-lint'
BASE = 'ba286e065f7cb1f27019db3e1518466ac60fe2b0'
DOCUMENTS = [
    'CLAUDE.md', 'TESTING.md', 'offline-app/electron/README.md',
    'rust/domain-report.md', 'rust/native-support-report.md', 'rust/platform-report.md',
    'rust/release-report.md', 'rust/web-common-report.md', 'rust/windows-report.md',
    'rust/final-audit-report.md', 'rust/final-integration-audit-report.md',
    'rust/quality-report.md', 'rust/web-product-report.md', 'rust/desktop/WINDOWS.md',
    'rust/release/README.md', 'rust/web-common/HANDOFF.md', 'rust/research/platform.md',
    'rust/domain-reference/TOOL-LIMITATION.md', 'rust/domain-reference/extract/TOOL-LIMITATION.md',
]
REPORT = 'rust/documentation-report.md'

def sha(raw):
    return hashlib.sha256(raw).hexdigest()

def save(name, value):
    path = (OUT / name).resolve()
    if not path.is_relative_to(OUT):
        raise ValueError('Outside documentation evidence ownership')
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, ensure_ascii=False, indent=2) + '\n')

def consume(path, role, snapshot=False):
    path = Path(path)
    if not path.is_absolute():
        path = ROOT / path
    raw = path.read_bytes()
    entry = {'path': str(path.relative_to(ROOT)) if path.is_relative_to(ROOT) else str(path),
             'sha256': sha(raw), 'bytes': len(raw), 'role': role}
    if snapshot:
        target = OUT / 'inputs' / entry['sha256']
        target.parent.mkdir(exist_ok=True)
        if not target.exists():
            target.write_bytes(raw)
        entry['snapshot'] = str(target.relative_to(ROOT))
    with (OUT / 'consumed-inputs.jsonl').open('a') as log:
        log.write(json.dumps(entry, ensure_ascii=False) + '\n')
    return raw, entry

def git(*args):
    return subprocess.check_output(['git', *args], cwd=ROOT,
        env={**os.environ, 'GIT_OPTIONAL_LOCKS': '0'})

def lint(path, label):
    path = Path(path)
    if not path.is_absolute():
        path = ROOT / path
    raw, entry = consume(path, label + '-document', True)
    work = OUT / 'target' / 'tmp'
    work.mkdir(parents=True, exist_ok=True)
    env = {'PATH': '', 'LANG': 'C.UTF-8', 'LC_ALL': 'C.UTF-8', 'TMPDIR': str(work)}
    argv = [str(BINARY), '--json', str(path)]
    started = time.monotonic()
    result = subprocess.run(argv, cwd=ROOT, env=env, capture_output=True, timeout=30)
    destination = OUT / label / entry['path']
    destination.parent.mkdir(parents=True, exist_ok=True)
    stdout = Path(str(destination) + '.stdout')
    stderr = Path(str(destination) + '.stderr')
    stdout.write_bytes(result.stdout)
    stderr.write_bytes(result.stderr)
    report = json.loads(result.stdout)
    return {'input': entry, 'argv': argv, 'environment': env, 'exit': result.returncode,
            'seconds': time.monotonic() - started, 'timeout_seconds': 30, 'output_limit_bytes': None,
            'stdout': str(stdout.relative_to(ROOT)), 'stdout_sha256': sha(result.stdout),
            'stderr': str(stderr.relative_to(ROOT)), 'stderr_sha256': sha(result.stderr),
            'summary': report['summary'], 'issues': report['issues']}

def lint_documents(label, include_report=False):
    binary = consume(BINARY, label + '-native-binary')[1]
    paths = DOCUMENTS + ([REPORT] if include_report else [])
    rows = [lint(name, label) for name in paths]
    if consume(BINARY, label + '-native-binary-after')[1]['sha256'] != binary['sha256']:
        raise ValueError('Native linter changed during validation')
    data = {'base': BASE, 'head': git('rev-parse', 'HEAD').decode().strip(),
            'binary': binary, 'rows': rows, 'total_errors': sum(r['summary']['errors'] for r in rows),
            'total_warnings': sum(r['summary']['warnings'] for r in rows)}
    save(label + '.json', data)
    print(json.dumps({'documents': len(rows), 'errors': data['total_errors'],
                      'warnings': data['total_warnings'], 'binary_sha256': binary['sha256'],
                      'error_paths': [{'path':r['input']['path'], 'errors':r['summary']['errors']}
                                      for r in rows if r['summary']['errors']]}, indent=2))

def integrity(label):
    names = set(p.decode() for p in git('ls-files', '--cached', '--others', '--exclude-standard', '-z').split(b'\0') if p)
    rows, skipped = [], []
    for name in sorted(names):
        parts = Path(name).parts
        basename = Path(name).name
        if name in DOCUMENTS + [REPORT] or name.startswith('rust/documentation-evidence/'):
            continue
        if (any(p in parts for p in ('target', 'node_modules', '.git', 'browser-state', 'browser-session', '__pycache__'))
            or name.startswith(('graft/', 'rust/verification/browser'))
            or basename.startswith(('terminal-', 'browse-state', '.env'))
            or basename in ('browse.json', 'state.json')):
            skipped.append({'path': name, 'reason': 'cache, browser state or environment material'})
            continue
        path = ROOT / name
        if path.is_file() and not path.is_symlink():
            raw = path.read_bytes()
            rows.append({'path': name, 'sha256': sha(raw), 'bytes': len(raw)})
    index = Path(git('rev-parse', '--git-path', 'index').decode().strip())
    if not index.is_absolute():
        index = ROOT / index
    data = {'head': git('rev-parse', 'HEAD').decode().strip(), 'rows': rows, 'skipped': skipped,
            'index_path': str(index), 'index_sha256': sha(index.read_bytes())}
    save('integrity-' + label + '.json', data)
    print(json.dumps({'paths': len(rows), 'skipped': len(skipped),
                      'head': data['head'], 'index_sha256': data['index_sha256']}, indent=2))

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('operation', choices=['lint', 'integrity'])
    parser.add_argument('label')
    parser.add_argument('--include-report', action='store_true')
    args = parser.parse_args()
    if args.operation == 'lint':
        lint_documents(args.label, args.include_report)
    else:
        integrity(args.label)

if __name__ == '__main__':
    main()
