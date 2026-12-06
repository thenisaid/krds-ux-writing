#!/usr/bin/env python3
"""Recheck the reviewed JSON fix without changing previous observations."""
import hashlib
import json
import resource
import subprocess

import audit


def suppress_core():
    resource.setrlimit(resource.RLIMIT_CORE, (0, 0))


sources = []
for path in ('server.js', 'api/shared/generate-shared.js',
             'rust/domain-core/src/port/values.rs', 'rust/server-rs/src/port.rs',
             'rust/http-host/src/lib.rs', 'rust/final-audit/body-json-original.cjs'):
    _, entry = audit.consume(path, 'json-fix-follow-up-source')
    sources.append(entry)
_, binary = audit.consume('rust/final-audit/target/release/json-input',
                          'json-fix-follow-up-release-binary', snapshot=False)
prior = json.loads((audit.OUT / 'json-observations-final.json').read_text())
original = {row['label']: row for row in prior['observations']
            if row['platform'] == 'original'}
inputs = [('nested ignored array ' + str(n),
           ('{"padding":' + '[' * n + 'null' + ']' * n + '}').encode())
          for n in (64, 512, 2048, 8192, 16384, 32768)]
inputs.extend([
    ('literal reserved-marker agency object', b'{"agencyName":{"$utf16":[65]}}'),
    ('literal object16 agency object', b'{"agencyName":{"$object16":[["name","A"]]}}'),
])
deep = '[' * 8192 + 'null' + ']' * 8192
for field in ('agencyName', 'agencyType', 'mode', 'samples',
              'screenType', 'toneTarget', 'taskBrief'):
    inputs.append(('deep recognized field ' + field,
                   ('{"' + field + '":' + deep + '}').encode()))
inputs.extend([
    ('deep ignored object', ('{"padding":' + '{"x":' * 8192 +
                            'null' + '}' * 8192 + '}').encode()),
    ('deep duplicate replacement', ('{"padding":' + deep + ',"padding":null}').encode()),
    ('deep malformed unfinished array', ('{"padding":' + '[' * 8192 + 'null').encode()),
])
environment = {'PATH': '/usr/bin:/bin', 'LANG': 'en_US.UTF-8'}
rows = []
for label, body in inputs:
    pair = []
    for platform, argv in (
        ('original', ['/opt/homebrew/opt/node@22/bin/node',
                      str(audit.OUT / 'body-json-original.cjs')]),
        ('rust-release', [str(audit.OUT / 'target/release/json-input')]),
    ):
        run = subprocess.run(argv, input=body, env=environment, capture_output=True,
                             timeout=10, preexec_fn=suppress_core)
        try:
            response = json.loads(run.stdout)
        except ValueError:
            response = None
        pair.append({'platform': platform, 'exit': run.returncode, 'response': response,
                     'stderr': run.stderr.decode(errors='replace')})
    left, right = pair
    matched = (left['exit'] == right['exit'] == 0 and left['response'] is not None and
               right['response'] is not None and
               all(left['response'][key] == right['response'][key]
                   for key in ('status', 'body')))
    previous = original.get(label)
    baseline_equal = (previous is None or
                      (previous['body_sha256'] == hashlib.sha256(body).hexdigest() and
                       previous['exit'] == left['exit'] and
                       previous['response'] == left['response']))
    rows.append({'label': label, 'body_bytes': len(body),
                 'body_sha256': hashlib.sha256(body).hexdigest(), 'runs': pair,
                 'matched': matched, 'prior_original_baseline_unchanged': baseline_equal})
result = {'checked_at': audit.now(), 'sources': sources, 'release_binary': binary,
          'qualification': 'Fresh optimized native host on a 2 MiB worker stack; '
                           'actual original handler and controlled early branches; '
                           'no listener, credentials or outbound request. This does '
                           'not qualify workerd or all other parser consumers.',
          'cases': len(rows), 'matched': sum(r['matched'] for r in rows), 'rows': rows}
audit.save('json-fix-follow-up.json', result)
print(json.dumps({'cases': result['cases'], 'matched': result['matched'],
                  'prior_original_baseline_unchanged': all(r['prior_original_baseline_unchanged']
                                                          for r in rows),
                  'release_sha256': binary['sha256'],
                  'mismatches': [r for r in rows if not r['matched']]},
                 ensure_ascii=False, indent=2))
