#!/usr/bin/env python3
"""Snapshot committed and prospective PR text files; never stage the real repo."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
sys.dont_write_bytecode = True
from audit import BASE, OUT, ROOT, consume, git, now, observe, save

EXCLUDED = {'TRD.md', 'DESIGN.md', 'design-guide.md'}

def eligible(name):
    return name.endswith(('.md', '.txt', '.html')) and 'node_modules' not in name and name not in EXCLUDED

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--capture', default='')
    capture = parser.parse_args().capture
    if capture and not capture.replace('-', '').isalnum():
        raise ValueError('Capture must be an alphanumeric evidence label')
    prefix = capture + '-' if capture else ''
    head = git('rev-parse', 'HEAD').decode().strip()
    committed = {p.decode() for p in git('diff', '--name-only', '-z', f'{BASE}...{head}').split(b'\0') if p}
    unstaged = {p.decode() for p in git('ls-files', '--modified', '--others', '--exclude-standard', '-z').split(b'\0') if p}
    owned = lambda p: p.startswith('rust/final-integration-audit/') or p == 'rust/final-integration-audit-report.md'
    selected = {p for p in committed | unstaged if eligible(p) and not owned(p)}
    base_paths = {r.split(b'\t', 1)[1].decode() for r in git('ls-tree', '-r', '-z', BASE).split(b'\0') if r}
    common = Path(git('rev-parse', '--git-common-dir').decode().strip())
    if not common.is_absolute():
        common = (ROOT / common).resolve()
    target = OUT / ('target/' + prefix + 'lint-fixtures')
    target.mkdir(parents=True, exist_ok=False)
    environments = {}
    scopes = {}
    for scope in ('committed', 'prospective'):
        root = target / scope
        root.mkdir()
        env = {'PATH': '/usr/bin:/bin', 'LANG': 'C.UTF-8', 'LC_ALL': 'C.UTF-8',
               'GIT_OPTIONAL_LOCKS': '0', 'GIT_CONFIG_NOSYSTEM': '1', 'GIT_CONFIG_GLOBAL': '/dev/null',
               'TMPDIR': str(target / f'{scope}-tmp')}
        Path(env['TMPDIR']).mkdir()
        def local(*args, stdin=None):
            return subprocess.check_output(['git', *args], cwd=root, env=env, input=stdin, stderr=subprocess.PIPE)
        local('init', '--quiet')
        (root / '.git/objects/info/alternates').write_text(str(common / 'objects') + '\n')
        local('update-ref', 'refs/remotes/origin/main', BASE)
        local('update-ref', 'refs/heads/main', head)
        local('symbolic-ref', 'HEAD', 'refs/heads/main')
        paths = sorted(p for p in selected if scope == 'prospective' or p in committed)
        rows = []
        if scope == 'prospective':
            local('read-tree', head)
        for name in paths:
            if scope == 'committed':
                exists = subprocess.run(['git', 'cat-file', '-e', f'{head}:{name}'],cwd=ROOT,
                                        env={**env},stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL).returncode == 0
                if exists:
                    raw = git('show', f'{head}:{name}')
                    raw, entry = observe(name, raw, prefix + 'committed-pr-lint-input', revision=head)
                else:
                    raw, entry = None, {'path': name, 'missing': True, 'revision': head}
            elif (ROOT / name).is_file():
                raw, entry = consume(name, prefix + 'prospective-pr-lint-input')
            else:
                raw, entry = None, {'path': name, 'missing': True}
            if raw is not None:
                dest = root / name
                dest.parent.mkdir(parents=True, exist_ok=True)
                dest.write_bytes(raw)
                dest.chmod(0o444)
                if scope == 'prospective':
                    oid = local('hash-object', '-w', '--stdin', stdin=raw).decode().strip()
                    local('update-index', '--add', '--cacheinfo', f'100644,{oid},{name}')
            elif scope == 'prospective':
                local('update-index', '--force-remove', '--', name)
            entry['new_to_original_base'] = name not in base_paths
            if name in base_paths:
                old, old_entry = observe(name, git('show', f'{BASE}:{name}'),
                                         'delta-original-base-input', revision=BASE)
                entry['base_sha256'] = old_entry['sha256']
            rows.append(entry)
        if scope == 'prospective':
            tree = local('write-tree').decode().strip()
            author = {'GIT_AUTHOR_NAME': 'Final Integration Audit', 'GIT_AUTHOR_EMAIL': 'audit@example.invalid',
                      'GIT_COMMITTER_NAME': 'Final Integration Audit', 'GIT_COMMITTER_EMAIL': 'audit@example.invalid'}
            prospective_head = subprocess.check_output(['git','commit-tree',tree,'-p',head,
                           '-m','Owned hypothetical text-file PR fixture'],cwd=root,env={**env,**author}).decode().strip()
            local('update-ref', 'refs/heads/main', prospective_head)
        else:
            prospective_head = head
        # Only content files and their directories are frozen. Git and output sinks remain owned/writable.
        for path in sorted(root.rglob('*'), reverse=True):
            if '.git' not in path.relative_to(root).parts and path.is_dir():
                path.chmod(0o555)
        scopes[scope] = {'root': str(root.relative_to(ROOT)), 'fixture_head': prospective_head,
                         'paths': rows, 'selected_count': len(rows),
                         'added_count': sum(r['new_to_original_base'] for r in rows)}
        environments[scope] = env
    save(prefix + 'lint-fixture-manifest.json', {'at': now(), 'base': BASE, 'captured_head': head,
          'note': 'Prospective fixture commits only nonignored eligible current files; it is not the final PR tree.',
          'selection': {'extensions': ['.md','.txt','.html'], 'contains_exclusion': 'node_modules',
                        'exact_exclusions': sorted(EXCLUDED), 'owned_audit_omitted_from_input_scope': True},
          'scopes': scopes, 'environments': environments})
    print(json.dumps({'head': head,'scopes': {s: {'selected':v['selected_count'],'added':v['added_count']}
                                              for s,v in scopes.items()}},indent=2))

if __name__ == '__main__':
    main()
