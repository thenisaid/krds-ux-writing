#!/usr/bin/env python3
"""Run only the package's read-only native audit with a cleared environment."""
import importlib.util
import json
from pathlib import Path
import subprocess
import sys
import time

sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location('current_audit', Path(__file__).with_name('audit-current.py'))
a = importlib.util.module_from_spec(spec)
spec.loader.exec_module(a)
temporary = a.OUT / 'native-audit-tmp'
temporary.mkdir(exist_ok=True)
report = a.OUT / 'native-package-audit.json'
if report.exists():
    raise SystemExit('Refusing to overwrite an existing audit result')
binary = a.PACKAGE / 'krds-release'
_, executable = a.consume(binary, 'read-only-audit-executable', snapshot=False)
argv = [str(binary), 'audit', '--release', str(a.PACKAGE), '--manifest-sha256', a.MANIFEST_SHA,
        '--report', str(report)]
environment = {'PATH': '', 'TMPDIR': str(temporary), 'LANG': 'C.UTF-8', 'LC_ALL': 'C.UTF-8'}
start = time.monotonic()
result = subprocess.run(argv, cwd=a.ROOT, env=environment, capture_output=True, timeout=120)
limit = 16 * 1024 * 1024
for label, data in [('stdout', result.stdout), ('stderr', result.stderr)]:
    (a.OUT / ('native-package-audit.' + label)).write_bytes(data[:limit])
record = {'argv': argv, 'cwd': str(a.ROOT), 'environment': environment,
          'timeout_seconds': 120, 'output_limit_bytes_per_stream': limit,
          'stdout_bytes': len(result.stdout), 'stderr_bytes': len(result.stderr),
          'stdout_truncated': len(result.stdout) > limit, 'stderr_truncated': len(result.stderr) > limit,
          'stdout_sha256': a.sha(result.stdout), 'stderr_sha256': a.sha(result.stderr),
          'exit_code': result.returncode, 'elapsed_seconds': time.monotonic() - start,
          'binary': executable, 'started_at_context': a.now()}
if report.exists():
    data = report.read_bytes()
    value = json.loads(data)
    record['report_sha256'] = a.sha(data)
    record['audit_summary'] = {k: value[k] for k in ('passed', 'manifest_sha256', 'target', 'files', 'violations')}
    record['binding_count'] = len(value['bindings'])
    record['wasm_count'] = len(value['wasm'])
    record['html_count'] = len(value['html'])
a.save('native-package-audit-command.json', record)
print(json.dumps(record, indent=2))
