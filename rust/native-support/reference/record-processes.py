"""Raw original CLI processes, not virtualized result objects."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

here = Path(__file__).resolve().parent
cases = [json.loads(line) for line in (here / 'owl-inputs.jsonl').read_text().splitlines()]
records = []
templates = {}
for case in cases:
    spec = case['args'][0]
    root = here / 'runs/process-owl' / spec['id']
    shutil.rmtree(root, ignore_errors=True)
    (root / 'scripts').mkdir(parents=True)
    script = root / 'scripts/export-owl.py'
    shutil.copyfile(here / 'original/scripts/export-owl.py', script)
    for key,filename in [('jargon','jargon-dictionary.json'), ('issues','agency-issues.json')]:
        if '/virtual/krds/' + filename in spec.get('missing', []): continue
        raw = spec.get(key + 'Raw', json.dumps(spec.get(key), ensure_ascii=True))
        (root / filename).write_text(raw)
    args = ['--help', '--version', 'ignored'] if spec['id'] == 'empty' else []
    environment = {**os.environ, 'PYTHONHASHSEED': str(spec['seed']), 'KRDS_OWL_NOW': spec['now'], 'PYTHON_COLORS': '0', 'PYTHONPATH': str(here / 'clock')}
    result = subprocess.run([sys.executable,str(script),*args], capture_output=True, text=True, env=environment, cwd=root)
    files = {name: (root / name).read_text() for name in ['krds-ontology.owl','ontology-report.json'] if (root / name).is_file()}
    second = subprocess.run([sys.executable,str(script),*args], capture_output=True, text=True, env=environment, cwd=root)
    assert (result.stdout,result.stderr,result.returncode)==(second.stdout,second.stderr,second.returncode), spec['id']
    record = {'input': spec, 'root': str(root), 'args': args, 'stdout': result.stdout, 'stderr': result.stderr, 'status': result.returncode, 'files': files}
    records.append(record)
    if result.returncode:
        # Static source-frame presentation, never argument values or final error text.
        frame = '\n'.join(result.stderr.splitlines()[:-1]) + '\n'
        frame = frame.replace(str(script), '{SCRIPT}')
        templates[spec['id']] = frame
(here / 'owl-processes.jsonl').write_text(''.join(json.dumps(record, ensure_ascii=True) + '\n' for record in records))
(here / 'owl-trace-frames.json').write_text(json.dumps(templates, ensure_ascii=False, indent=2) + '\n')
print(json.dumps({'processes': len(records), 'repeat_exact': len(records), 'failed': sum(r['status'] != 0 for r in records), 'runtime': sys.version, 'hash_algorithm': sys.hash_info.algorithm}))

