#!/usr/bin/env python3
"""Characterize ignored byte environment values with audit-owned CI sinks only."""
import hashlib
import json
import re
import subprocess
from pathlib import Path

import audit

out = audit.OUT / 'env-fixtures'
out.mkdir(exist_ok=False)
source, source_entry = audit.consume('.github/workflows/krds-lint.yml', 'raw-env-original-step')
text = source.decode()
start = text.index('      - name: 워크플로우 요약 작성')
run = text.index('        run: |', start) + len('        run: |')
end = text.find('\n      - name:', run)
if end < 0:
    end = len(text)
program = '\n'.join(line[10:] if line.startswith('          ') else line for line in text[run:end].split('\n'))
names = []
def replace(match):
    name = 'OUT_' + match[1].replace('-', '_') + '_' + match[2]
    names.append(name)
    return '$' + name
program = re.sub(r'\$\{\{ steps\.([^.]+)\.outputs\.([^ ]+) \}\}', replace, program)
script = out / 'original-workflow.sh'
script.write_text(program)
binary, binary_entry = audit.consume('rust/tools/target/release/krds-tools', 'raw-env-runtime-binary', snapshot=False)
executable = audit.OUT / 'target' / 'env-probe-krds-tools'
executable.parent.mkdir(exist_ok=True)
executable.write_bytes(binary)
executable.chmod(0o755)
_, ci_entry = audit.consume('rust/ci-core/src/native.rs', 'raw-env-runtime-source')
rows = []
for invalid in (False, True):
    for platform in ('original', 'rust'):
        fixture = out / (platform + ('-byte' if invalid else '-utf8'))
        fixture.mkdir()
        summary = fixture / 'summary'
        env = {b'PATH': b'/usr/bin:/bin', b'LC_ALL': b'C', b'GITHUB_STEP_SUMMARY': bytes(summary)}
        for name in names:
            env[name.encode()] = b'0'
        if invalid:
            env[b'KRDS_AUDIT_UNUSED'] = bytes([255])
        argv = ['/bin/bash', '--noprofile', '--norc', '-e', '-o', 'pipefail', str(script)] if platform == 'original' else [str(executable), '--root', str(fixture), 'ci-summary']
        result = subprocess.run(argv, cwd=fixture, env=env, capture_output=True, timeout=10)
        contents = summary.read_bytes() if summary.exists() else None
        rows.append({'platform': platform, 'ignored_raw_env_byte': invalid, 'exit': result.returncode,
                     'stdout_sha256': hashlib.sha256(result.stdout).hexdigest(), 'stdout_bytes': len(result.stdout),
                     'stderr': result.stderr.decode(errors='replace'), 'summary_created': contents is not None,
                     'summary_bytes': len(contents) if contents is not None else None,
                     'summary_sha256': hashlib.sha256(contents).hexdigest() if contents is not None else None})
evidence = {'checked_at': audit.now(), 'original_workflow_source': source_entry, 'derived_program_sha256': hashlib.sha256(script.read_bytes()).hexdigest(),
            'binary': binary_entry, 'source': ci_entry, 'environment': 'explicit PATH/LC_ALL, empty count values and audit-owned summary path; no inherited secrets', 'observations': rows}
audit.save('environment-observations.json', evidence)
print(json.dumps(evidence, ensure_ascii=False, indent=2))
