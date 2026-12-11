#!/usr/bin/env python3
"""Read-only source/artifact audit; all output stays in this new review."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
from datetime import datetime, timezone

ROOT = Path(__file__).resolve().parents[3]
OUT = Path(__file__).resolve().parent
BASE = 'ba286e065f7cb1f27019db3e1518466ac60fe2b0'
PACKAGE = ROOT / 'rust/dist/final-coercion-internal'
MANIFEST_SHA = '44e1d2ea56d4de2cc6721acd8b5178cc25a4007ece2b68aaeb75f1ac61586010'

def sha(raw):
    return hashlib.sha256(raw).hexdigest()

def now():
    return datetime.now(timezone.utc).isoformat()

def save(name, data):
    path = (OUT / name).resolve()
    if not path.is_relative_to(OUT):
        raise ValueError('Output outside new review ownership')
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, ensure_ascii=False, indent=2) + '\n')

def consume(path, role='source-review', snapshot=True):
    path = Path(path)
    if not path.is_absolute():
        path = ROOT / path
    if path.name.startswith('.env') and not path.name.endswith(('example', 'sample')):
        raise ValueError('Environment material is not a review input')
    raw = path.read_bytes()
    label = str(path.relative_to(ROOT)) if path.is_relative_to(ROOT) else str(path)
    entry = {'path': label, 'sha256': sha(raw), 'bytes': len(raw), 'role': role,
             'consumed_at': now()}
    if snapshot and len(raw) < 2_000_000 and b'\0' not in raw[:4096]:
        copy = OUT / 'inputs' / entry['sha256']
        copy.parent.mkdir(exist_ok=True)
        if not copy.exists():
            copy.write_bytes(raw)
        entry['snapshot'] = str(copy.relative_to(ROOT))
    with (OUT / 'consumed-inputs.jsonl').open('a') as log:
        log.write(json.dumps(entry, ensure_ascii=False) + '\n')
    return raw, entry

def git(*args):
    return subprocess.check_output(['git', *args], cwd=ROOT,
                                   env={**os.environ, 'GIT_OPTIONAL_LOCKS': '0'})

def main():
    p = argparse.ArgumentParser()
    p.add_argument('command', choices=('read','hash','summary'))
    p.add_argument('paths', nargs='*')
    p.add_argument('--role', default='source-review')
    p.add_argument('--start', type=int, default=1)
    p.add_argument('--end', type=int)
    args = p.parse_args()
    if args.command == 'summary':
        rows = [json.loads(r) for r in (OUT/'consumed-inputs.jsonl').read_text().splitlines()]
        grouped = {}
        for r in rows:
            grouped.setdefault(r['path'], {})[r['sha256']] = r
        save('consumed-inputs.json', {'inputs':[{'path':p,'versions':list(v.values())}
                                              for p,v in sorted(grouped.items())]})
        print(json.dumps({'paths':len(grouped),'versions':sum(len(v) for v in grouped.values()),
                          'multiple_versions':[p for p,v in grouped.items() if len(v)>1]},indent=2))
        return
    for path in args.paths:
        file = ROOT / path if not Path(path).is_absolute() else Path(path)
        if not file.is_file():
            print(json.dumps({'path':path,'missing':True}))
            continue
        raw, entry = consume(path, args.role, snapshot=args.command=='read')
        print(json.dumps(entry, ensure_ascii=False))
        if args.command=='read':
            lines = raw.decode(errors='replace').splitlines()
            for n in range(args.start,min(args.end or len(lines),len(lines))+1):
                print(f'{n:5}: {lines[n-1]}')

if __name__ == '__main__':
    main()
