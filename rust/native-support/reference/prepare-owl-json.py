"""Separate inputs/records: never replaces the 88 baseline records or previous gates."""
import base64
import hashlib
import json
from pathlib import Path
import sys
from importlib.util import module_from_spec, spec_from_file_location

here = Path(__file__).resolve().parent
loader = spec_from_file_location('owl_json_process', here / 'owl-json-process.py')
process = module_from_spec(loader)
loader.loader.exec_module(process)
cases = []


def add(name, jargon='{"entries":[]}', issues='{"issues":[]}', **kwargs):
    cases.append({'id': name, 'seed': kwargs.pop('seed', 0), 'now': process.NOW, 'jargonRaw': jargon, 'issuesRaw': issues, **kwargs})


def entry(field, raw):
    return '{"entries":[{"banned":"당해",' + json.dumps(field) + ':' + raw + '}]}'


for n, raw in enumerate(['NaN', 'Infinity', '-Infinity', '1e400', '-1e400', '0e400', '-0.0', '1.0', '1e0', '0.00001', '1e-6', '1e15', '1e16', '1e20', '1e21', '1.2345678901234567e-20', '1.7976931348623157e308', '5e-324', '-1e-400', '9223372036854775808', '-9223372036854775809', '1234567890123456789012345678901234567890']):
    add(f'number-unused-{n}', '{"entries":[],"metadata":' + raw + '}')
    add(f'number-alt-list-{n}', entry('alt', '[' + raw + ']'))
    add(f'number-cat-{n}', entry('cat', raw))
    add(f'number-banned-{n}', '{"entries":[{"banned":' + raw + '}]}')
for n, raw in enumerate(['NaNx', 'Infinityx', '-Infinityx', '+Infinity', '-NaN', 'nan', 'infinity', 'Inf', '1.e2', '1e+', '01', '-01', '.1', '--1']):
    add(f'constant-syntax-{n}', '{"entries":[],"x":' + raw + '}')
    add(f'constant-extra-{n}', raw)
add('constant-issues-syntax', '{"entries":[],"x":NaN}', '{"issues":[],"x":Infinityx}')
add('constant-issues-empty', '{"entries":[],"x":Infinity}', '')
for n, raw in enumerate(['"\\ud800"', '"\\udfff"', '"\\ud83d\\ude00"', '"\\ude00\\ud83d"', '"한글\\ud800😀\\udc00"', '"\\ud800\\ud800\\udc00"', '"\\ud83d\\ude00\\ud800"', '"\\ud800x\\udfff"', '"\\u0000\\u0001\\u001f"', '"\\u0085\\u00ad\\u200b\\u2028\\u2029\\ue000\\ufffe"', '"\\u0378\\U00000000"']):
    add(f'unicode-unused-{n}', '{"entries":[],"metadata":' + raw + '}')
    add(f'unicode-alt-{n}', entry('alt', raw))
    add(f'unicode-alt-list-{n}', entry('alt', '[' + raw + ']'))
    add(f'unicode-cat-{n}', entry('cat', raw))
    add(f'unicode-banned-{n}', '{"entries":[{"banned":' + raw + '}]}')
add('unicode-issue-contains', '{"entries":[{"banned":"당해","alt":"오늘😀"}]}', '{"issues":[{"agency":"기관\\ud800","original":"당해\\ud800","title":"😀"}]}')
add('unicode-issue-nomatch', '{"entries":[{"banned":"없는말"}]}', '{"issues":[{"agency":"기관\\ud800","original":"당해\\ud800","title":"😀"}]}')
add('unicode-key-ignored', '{"entries":[],"\\ud800":NaN,"\\ud83d\\ude00":Infinity}')
add('unicode-key-duplicate', '{"entr\\u0069es":null,"entries":[],"😀":1,"\\ud83d\\ude00":2}')
add('unicode-key-alt-dict', entry('alt', '[{"\\ud800":"\\udfff","한글😀":"\\u200b"}]'))
add('dict-repr-order', entry('alt', '[{"2":2,"1":1,"a":0,"2":3,"한글😀":true}]'))
add('repr-quotes', entry('alt', '["a\u0027b","a\\\"b","a\u0027\\\"b","\\\\\\t\\n\\r"]'))
for digits in [639, 640, 641, 4299, 4300, 4301, 4500]:
    for negative in [False, True]:
        raw = ('-' if negative else '') + '7' * digits
        add(f'int-digits-{digits}-{int(negative)}', '{"entries":[],"x":' + raw + '}')
    add(f'int-limit640-{digits}', '{"entries":[],"x":' + '7' * digits + '}', intLimit='640')
add('int-limit0-large', entry('alt', '[' + '8' * 4500 + ']'), intLimit='0')
for limit in ['-1', '1', '639', 'invalid', '640x', '4300 ', '+640', ' 640', '640']:
    add('int-env-' + str(len(cases)), intLimit=limit)
for kind in ['array', 'object', 'mixed']:
    for depth in [126, 127, 128, 129, 500, 960, 970, 975, 976, 977, 980, 985, 990, 992, 993, 994, 995, 996, 997, 998, 999, 1000, 1001, 1100, 4000]:
        if kind == 'array': raw = '[' * depth + '0' + ']' * depth
        elif kind == 'object': raw = '{"x":' * depth + '0' + '}' * depth
        else:
            opens = ['[' if i % 2 == 0 else '{"x":' for i in range(depth)]
            closes = [']' if i % 2 == 0 else '}' for i in reversed(range(depth))]
            raw = ''.join(opens) + '0' + ''.join(closes)
        add(f'nesting-{kind}-{depth}', '{"entries":[],"x":' + raw + '}')
for depth in [100, 500, 960, 975, 980, 990, 992, 993, 994, 995, 996]:
    add(f'repr-nesting-{depth}', entry('alt', '[' * depth + '"한글😀"' + ']' * depth))
for seed in [0, 1, 42, 4294967295]:
    add(f'set-number-equality-{seed}', '{"entries":[{"cat":false},{"cat":0},{"cat":-0.0},{"cat":null}]}', seed=seed)
    add(f'set-surrogate-hash-{seed}', '{"entries":[{"banned":"당해","cat":"한글😀"},{"banned":"소정","cat":"\\ud800"},{"banned":"기타","cat":"행정 관습어"}]}', seed=seed)
for name, value in [('nan', 'NaN'), ('positive-infinity', 'Infinity'), ('negative-infinity', '-Infinity')]:
    add('agency-' + name, '{"entries":[{"banned":"당해"}]}', '{"issues":[{"agency":' + value + ',"original":"당해"},{"agency":' + value + ',"title":"당해"}]}')
    add('set-' + name + '-repeat', '{"entries":[{"cat":' + value + '},{"cat":' + value + '}]}')
    add('alt-' + name + '-type', entry('alt', value))
old = {'type': 'file', 'base64': base64.b64encode('기존😀\n'.encode()).decode()}
for name, raw in [('accepted-nan', '{"entries":[],"x":NaN}'), ('rejected-surrogate', entry('alt', '"\\ud800"')), ('rejected-recursion', '{"entries":[],"x":' + '[' * 1100 + '0' + ']' * 1100 + '}')]:
    add('preexisting-' + name, raw, initial={'krds-ontology.owl': old, 'ontology-report.json': old})
add('partial-accepted-nan', '{"entries":[],"x":NaN}', initial={'ontology-report.json': {'type': 'directory'}})
add('partial-int-limit', entry('alt', '[' + '8' * 4500 + ']'), intLimit='0', initial={'ontology-report.json': {'type': 'directory'}})
add('write-owl-directory', '{"entries":[],"x":Infinity}', initial={'krds-ontology.owl': {'type': 'directory'}, 'ontology-report.json': old})

inputs = here / 'owl-json-inputs.jsonl'
inputs.write_text(''.join(json.dumps({'fn': 'exportOwlJson', 'args': [case]}, ensure_ascii=True) + '\n' for case in cases))
records = []
nondeterministic = []
for i, case in enumerate(cases):
    first = process.run(case)
    second = process.run(case)
    records.append({'fn': 'exportOwlJson', 'args': [case], 'ok': first})
    if first != second:
        nondeterministic.append({'input': case, 'first': first, 'second': second})
    if i % 50 == 0:
        print(f'recorded {i}/{len(cases)}', file=sys.stderr)
(here / 'owl-json-processes.jsonl').write_text(''.join(json.dumps(r, ensure_ascii=True) + '\n' for r in records))
(here / 'owl-json-nondeterministic.json').write_text(json.dumps(nondeterministic, ensure_ascii=True, indent=2) + '\n')
print(json.dumps({'processes': len(records), 'repeat_exact': len(records) - len(nondeterministic), 'nondeterministic': len(nondeterministic), 'runtime': sys.version, 'clock': process.NOW, 'source_sha256': hashlib.sha256((here / 'original/scripts/export-owl.py').read_bytes()).hexdigest()}))
