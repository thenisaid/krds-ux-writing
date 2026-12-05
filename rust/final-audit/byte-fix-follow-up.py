#!/usr/bin/env python3
"""Check actual rebuilt dispatchers; preserve the earlier failing observations."""
import hashlib
import json
import os
import re
import shutil
import subprocess

import audit

base = audit.OUT / 'target' / 'byte-follow-up-fixtures'
base.mkdir(exist_ok=False)
environment = {b'PATH': b'/usr/bin:/bin', b'LC_ALL': b'C'}
sources = []
for path in ('scripts/extract-jargon.js', 'principles.md', 'jargon-dictionary.js',
             'scripts/switch-ai-mode.sh', '.github/workflows/krds-lint.yml',
             'rust/tools/src/main.rs', 'rust/native-support/src/main.rs',
             'rust/ci-core/src/native.rs', 'rust/http-host/src/settings.rs'):
    _, entry = audit.consume(path, 'byte-fix-follow-up-source')
    sources.append(entry)
binaries = []
node = shutil.which('node')
for path in (node, '/bin/bash', str(audit.OUT / 'target/release/krds-tools'),
             str(audit.OUT / 'target/release/krds-native-support')):
    _, entry = audit.consume(path, 'byte-fix-follow-up-executable', snapshot=False)
    binaries.append(entry)
tools = os.fsencode(audit.OUT / 'target/release/krds-tools')
support = os.fsencode(audit.OUT / 'target/release/krds-native-support')


def run(argv, root, env=environment):
    result = subprocess.run(argv, cwd=root, env=env, input=b'',
                            capture_output=True, timeout=20)
    return {'exit': result.returncode, 'stdout_bytes': len(result.stdout),
            'stdout_sha256': hashlib.sha256(result.stdout).hexdigest(),
            'stderr_bytes': len(result.stderr),
            'stderr_sha256': hashlib.sha256(result.stderr).hexdigest(),
            'stderr_display': result.stderr.decode(errors='backslashreplace')}


argv_rows = []
original = run([os.fsencode(node), b'scripts/extract-jargon.js', b'--dry-run', b'\xff'],
               audit.ROOT)
rust = run([tools, b'extract-jargon', b'--dry-run', b'\xff'], audit.ROOT)
argv_rows.append({'name': 'ignored extractor FF argument', 'original': original,
                  'rust': rust, 'matched': original == rust})
root = base / 'switch'
(root / 'scripts').mkdir(parents=True)
shell = (audit.ROOT / 'scripts/switch-ai-mode.sh').read_bytes()
(root / 'scripts/switch-ai-mode.sh').write_bytes(shell)
switch = []
for label, argv in (
    ('original', [b'/bin/bash', os.fsencode(root / 'scripts/switch-ai-mode.sh'), b'\xff']),
    ('tools', [tools, b'--root', os.fsencode(root), b'switch-ai-mode', b'\xff']),
    ('support', [support, b'--root', os.fsencode(root), b'switch-ai-mode', b'\xff']),
):
    result = run(argv, root)
    created = root / '.env'
    result['env_created_empty'] = created.exists() and created.read_bytes() == b''
    switch.append({'platform': label, **result})
    if created.exists():
        # Preserve each effect and give each runner the same initially absent path.
        created.rename(root / (label + '-created-empty-env'))
argv_rows.append({'name': 'raw FF shell mode', 'runs': switch,
                  'matched': all({k:v for k,v in r.items() if k != 'platform'} ==
                                 {k:v for k,v in switch[0].items() if k != 'platform'}
                                 for r in switch)})

source = (audit.ROOT / '.github/workflows/krds-lint.yml').read_text()
start = source.index('      - name: 워크플로우 요약 작성')
begin = source.index('        run: |', start) + len('        run: |')
end = source.find('\n      - name:', begin)
if end < 0:
    end = len(source)
program = '\n'.join(line[10:] if line.startswith('          ') else line
                    for line in source[begin:end].split('\n'))
names = []


def replace(match):
    name = 'OUT_' + match[1].replace('-', '_') + '_' + match[2]
    names.append(name)
    return '$' + name


program = re.sub(r'\$\{\{ steps\.([^.]+)\.outputs\.([^ ]+) \}\}', replace, program)
script = base / 'original-workflow.sh'
script.write_text(program)
env_rows = []
for kind in ('normal', 'unused-byte', 'byte-summary-path'):
    pair = []
    for platform in ('original', 'rust'):
        fixture = base / (kind + '-' + platform)
        fixture.mkdir()
        filename = b'summary-\xff' if kind == 'byte-summary-path' else b'summary'
        sink = os.fsencode(fixture) + b'/' + filename
        env = {**environment, b'GITHUB_STEP_SUMMARY': sink}
        for name in names:
            env[name.encode()] = b'0'
        if kind == 'unused-byte':
            env[b'KRDS_AUDIT_UNUSED'] = b'\xff'
        argv = ([b'/bin/bash', b'--noprofile', b'--norc', b'-e', b'-o', b'pipefail',
                 os.fsencode(script)] if platform == 'original' else
                [tools, b'--root', os.fsencode(fixture), b'ci-summary'])
        result = run(argv, fixture, env)
        contents = open(sink, 'rb').read() if os.path.exists(sink) else None
        result.update({'platform': platform,
                       'requested_summary_created': contents is not None,
                       'summary_bytes': len(contents) if contents is not None else None,
                       'summary_sha256': hashlib.sha256(contents).hexdigest()
                                         if contents is not None else None,
                       'created_filename_hex': [os.fsencode(p.name).hex()
                                                for p in fixture.iterdir()],
                       'requested_filename_hex': filename.hex()})
        pair.append(result)
    keys = ('exit', 'stdout_sha256', 'stderr_sha256', 'requested_summary_created',
            'summary_bytes', 'summary_sha256', 'created_filename_hex')
    env_rows.append({'kind': kind, 'runs': pair,
                     'matched': all(pair[0][key] == pair[1][key] for key in keys)})
evidence = {'checked_at': audit.now(), 'sources': sources, 'binaries': binaries,
            'environment': 'Constructed PATH/LC_ALL and owned summary/count sinks only; '
                           'no inherited secrets or real environment files.',
            'argv_rows': argv_rows, 'environment_rows': env_rows}
audit.save('byte-fix-follow-up.json', evidence)
print(json.dumps({'argv': [{'name': r['name'], 'matched': r['matched']} for r in argv_rows],
                  'environment': env_rows}, ensure_ascii=False, indent=2))
