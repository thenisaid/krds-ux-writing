#!/usr/bin/env python3
"""Commit only owned documents/evidence using a private Git index."""
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import stat
import subprocess
import sys
sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location('doc_audit', Path(__file__).with_name('audit-docs.py'))
audit = importlib.util.module_from_spec(spec)
spec.loader.exec_module(audit)

def main():
    parent = audit.git('rev-parse', 'HEAD').decode().strip()
    shared_index = Path(audit.git('rev-parse', '--git-path', 'index').decode().strip())
    if not shared_index.is_absolute():
        shared_index = audit.ROOT / shared_index
    shared_before = audit.sha(shared_index.read_bytes())
    index = audit.OUT / 'target' / 'commit.index'
    index.parent.mkdir(parents=True, exist_ok=True)
    if index.exists():
        raise ValueError('Private commit index already exists')
    env = {**os.environ, 'GIT_INDEX_FILE': str(index), 'GIT_OPTIONAL_LOCKS': '0',
        'GIT_NO_REPLACE_OBJECTS': '1', 'GIT_AUTHOR_NAME': 'Documentation Worker',
        'GIT_AUTHOR_EMAIL': 'audit@example.invalid', 'GIT_COMMITTER_NAME': 'Documentation Worker',
        'GIT_COMMITTER_EMAIL': 'audit@example.invalid'}
    def private(*args, stdin=None):
        return subprocess.check_output(['git', '-c', 'commit.gpgsign=false', *args],
            cwd=audit.ROOT, env=env, input=stdin, stderr=subprocess.PIPE)
    names = set(audit.DOCUMENTS + [audit.REPORT])
    names.update(p.decode() for p in audit.git('ls-files', '--others', '--exclude-standard', '-z',
        '--', 'rust/documentation-evidence').split(b'\0') if p)
    names = sorted(names)
    receipts = []
    for name in names:
        path = audit.ROOT / name
        allowed = name in audit.DOCUMENTS + [audit.REPORT] or name.startswith('rust/documentation-evidence/')
        if (not allowed or any(p in Path(name).parts for p in ('target', '__pycache__'))
            or path.is_symlink() or not stat.S_ISREG(path.stat().st_mode)
            or any(c in name for c in ('\0','\n','\r'))):
            raise ValueError('Not a valid owned commit path: ' + name)
        receipts.append({'path': name, 'bytes': path.stat().st_size, 'sha256': audit.sha(path.read_bytes())})
    private('read-tree', parent)
    ids = private('hash-object', '-w', '--no-filters', '--stdin-paths',
                  stdin='\n'.join(names).encode() + b'\n').decode().splitlines()
    if len(ids) != len(names):
        raise ValueError('Incomplete owned blob creation')
    updates = b''
    for name, oid in zip(names, ids):
        mode = '100755' if (audit.ROOT / name).stat().st_mode & 0o111 else '100644'
        updates += f'{mode} {oid}\t{name}'.encode() + b'\0'
    private('update-index', '-z', '--index-info', stdin=updates)
    tree = private('write-tree').decode().strip()
    commit = private('commit-tree', tree, '-p', parent,
                     '-m', 'docs: format technical identifiers under unchanged native lint').decode().strip()
    changed = [p.decode() for p in audit.git('diff-tree', '--no-commit-id', '--name-only', '-r', '-z',
                                          parent, commit).split(b'\0') if p]
    if any(p not in names for p in changed):
        raise ValueError('Commit includes files outside documentation ownership')
    mutations = [r['path'] for r in receipts if audit.sha((audit.ROOT / r['path']).read_bytes()) != r['sha256']]
    receipt = {'commit': commit, 'parent': parent, 'tree': tree, 'private_index': str(index),
        'changed_paths': changed, 'owned_files': receipts, 'owned_input_mutations': mutations,
        'head_before': parent, 'head_after': audit.git('rev-parse','HEAD').decode().strip(),
        'shared_index_before_sha256': shared_before,
        'shared_index_after_sha256': audit.sha(shared_index.read_bytes()),
        'method': 'Private GIT_INDEX_FILE; explicit owned blob/index entries; commit-tree without branch updates.'}
    audit.save('target/commit-receipt.json', receipt)
    print(json.dumps({k:v for k,v in receipt.items() if k not in ('changed_paths','owned_files')}
                     | {'changed_paths_count':len(changed)},indent=2))

if __name__ == '__main__':
    main()
