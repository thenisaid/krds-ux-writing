#!/usr/bin/env python3
"""Hash read-only integration inputs and write evidence only in this audit."""
from __future__ import annotations
import argparse
import datetime as dt
import hashlib
import json
import os
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[2]
OUT = Path(__file__).resolve().parent
BASE = 'ba286e065f7cb1f27019db3e1518466ac60fe2b0'


def now():
    return dt.datetime.now(dt.timezone.utc).isoformat()


def save(name, value):
    path = (OUT / name).resolve()
    if not path.is_relative_to(OUT):
        raise ValueError('Output outside audit ownership')
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, ensure_ascii=False, indent=2) + '\n')


def consume(path, role='review', snapshot=True):
    path = Path(path)
    if not path.is_absolute():
        path = ROOT / path
    raw = path.read_bytes()
    label = str(path.relative_to(ROOT)) if path.is_relative_to(ROOT) else str(path)
    return observe(label, raw, role, snapshot)


def observe(label, raw, role='review', snapshot=True, **metadata):
    digest = hashlib.sha256(raw).hexdigest()
    entry = {'path': label, 'sha256': digest, 'bytes': len(raw),
             'consumed_at': now(), 'role': role, **metadata}
    if snapshot and len(raw) < 2_000_000 and b'\0' not in raw[:4096]:
        copy = OUT / 'inputs' / digest
        copy.parent.mkdir(parents=True, exist_ok=True)
        if not copy.exists():
            copy.write_bytes(raw)
        entry['snapshot'] = str(copy.relative_to(ROOT))
    with (OUT / 'consumed-inputs.jsonl').open('a') as log:
        log.write(json.dumps(entry, ensure_ascii=False) + '\n')
    return raw, entry


def git(*args):
    return subprocess.check_output(['git', *args], cwd=ROOT,
                                   env={**os.environ, 'GIT_OPTIONAL_LOCKS': '0'})


def summary():
    rows = [json.loads(line) for line in (OUT / 'consumed-inputs.jsonl').read_text().splitlines()]
    grouped = {}
    for row in rows:
        versions = grouped.setdefault(row['path'], {})
        previous = versions.get(row['sha256'], {})
        entry = {**row, 'roles': sorted(set(previous.get('roles', []) + [row['role']])),
                 'first_consumed_at': previous.get('first_consumed_at', row['consumed_at']),
                 'last_consumed_at': row['consumed_at'],
                 'observations': previous.get('observations', 0) + 1}
        if previous.get('snapshot') and not entry.get('snapshot'):
            entry['snapshot'] = previous['snapshot']
        versions[row['sha256']] = entry
    save('consumed-inputs.json', {'created_at': now(),
         'inputs': [{'path': name, 'versions': list(versions.values())}
                    for name, versions in sorted(grouped.items())]})
    print(json.dumps({'paths': len(grouped), 'versions': sum(len(v) for v in grouped.values()),
                      'changed': [p for p,v in grouped.items() if len(v)>1]}, indent=2))


def main():
    p = argparse.ArgumentParser()
    p.add_argument('command', choices=['read', 'hash', 'summary'])
    p.add_argument('paths', nargs='*')
    p.add_argument('--role', default='review')
    p.add_argument('--start', type=int, default=1)
    p.add_argument('--end', type=int)
    args = p.parse_args()
    if args.command == 'summary':
        summary()
        return
    for path in args.paths:
        raw, entry = consume(path, args.role, snapshot=args.command=='read')
        print(json.dumps(entry, ensure_ascii=False))
        if args.command == 'read':
            lines = raw.decode(errors='replace').splitlines()
            for index in range(args.start, min(args.end or len(lines), len(lines)) + 1):
                print(f'{index:5}: {lines[index-1]}')


if __name__ == '__main__':
    main()
