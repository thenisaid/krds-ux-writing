#!/usr/bin/env python3
"""Create an owned review commit with Git trees, without using any Git index."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import stat
import subprocess
import sys
sys.dont_write_bytecode = True
from audit import OUT, ROOT, git, now, save

PREFIX = 'rust/final-integration-audit/'
REPORT = 'rust/final-integration-audit-report.md'

def object_command(*args, stdin=None):
    env = {**os.environ, 'GIT_OPTIONAL_LOCKS': '0', 'GIT_NO_REPLACE_OBJECTS': '1',
           'GIT_AUTHOR_NAME': 'Final Integration Audit', 'GIT_AUTHOR_EMAIL': 'audit@example.invalid',
           'GIT_COMMITTER_NAME': 'Final Integration Audit', 'GIT_COMMITTER_EMAIL': 'audit@example.invalid'}
    return subprocess.check_output(['git', '-c', 'commit.gpgsign=false', *args], cwd=ROOT,
                                   env=env, input=stdin, stderr=subprocess.PIPE)

def entries(revision):
    result = {}
    for row in git('ls-tree', '-z', revision).split(b'\0'):
        if not row:
            continue
        metadata, name = row.split(b'\t', 1)
        mode, kind, oid = metadata.decode().split()
        result[name.decode()] = (mode, kind, oid)
    return result

def make_tree(values):
    data = b''.join(f'{mode} {kind} {oid}\t{name}'.encode() + b'\0'
                    for name, (mode, kind, oid) in sorted(values.items()))
    return object_command('mktree', '-z', stdin=data).decode().strip()

def owned_tree(files):
    values = {}
    for name, entry in files.items():
        parts = name.split('/', 1)
        if len(parts) == 1:
            values[parts[0]] = entry
        else:
            nested = values.setdefault(parts[0], {})
            if not isinstance(nested, dict):
                raise ValueError('Owned path collision')
            nested[parts[1]] = entry
    for name, value in list(values.items()):
        if isinstance(value, dict):
            values[name] = ('040000', 'tree', owned_tree(value))
    return make_tree(values)

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--parent', required=True)
    args = parser.parse_args()
    parent = git('rev-parse', args.parent + '^{commit}').decode().strip()
    initial_head = git('rev-parse', 'HEAD').decode().strip()
    index = Path(git('rev-parse', '--git-path', 'index').decode().strip())
    if not index.is_absolute():
        index = ROOT / index
    index_before = hashlib.sha256(index.read_bytes()).hexdigest()
    names = [p.decode() for p in git('ls-files', '--others', '--exclude-standard', '-z',
                                   '--', PREFIX.rstrip('/'), REPORT).split(b'\0') if p]
    if REPORT not in names or not names:
        raise ValueError('Expected entirely new owned review files')
    receipts = []
    for name in names:
        path = ROOT / name
        if (not (name.startswith(PREFIX) or name == REPORT) or any(c in name for c in ('\0', '\n', '\r'))
            or any(p in Path(name).parts for p in ('target', '__pycache__'))
            or path.is_symlink() or not stat.S_ISREG(path.stat().st_mode)):
            raise ValueError('Invalid commit path: ' + name)
        receipts.append({'path': name, 'bytes': path.stat().st_size,
                         'sha256': hashlib.sha256(path.read_bytes()).hexdigest()})
    names.sort()
    ids = object_command('hash-object', '-w', '--no-filters', '--stdin-paths',
                         stdin='\n'.join(names).encode() + b'\n').decode().splitlines()
    if len(ids) != len(names):
        raise ValueError('Incomplete owned blob creation')
    objects = {name: ('100755' if (ROOT / name).stat().st_mode & 0o111 else '100644', 'blob', oid)
               for name, oid in zip(names, ids)}
    audit_tree = owned_tree({name.removeprefix(PREFIX): entry for name, entry in objects.items()
                             if name.startswith(PREFIX)})
    rust = entries(parent + ':rust')
    if 'final-integration-audit' in rust or 'final-integration-audit-report.md' in rust:
        raise ValueError('Parent already contains owned audit; preserve its existing history')
    rust['final-integration-audit'] = ('040000', 'tree', audit_tree)
    rust['final-integration-audit-report.md'] = objects[REPORT]
    root = entries(parent)
    root['rust'] = ('040000', 'tree', make_tree(rust))
    tree = make_tree(root)
    commit = object_command('commit-tree', tree, '-p', parent,
              '-m', 'audit: qualify final integration lint and runtime boundaries').decode().strip()
    changed = [p.decode() for p in git('diff-tree', '--no-commit-id', '--name-only', '-r', '-z',
                                      parent, commit).split(b'\0') if p]
    if sorted(changed) != names:
        raise ValueError('Review commit diff is not exactly the owned files')
    mutations = [r['path'] for r in receipts
                 if hashlib.sha256((ROOT / r['path']).read_bytes()).hexdigest() != r['sha256']]
    receipt = {'at': now(), 'commit': commit, 'parent': parent, 'tree': tree,
        'files': receipts, 'changed_paths_count': len(changed), 'owned_input_mutations': mutations,
        'head_before': initial_head, 'head_after': git('rev-parse', 'HEAD').decode().strip(),
        'index_before_sha256': index_before, 'index_after_sha256': hashlib.sha256(index.read_bytes()).hexdigest(),
        'method': 'hash-object --no-filters, mktree, commit-tree; no index or branch updates',
        'receipt_note': 'Stored under ignored owned target to avoid a self-referential commit receipt.'}
    save('target/review-commit.json', receipt)
    print(json.dumps({k: v for k, v in receipt.items() if k != 'files'}, indent=2))

if __name__ == '__main__':
    main()
