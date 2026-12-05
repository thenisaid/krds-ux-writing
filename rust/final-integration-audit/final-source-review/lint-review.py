#!/usr/bin/env python3
"""Lint the new review document with the unchanged delivered native executable."""
import importlib.util
import json
from pathlib import Path
import subprocess
import sys

sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location('current_audit', Path(__file__).with_name('audit-current.py'))
a = importlib.util.module_from_spec(spec)
spec.loader.exec_module(a)
binary = a.PACKAGE/'krds-lint'
report = a.OUT/'report.md'
_, executable = a.consume(binary,'unchanged-native-review-linter',snapshot=False)
_, document = a.consume(report,'new-review-document')
temporary = a.OUT/'lint-tmp'
temporary.mkdir(exist_ok=True)
environment = {'PATH':'','TMPDIR':str(temporary),'LANG':'C.UTF-8'}
argv = [str(binary),'--json',str(report)]
result = subprocess.run(argv,cwd=a.ROOT,env=environment,capture_output=True,timeout=30)
limit = 16*1024*1024
for name,data in [('stdout',result.stdout),('stderr',result.stderr)]:
    (a.OUT/('report-lint.'+name)).write_bytes(data[:limit])
record = {'argv':argv,'cwd':str(a.ROOT),'environment':environment,'timeout_seconds':30,
          'output_limit_bytes_per_stream':limit,'exit_code':result.returncode,'binary':executable,'document':document,
          'stdout_bytes':len(result.stdout),'stderr_bytes':len(result.stderr),
          'stdout_sha256':a.sha(result.stdout),'stderr_sha256':a.sha(result.stderr),
          'truncated':len(result.stdout)>limit or len(result.stderr)>limit}
if result.stdout:
    value = json.loads(result.stdout)
    a.save('report-lint.json',value)
    record['lint_result_keys'] = list(value) if isinstance(value,dict) else None
    record['result'] = value
a.save('report-lint-command.json',record)
print(json.dumps({k:record[k] for k in ('exit_code','stdout_bytes','stderr_bytes','truncated','lint_result_keys')},indent=2))
if 'result' in record:
    print(json.dumps(record['result'],ensure_ascii=False,indent=2))
