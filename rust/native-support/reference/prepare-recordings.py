"""Generate inputs and data-only assets before any Rust implementation."""
import ast
import base64
import hashlib
import json
from pathlib import Path
import unicodedata

here = Path(__file__).resolve().parent
owned = here.parent
source = (here / 'original/scripts/export-owl.py').read_text()
names = {'NS_KRDS', 'NS_OWL', 'NS_RDF', 'NS_RDFS', 'NS_XSD', 'PRINCIPLES',
         'CAT_TO_PRINCIPLE', 'AGENCIES', 'SEVERITY_MAP', 'CLASSES', 'OBJ_PROPS', 'DT_PROPS'}
constants = {}
for node in ast.parse(source).body:
    if isinstance(node, ast.Assign) and isinstance(node.targets[0], ast.Name) and node.targets[0].id in names:
        constants[node.targets[0].id] = ast.literal_eval(node.value)
(owned / 'assets/owl-constants.json').write_text(json.dumps(constants, ensure_ascii=False, indent=2) + '\n')
ranges, start, last = [], None, None
for cp in range(0x110000):
    if chr(cp).isalnum():
        if start is None: start = cp
        last = cp
    elif start is not None:
        ranges.append([start, last]); start = None
if start is not None: ranges.append([start, last])
(owned / 'assets/python-alnum.json').write_text(json.dumps({'unicode_version': unicodedata.unidata_version, 'ranges': ranges}) + '\n')
hashes = {}
for relative in ['scripts/export-owl.py', 'scripts/switch-ai-mode.sh', 'krds-extension/scripts/verify-real-chrome.py', 'jargon-dictionary.json', 'agency-issues.json']:
    hashes[relative] = hashlib.sha256((here / 'original' / relative).read_bytes()).hexdigest()
(here / 'original-sha256.json').write_text(json.dumps(hashes, indent=2) + '\n')

now = '2026-12-05T12:34:56.123456'
def owl(name, entries, source_issues, **extra):
    return {'fn': 'exportOwl', 'args': [{'id': name, 'now': now, 'seed': 0, 'jargon': {'entries': entries}, 'issues': {'issues': source_issues}, **extra}]}
owl_cases = [owl('empty', [], []), owl('full', json.loads((here / 'original/jargon-dictionary.json').read_text())['entries'], json.loads((here / 'original/agency-issues.json').read_text())['issues'])]
entries = [
    {'banned': '구비😀서류 & <신청>', 'alt': '신청 "자료"\t😀\n두 번째', 'cat': '행정 관습어'},
    {'banned': '구비', 'alt': '준비', 'cat': '전문 용어'},
    {'banned': '구비', 'alt': '또 다른', 'cat': '과도한 수식'},
    {'banned': '', 'bannedRegex': '[가-힣]+', 'cat': '이중 부정'},
    {'bannedRegex': '', 'alt': 'skip', 'cat': '과도한 경어'},
    {'banned': 'é²Ⅳ＿한글', 'alt': '가😀' * 20, 'cat': '새 😀 범주'},
    {'banned': '  ___  ', 'cat': ''},
    {'banned': 'regex_3'},
    {'banned': '둘\r\n셋', 'alt': 'one\r\ntwo', 'cat': '에러 메시지'},
]
issues = [{'agency': 'hometax', 'title': '구비', 'original': '구비😀서류 & <신청> 구비'}, {'agency': 'unknown😀', 'original': '구비 regex_3'}, {'agency': 'hometax', 'title': 'é²Ⅳ＿한글'}, {'agency': '', 'original': '구비'}, {'agency': 'jeongbu24', 'title': '구비'}]
for seed in [0, 1, 42, 4294967295]:
    owl_cases.append(owl('unicode-seed-' + str(seed), entries, issues, seed=seed))
for count in [1, 4, 5, 8, 18, 19, 32, 64, 100, 400]:
    categories = ['범주😀' + str(i) for i in range(count)]
    owl_cases.append(owl('set-' + str(count), [{'banned': '용어' + str(i), 'cat': cat} for i, cat in enumerate(categories)], [], seed=42))
owl_cases.extend([
    owl('no-micros', [], [], now='2024-02-29T00:00:00'),
    owl('missing-entries', [], [], jargon={}),
    owl('missing-issues', [], [], issues={}),
    owl('bad-entries-type', [], [], jargon={'entries': None}),
    owl('bad-issue', [], [None]),
    owl('bad-entry', [None], []),
    owl('null-category', [{'banned': '용어', 'cat': None}], []),
    owl('int-category', [{'banned': '용어', 'cat': 7}], []),
    owl('list-category', [{'banned': '용어', 'cat': []}], []),
    owl('int-banned', [{'banned': 7}], [{'original': '표현'}]),
    owl('int-banned-no-issues', [{'banned': 7}], []),
    owl('null-alt', [{'banned': '표현', 'alt': None}], []),
    owl('null-original', [], [{'original': None}]),
    owl('null-agency', [{'banned': '표현'}], [{'agency': None, 'original': '표현'}]),
    owl('invalid-control', [{'banned': '용\x01어'}], []),
    owl('malformed-json', [], [], jargonRaw='{oops'),
    owl('missing-file', [], [], missing=['/virtual/krds/jargon-dictionary.json']),
    owl('escape-attributes', [{'banned': '"\t<&\n𐐀\r', 'cat': 'quote\t\n\r<&"'}], []),
])
(here / 'owl-inputs.jsonl').write_text(''.join(json.dumps(x, ensure_ascii=True) + '\n' for x in owl_cases))

def file(text, mode=0o644): return {'type': 'file', 'mode': mode, 'base64': base64.b64encode(text.encode()).decode()}
switch_cases = []
def switch(name, files, steps): switch_cases.append({'fn': 'switchAi', 'args': [{'id': name, 'files': files, 'steps': steps}]})
switch('absent-default', {}, [[]])
switch('absent-invalid', {}, [['nonsense']])
switch('empty-arg', {}, [['', 'ignored']])
switch('cloud-empty', {}, [['cloud']])
switch('local-cloud', {'.env': file('# 더미 비밀😀\nANTHROPIC_BASE_URL=https://cloud.test\nANTHROPIC_API_KEY=dummy-key\nOTHER=가나다\n')}, [['local'], ['local'], ['cloud'], ['cloud']])
switch('already-local', {'.env': file('ANTHROPIC_BASE_URL=http://localhost:8200/krds\nANTHROPIC_API_KEY=other-dummy\n')}, [['local'], ['cloud']])
switch('duplicates', {'.env': file('ANTHROPIC_BASE_URL=x\nANTHROPIC_API_KEY=dummy-first\nANTHROPIC_BASE_URL=y\nANTHROPIC_API_KEY=dummy-last\n')}, [['local'], ['cloud']])
switch('cloud-local-key', {'.env': file('ANTHROPIC_API_KEY=local-llm\nANTHROPIC_API_KEY=dummy-second\nOTHER=😀\n')}, [['cloud']])
switch('cloud-real-key', {'.env': file('ANTHROPIC_API_KEY=dummy-cloud\n')}, [['cloud', 'ignored']])
switch('crlf', {'.env': file('# 주석\r\nANTHROPIC_BASE_URL=http://localhost:8200/krds\r\nANTHROPIC_API_KEY=local-llm\r\nLAST=끝\r\n')}, [['local'], ['cloud']])
switch('no-final-lf', {'.env': file('OTHER=끝😀')}, [['local'], ['cloud']])
switch('spaces', {'.env': file(' ANTHROPIC_API_KEY=spaced-dummy\nexport ANTHROPIC_BASE_URL=x\nANTHROPIC_API_KEY =spaced\n\n# A\n')}, [['local'], ['cloud']])
switch('existing-backup', {'.env': file('ANTHROPIC_API_KEY=dummy-current\n', 0o640), '.env.cloud-backup': file('ANTHROPIC_API_KEY=dummy-backup\n', 0o600)}, [['local'], ['cloud']])
switch('env-symlink', {'env-target': file('ANTHROPIC_API_KEY=dummy-link\n', 0o640), '.env': {'type': 'symlink', 'target': 'env-target'}}, [['local'], ['cloud']])
switch('backup-symlink', {'.env': file('ANTHROPIC_API_KEY=dummy-env\n'), 'backup-target': file('ANTHROPIC_API_KEY=dummy-target\n', 0o640), '.env.cloud-backup': {'type': 'symlink', 'target': 'backup-target'}}, [['local'], ['cloud']])
switch('invalid-existing', {'.env': file('ANTHROPIC_API_KEY=dummy\r\n', 0o640)}, [['invalid']])
switch('backup-directory', {'.env': file('ANTHROPIC_API_KEY=dummy-current\n'), '.env.cloud-backup': {'type': 'directory'}}, [['local'], ['cloud']])
switch('env-directory', {'.env': {'type': 'directory'}}, [['local']])
(here / 'switch-inputs.jsonl').write_text(''.join(json.dumps(x, ensure_ascii=True) + '\n' for x in switch_cases))

passing = {'backdrop_present_before_sample': True, 'live_region_after_sample': '16건 발견했습니다. 😀', 'mark_count_after_sample': 16, 'popover_visible_after_click': True, 'popover_text': '구비 → 준비'}
chrome_cases = [passing, {}, {**passing, 'live_region_after_sample': '15건 발견'}, {**passing, 'mark_count_after_sample': 0}, {**passing, 'popover_text': ''}, {**passing, 'backdrop_present_before_sample': 1}, {**passing, 'popover_visible_after_click': 1}, {**passing, 'popover_text': '\n'}, {**passing, 'mark_count_after_sample': -1}, {**passing, 'mark_count_after_sample': None}, {**passing, 'live_region_after_sample': None}, {**passing, 'live_region_after_sample': ['16건 발견']}, {**passing, 'live_region_after_sample': 16}, {**passing, 'mark_count_after_sample': '16'}, {**passing, 'popover_text': []}]
(here / 'chrome-inputs.jsonl').write_text(''.join(json.dumps({'fn': 'validateChrome', 'args': [x]}, ensure_ascii=True) + '\n' for x in chrome_cases))
print(json.dumps({'owl': len(owl_cases), 'switch': len(switch_cases), 'chrome': len(chrome_cases), 'unicode': unicodedata.unidata_version, 'ranges': len(ranges)}))

