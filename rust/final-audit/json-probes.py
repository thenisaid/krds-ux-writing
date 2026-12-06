#!/usr/bin/env python3
"""Finite deep-JSON HTTP probes without listeners or outbound traffic."""
import hashlib
import json
import resource
import subprocess

import audit

def suppress_core():
    resource.setrlimit(resource.RLIMIT_CORE, (0, 0))

inputs = [('nested ignored array ' + str(n), ('{"padding":' + '[' * n + 'null' + ']' * n + '}').encode())
          for n in (64, 512, 2048, 8192, 16384, 32768)]
inputs.extend([
    ('literal reserved-marker agency object', b'{"agencyName":{"$utf16":[65]}}'),
    ('literal object16 agency object', b'{"agencyName":{"$object16":[["name","A"]]}}'),
])
sources = []
for name in ['server.js', 'api/shared/generate-shared.js', 'rust/domain-core/src/port/values.rs',
             'rust/server-rs/src/port.rs', 'rust/http-host/src/lib.rs']:
    _, entry = audit.consume(name, 'deep-json-reproduction-source')
    sources.append(entry)
binary, entry = audit.consume('rust/final-audit/target/release/json-input', 'deep-json-rust-probe-binary', snapshot=False)
rows = []
environment = {'PATH': '/usr/bin:/bin', 'LANG': 'en_US.UTF-8'}
for label, body in inputs:
    for name, argv in [
        ('original', ['/opt/homebrew/opt/node@22/bin/node', str(audit.OUT / 'body-json-original.cjs')]),
        ('rust-release', [str(audit.OUT / 'target/release/json-input')]),
    ]:
        result = subprocess.run(argv, input=body, env=environment, capture_output=True, timeout=10, preexec_fn=suppress_core)
        try:
            response = json.loads(result.stdout)
        except ValueError:
            response = None
        rows.append({'label': label, 'platform': name, 'body_bytes': len(body),
                     'body_sha256': hashlib.sha256(body).hexdigest(), 'exit': result.returncode,
                     'response': response, 'stderr': result.stderr.decode(errors='replace')})
evidence = {'checked_at': audit.now(), 'rust_probe': entry, 'sources': sources,
            'qualification': 'release Rust host on a 2 MiB worker stack; original real handler with controlled Origin/rate helpers and exact original object predicate; no startup/filesystem/transport execution',
            'observations': rows}
audit.save('json-observations-final.json', evidence)
print(json.dumps(evidence, ensure_ascii=False, indent=2))
