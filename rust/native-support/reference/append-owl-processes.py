"""Append actual reference processes without changing any previous recording."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import base64

here = Path(__file__).resolve().parent
target = here / 'owl-processes.jsonl'
previous = target.read_text().splitlines()
recorded_ids = {json.loads(line)['input']['id'] for line in previous}
inputs = [json.loads(line)['args'][0] for line in (here / 'owl-inputs.jsonl').read_text().splitlines()]
inputs.append({'id': 'malformed-before-missing-issues', 'seed': 0,
               'now': '2026-12-05T12:34:56.123456', 'jargonRaw': '{"한글😀":}',
               'missing': ['/virtual/krds/agency-issues.json']})
for suffix, newline in [('lf', '\n'), ('crlf', '\r\n'), ('cr', '\r')]:
    inputs.append({'id': 'json-file-newline-' + suffix, 'seed': 0,
                   'now': '2026-12-05T12:34:56.123456',
                   'jargonRaw': newline + '{' + newline + '"한글😀": ]' + newline + '}',
                   'issues': {'issues': []}})
for index, data in enumerate([b'\xff', b'\xe0\x9f\x80', b'\xf0\x9f', '한글😀'.encode() + b'\xff']):
    inputs.append({'id': 'json-file-utf8-' + str(index), 'seed': 0,
                   'now': '2026-12-05T12:34:56.123456', 'issues': {'issues': []},
                   'initial': {'jargon-dictionary.json': {'type': 'file', 'base64': base64.b64encode(data).decode()}}})
inputs.append({'id': 'issues-file-utf8', 'seed': 0, 'now': '2026-12-05T12:34:56.123456',
               'jargon': {'entries': []}, 'initial': {'agency-issues.json': {'type': 'file', 'base64': '/w=='}}})
for index, value in enumerate([[], '문자😀', None]):
    inputs.append({'id': 'issues-root-' + str(index), 'seed': 0, 'now': '2026-12-05T12:34:56.123456',
                   'jargon': {'entries': []}, 'issues': value})
for index, seed in enumerate(['not-a-number', '-1', '4294967296', '42x']):
    inputs.append({'id': 'invalid-hash-seed-' + str(index), 'seed': 0, 'seed_env': seed,
                   'now': '2026-12-05T12:34:56.123456', 'jargon': {'entries': []}, 'issues': {'issues': []}})
frames = json.loads((here / 'owl-trace-frames.json').read_text())
new = []
for spec in inputs:
    if spec['id'] in recorded_ids:
        continue
    root = here / 'runs/process-owl' / spec['id']
    shutil.rmtree(root, ignore_errors=True)
    (root / 'scripts').mkdir(parents=True)
    script = root / 'scripts/export-owl.py'
    shutil.copyfile(here / 'original/scripts/export-owl.py', script)
    for key, name in [('jargon', 'jargon-dictionary.json'), ('issues', 'agency-issues.json')]:
        if name in spec.get('initial', {}):
            (root / name).write_bytes(base64.b64decode(spec['initial'][name]['base64']))
        elif '/virtual/krds/' + name not in spec.get('missing', []):
            (root / name).write_text(spec.get(key + 'Raw', json.dumps(spec.get(key), ensure_ascii=True)))
    environment = {**os.environ, 'PYTHONHASHSEED': spec.get('seed_env', str(spec['seed'])),
                   'KRDS_OWL_NOW': spec['now'], 'PYTHON_COLORS': '0',
                   'PYTHONPATH': str(here / 'clock')}
    result = subprocess.run([sys.executable, str(script)], capture_output=True,
                            text=True, env=environment, cwd=root)
    files = {name: (root / name).read_text() for name in
             ['krds-ontology.owl', 'ontology-report.json'] if (root / name).is_file()}
    second = subprocess.run([sys.executable, str(script)], capture_output=True,
                            text=True, env=environment, cwd=root)
    assert (result.stdout, result.stderr, result.returncode) == (second.stdout, second.stderr, second.returncode), spec['id']
    assert files == {name: (root / name).read_text() for name in files}, spec['id']
    record = {'input': spec, 'root': str(root), 'args': [], 'stdout': result.stdout,
              'stderr': result.stderr, 'status': result.returncode, 'files': files}
    new.append(json.dumps(record, ensure_ascii=True))
    if result.returncode:
        frames[spec['id']] = ('\n'.join(result.stderr.splitlines()[:-1]) + '\n').replace(str(script), '{SCRIPT}')
target.write_text('\n'.join(previous + new) + '\n')
assert target.read_text().splitlines()[:len(previous)] == previous
(here / 'owl-trace-frames.json').write_text(json.dumps(frames, ensure_ascii=False, indent=2) + '\n')
print(json.dumps({'previous_records_unchanged': len(previous), 'added': len(new),
                  'total': len(previous) + len(new), 'repeat_exact': len(new)}))
