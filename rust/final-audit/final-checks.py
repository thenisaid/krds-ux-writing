#!/usr/bin/env python3
"""Preserve first observations and take final read-only integrity snapshots."""
import json
import shutil
import subprocess

import audit

for name in ('base-integrity.json', 'recording-integrity.json', 'artifact-state.json'):
    initial = audit.OUT / name.replace('.json', '-initial.json')
    if not initial.exists():
        shutil.copyfile(audit.OUT / name, initial)

commands = [
    ('base-integrity-final.log', ['python3', str(audit.OUT / 'audit.py'), 'integrity']),
    ('recording-integrity-final.log', ['python3', str(audit.OUT / 'inspect.py'), 'recordings']),
    ('artifact-state-final.log', ['python3', str(audit.OUT / 'inspect.py'), 'artifacts']),
]
results = []
for log, command in commands:
    with (audit.OUT / log).open('wb') as sink:
        result = subprocess.run(command, cwd=audit.ROOT, stdout=sink, stderr=subprocess.STDOUT, timeout=55)
    results.append({'command':command,'exit':result.returncode,'log':'rust/final-audit/'+log})
    if result.returncode:
        continue
    name = {'base-integrity-final.log':'base-integrity.json', 'recording-integrity-final.log':'recording-integrity.json', 'artifact-state-final.log':'artifact-state.json'}[log]
    shutil.copyfile(audit.OUT / name, audit.OUT / name.replace('.json', '-final.json'))
audit.save('final-checks.json', {'checked_at':audit.now(), 'checks':results})
print(json.dumps(results, indent=2))
