"""Record further native filesystem and byte boundaries before port changes."""
import base64
import json
from pathlib import Path
here = Path(__file__).resolve().parent
target = here / 'switch-inputs.jsonl'
lines = target.read_text().splitlines()
ids = {json.loads(line)['args'][0]['id'] for line in lines}
def file(text, mode=0o644):
    return {'type': 'file', 'mode': mode, 'base64': base64.b64encode(text.encode()).decode()}
specs = [
    {'id': 'env-directory-cloud-backup', 'steps': [['cloud']], 'files': {
        '.env': {'type': 'directory'}, '.env.cloud-backup': file('ANTHROPIC_API_KEY=dummy-cloud\n')}},
    {'id': 'env-directory-cloud-empty', 'steps': [['cloud']], 'files': {'.env': {'type': 'directory'}}},
    {'id': 'backup-dangling-parent', 'steps': [['local']], 'files': {
        '.env': file('ANTHROPIC_API_KEY=dummy-original\n'),
        '.env.cloud-backup': {'type': 'symlink', 'target': 'missing-parent/backup'}}},
    {'id': 'env-dangling-parent', 'steps': [['local']], 'files': {
        '.env': {'type': 'symlink', 'target': 'missing-parent/env'}}},
    {'id': 'same-file-backup', 'steps': [['local']], 'files': {
        'backup-target': file('ANTHROPIC_API_KEY=dummy-same\n'),
        '.env': {'type': 'symlink', 'target': 'backup-target'},
        '.env.cloud-backup': {'type': 'symlink', 'target': 'backup-target'}}},
    {'id': 'executable-env', 'steps': [['local'], ['cloud']], 'files': {
        '.env': file('# 한글😀\nANTHROPIC_API_KEY=dummy-executable\n', 0o777)}},
    {'id': 'readonly-env', 'steps': [['local'], ['cloud']], 'files': {
        '.env': file('ANTHROPIC_API_KEY=dummy-readonly\n', 0o400)}},
    {'id': 'nul-unrelated', 'steps': [['local'], ['cloud']], 'files': {
        '.env': file('# 한글😀\x00경계\nANTHROPIC_API_KEY=dummy-binary\n')}},
]
for spec in specs:
    if spec['id'] not in ids:
        lines.append(json.dumps({'fn': 'switchAi', 'args': [spec]}, ensure_ascii=True))
target.write_text('\n'.join(lines) + '\n')
print(json.dumps({'total': len(lines), 'added': len(specs)}))
