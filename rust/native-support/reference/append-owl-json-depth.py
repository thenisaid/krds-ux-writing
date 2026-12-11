"""Probe the installed Python's actual built-in recursion boundaries, not 1000."""
import base64
from importlib.util import module_from_spec, spec_from_file_location
import json
from pathlib import Path

here = Path(__file__).resolve().parent
spec = spec_from_file_location('process', here / 'owl-json-process.py')
process = module_from_spec(spec)
spec.loader.exec_module(process)
cases = []
for depth in [6000, 10000, 20000, 50000, 100000]:
    for kind in ['array', 'object']:
        raw = '[' * depth + '0' + ']' * depth if kind == 'array' else '{"x":' * depth + '0' + '}' * depth
        cases.append({'id': f'extreme-{kind}-{depth}', 'jargonRaw': '{"entries":[],"x":' + raw + '}'})
for depth in [1500, 2000, 2500, 3000, 3500, 4000, 5000, 6000, 8000, 10000]:
    raw = '[' * depth + '"한글😀"' + ']' * depth
    for field in ['alt', 'banned']:
        cases.append({'id': f'extreme-repr-{field}-{depth}', 'jargonRaw': '{"entries":[{"banned":"당해",' + json.dumps(field) + ':' + raw + '}]}'})
for case in cases:
    case.update({'seed': 0, 'now': process.NOW, 'issuesRaw': '{"issues":[]}'})
records = []
for case in cases:
    first, second = process.run(case), process.run(case)
    assert first == second, case['id']
    records.append({'fn': 'exportOwlJson', 'args': [case], 'ok': first})
    err = base64.b64decode(first['stderr']).decode().splitlines()
    print(case['id'], first['status'], err[-1] if err else 'OK')
with (here / 'owl-json-inputs.jsonl').open('a') as f:
    for r in records:
        f.write(json.dumps({'fn': r['fn'], 'args': r['args']}, ensure_ascii=True) + '\n')
with (here / 'owl-json-processes.jsonl').open('a') as f:
    for r in records:
        f.write(json.dumps(r, ensure_ascii=True) + '\n')
print(json.dumps({'appended': len(records), 'repeat_exact': len(records)}))
