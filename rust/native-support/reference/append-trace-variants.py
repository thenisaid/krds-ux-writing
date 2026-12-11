"""Retain static source stack variants, never recorded inputs or final errors."""
import json
from pathlib import Path
here = Path(__file__).resolve().parent
frames = json.loads((here / 'owl-trace-frames.json').read_text())
target = here.parent / 'assets/python-trace-frames.json'
assets = json.loads(target.read_text())
for suffix, name in [('value', 'json-boundary-0'), ('extra', 'json-boundary-10'),
                     ('bom', 'json-boundary-17')]:
    frame = frames[name]
    assets['parse_jargon_' + suffix] = frame
    assets['parse_issues_' + suffix] = frame.replace('line 98,', 'line 99,').replace(
        'jargon_data  = json.load(open(JARGON_PATH,',
        'issues_data  = json.load(open(ISSUES_PATH,')
assets['decode_jargon'] = frames['json-file-utf8-0']
assets['decode_issues'] = frames['issues-file-utf8']
target.write_text(json.dumps(assets, ensure_ascii=False, indent=2) + '\n')
