"""Raw-byte, unchanged-source OWL subprocess; only owned deterministic fixtures."""
import base64
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

HERE = Path(__file__).resolve().parent
NOW = '2026-12-05T12:34:56.123456'


def prepare(spec):
    if not re.fullmatch(r'[a-zA-Z0-9_-]+', spec['id']):
        raise ValueError('Invalid fixture id')
    root = HERE / 'runs/owl-json' / spec['id']
    shutil.rmtree(root, ignore_errors=True)
    (root / 'scripts').mkdir(parents=True)
    shutil.copyfile(HERE / 'original/scripts/export-owl.py', root / 'scripts/export-owl.py')
    for key, name in [('jargon', 'jargon-dictionary.json'), ('issues', 'agency-issues.json')]:
        (root / name).write_bytes(spec.get(key + 'Raw', '{"' + ('entries' if key == 'jargon' else 'issues') + '":[]}').encode())
    for name, item in spec.get('initial', {}).items():
        target = root / name
        if item['type'] == 'directory':
            target.mkdir()
        elif item['type'] == 'symlink':
            target.symlink_to(item['target'])
        else:
            target.write_bytes(base64.b64decode(item['base64']))
    return root


def snapshot(root):
    files = {}
    for name in ['krds-ontology.owl', 'ontology-report.json']:
        target = root / name
        if not target.exists() and not target.is_symlink():
            continue
        item = {'type': 'symlink' if target.is_symlink() else 'directory' if target.is_dir() else 'file', 'mode': target.lstat().st_mode & 0o777}
        if target.is_symlink():
            item['target'] = str(target.readlink())
        elif target.is_file():
            item['base64'] = base64.b64encode(target.read_bytes()).decode()
        files[name] = item
    return files


def run(spec):
    root = prepare(spec)
    env = {**os.environ, 'PYTHONHASHSEED': str(spec.get('seed', 0)), 'KRDS_OWL_NOW': spec.get('now', NOW), 'PYTHON_COLORS': '0', 'PYTHONPATH': str(HERE / 'clock')}
    env.pop('PYTHONINTMAXSTRDIGITS', None)
    if 'intLimit' in spec:
        env['PYTHONINTMAXSTRDIGITS'] = str(spec['intLimit'])
    output = subprocess.run([sys.executable, str(root / 'scripts/export-owl.py'), *spec.get('args', [])], cwd=root, env=env, capture_output=True)
    return {'stdout': base64.b64encode(output.stdout).decode(), 'stderr': base64.b64encode(output.stderr).decode(), 'status': output.returncode, 'files': snapshot(root)}


if __name__ == '__main__':
    print(json.dumps(run(json.load(sys.stdin)), ensure_ascii=True))
