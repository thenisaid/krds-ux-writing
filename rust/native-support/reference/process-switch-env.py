"""Actual process comparisons with dummy env, permissions, TMPDIR and umask.

File descriptors opened before chmod let snapshots read actual file bytes without
changing the process-visible permission state or weakening a failed operation.
"""
import base64
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

here = Path(__file__).resolve().parent
target = here / 'switch-env-processes.jsonl'
def file(text, mode=0o600):
    return {'type': 'file', 'base64': base64.b64encode(text.encode()).decode(), 'mode': mode}
initial = file('# 한글😀\nANTHROPIC_API_KEY=dummy-current\n')
backup = file('ANTHROPIC_API_KEY=dummy-backup\n')
specs = [
    {'id': 'unreadable-local', 'args': ['local'], 'files': {'.env': {**initial, 'mode': 0}}},
    {'id': 'unreadable-cloud', 'args': ['cloud'], 'files': {'.env': {**initial, 'mode': 0}}},
    {'id': 'readonly-backup-local', 'args': ['local'], 'files': {'.env': initial, '.env.cloud-backup': {**backup, 'mode': 0o400}}},
    {'id': 'unreadable-backup-cloud', 'args': ['cloud'], 'files': {'.env': initial, '.env.cloud-backup': {**backup, 'mode': 0}}},
    {'id': 'writeonly-env-cloud', 'args': ['cloud'], 'files': {'.env': {**initial, 'mode': 0o200}, '.env.cloud-backup': backup}},
    {'id': 'tmpdir-missing', 'args': ['local'], 'files': {'.env': initial}, 'env': {'TMPDIR': '{ROOT}/missing'}},
    {'id': 'tmpdir-file', 'args': ['local'], 'files': {'.env': initial, 'temp-file': file('dummy')}, 'env': {'TMPDIR': '{ROOT}/temp-file'}},
    {'id': 'tmpdir-denied', 'args': ['local'], 'files': {'.env': initial, 'temp-dir': {'type': 'directory', 'mode': 0}}, 'env': {'TMPDIR': '{ROOT}/temp-dir'}},
    {'id': 'tmpdir-empty', 'args': ['cloud'], 'files': {'.env': initial}, 'env': {'TMPDIR': ''}},
    {'id': 'umask-077', 'args': ['local'], 'files': {'.env': {**initial, 'mode': 0o777}, 'temp-dir': {'type': 'directory', 'mode': 0o700}}, 'env': {'TMPDIR': '{ROOT}/temp-dir'}, 'umask': 0o077},
    {'id': 'readonly-root-absent', 'args': ['cloud'], 'files': {}, 'root_mode': 0o500},
    {'id': 'readonly-root-local', 'args': ['local'], 'files': {'.env': initial}, 'root_mode': 0o500},
    {'id': 'readonly-backup-directory', 'args': ['local'], 'files': {'.env': initial, '.env.cloud-backup': {'type': 'directory', 'mode': 0o500}}},
]

def cleanup(root):
    if root.exists():
        root.chmod(0o700)
        for name in ['temp-dir', '.env.cloud-backup']:
            if (root/name).is_dir(): (root/name).chmod(0o700)
        shutil.rmtree(root)

def run(spec, binary=None):
    root = here / 'runs/process-switch-env' / spec['id']
    cleanup(root)
    (root/'scripts').mkdir(parents=True)
    script = root/'scripts/switch-ai-mode.sh'
    shutil.copyfile(here/'original/scripts/switch-ai-mode.sh', script)
    handles = {}
    for name, descriptor in spec['files'].items():
        path = root/name
        if descriptor['type'] == 'directory':
            path.mkdir()
        else:
            path.write_bytes(base64.b64decode(descriptor['base64']))
            handles[name] = path.open('rb')
        path.chmod(descriptor['mode'])
    root.chmod(spec.get('root_mode', 0o755))
    environment = {**os.environ, **{key: value.replace('{ROOT}', str(root)) for key,value in spec.get('env',{}).items()}}
    command = ['bash',str(script),*spec['args']] if binary is None else [str(binary),'--root',str(root),'switch-ai-mode',*spec['args']]
    result = subprocess.run(command, env=environment, cwd=root, capture_output=True,
                            preexec_fn=lambda: os.umask(spec.get('umask', 0o022)))
    files = {}
    for name in ['.env', '.env.cloud-backup']:
        path = root/name
        if not path.exists(): continue
        stat = path.stat()
        if path.is_dir():
            files[name] = {'type': 'directory', 'mode': stat.st_mode & 0o777}
        else:
            handle = handles.get(name)
            if handle is not None and os.fstat(handle.fileno()).st_ino == stat.st_ino:
                handle.seek(0)
                data = handle.read()
            else:
                data = path.read_bytes()
            files[name] = {'type':'file', 'mode': stat.st_mode & 0o777,
                           'base64': base64.b64encode(data).decode()}
    for handle in handles.values(): handle.close()
    root.chmod(0o700)
    for name in ['temp-dir', '.env.cloud-backup']:
        if (root/name).is_dir(): (root/name).chmod(0o700)
    return {'input':spec,'root':str(root), 'stdout':result.stdout.decode(),
            'stderr':result.stderr.decode(), 'status':result.returncode, 'files':files}

if sys.argv[1:] == ['record']:
    records=[]
    for spec in specs:
        record=run(spec)
        assert record == run(spec), spec['id']
        records.append(record)
    target.write_text(''.join(json.dumps(record, ensure_ascii=True)+'\n' for record in records))
    print(json.dumps({'total':len(records),'repeat_exact':len(records), 'failed':sum(r['status'] != 0 for r in records)}))
else:
    binary=Path(sys.argv[1]).resolve()
    records=[json.loads(line) for line in target.read_text().splitlines()]
    differences=[]
    for record in records:
        actual=run(record['input'],binary)
        different=[key for key in ['stdout','stderr','status','files'] if record[key] != actual[key]]
        if different:
            differences.append({'id':record['input']['id'],'different':different,
                                'expected':{key:record[key] for key in different},
                                'actual':{key:actual[key] for key in different}})
    print(json.dumps({'total':len(records),'passed':len(records)-len(differences),'differences':differences},ensure_ascii=False,indent=2))
    sys.exit(bool(differences))
