#!/usr/bin/env python3
"""Qualify the newly changed asset selector in a separate private build."""
import importlib.util
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import time
import tomllib

sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location('current_audit', Path(__file__).with_name('audit-current.py'))
a = importlib.util.module_from_spec(spec)
spec.loader.exec_module(a)
probe = a.OUT / 'asset-seal-probe'
target = a.OUT / 'asset-probe-target-seal'
temporary = a.OUT / 'asset-probe-tmp-seal'
cache = a.OUT / 'pinned-cargo-home'
temporary.mkdir(exist_ok=True)
if not (cache / 'config.toml').is_file():
    raise SystemExit('The existing private offline registry cache is required; no installation is authorized')
lock, initial_lock = a.consume('rust/http-host/Cargo.lock', 'asset-seal-probe-lock-input')
root_entry = b'\n[[package]]\nname = "krds-final-source-seal-probe"\nversion = "0.0.0"\ndependencies = [\n "krds-generation-core",\n "krds-http-host",\n "serde_json",\n "tokio",\n]\n'
if (probe / 'Cargo.lock').exists():
    raise SystemExit('Preserve the first seal-probe build; a new attempt needs a new name')
(probe / 'Cargo.lock').write_bytes(lock + root_entry)
sources = ['rust/http-host/src/lib.rs', 'rust/http-host/src/preview.rs',
           'rust/http-host/Cargo.toml', 'rust/http-host/Cargo.lock',
           'rust/package/src/lib.rs', 'rust/package/src/site.rs',
           'rust/package/Cargo.toml', 'rust/package/Cargo.lock',
           'rust/web/host/boot.js', 'rust/server-rs/src/port.rs',
           'rust/domain-core/src/port/values.rs',
           'rust/research/platform-runner/src/lib.rs']
before = {path: a.consume(path, 'asset-seal-probe-source-before')[1] for path in sources}
environment = {'PATH': os.environ.get('PATH', ''), 'CARGO_HOME': str(cache),
               'CARGO_TARGET_DIR': str(target), 'CARGO_NET_OFFLINE': 'true',
               'RUSTUP_TOOLCHAIN': '1.99.1', 'CARGO_BUILD_JOBS': '4',
               'CARGO_TERM_COLOR': 'never', 'TMPDIR': str(temporary), 'LANG': 'C.UTF-8'}
for key in ('HOME', 'RUSTUP_HOME'):
    if key in os.environ:
        environment[key] = os.environ[key]
commands = []
limit = 16 * 1024 * 1024


def run(label, argv, timeout):
    start = time.monotonic()
    result = subprocess.run(argv, cwd=a.ROOT, env=environment, capture_output=True, timeout=timeout)
    outputs = {}
    for kind, raw in [('stdout', result.stdout), ('stderr', result.stderr)]:
        path = a.OUT / (label + '.' + kind)
        path.write_bytes(raw[:limit])
        outputs[kind] = {'path': str(path.relative_to(a.ROOT)), 'bytes': len(raw),
                         'sha256': a.sha(raw), 'truncated': len(raw) > limit}
    commands.append({'argv': argv, 'cwd': str(a.ROOT), 'environment_keys': sorted(environment),
                     'cargo_home': str(cache), 'cargo_target_dir': str(target),
                     'toolchain': '1.99.1', 'offline': True, 'timeout_seconds': timeout,
                     'output_limit_bytes_per_stream': limit, 'outputs': outputs,
                     'exit_code': result.returncode, 'elapsed_seconds': time.monotonic() - start})
    a.save('asset-seal-probe-commands.json', {'initial_http_host_lock': initial_lock,
           'commands': commands, 'private_cache_config_sha256': a.sha((cache / 'config.toml').read_bytes()),
           'lock_policy': 'Seed the unchanged host lock; Cargo may update only this new private probe lock for the newly added krds-package dependency.'})
    if result.returncode:
        print(json.dumps(commands[-1], indent=2))
        raise SystemExit(result.returncode)
    return result.stdout


rustup = shutil.which('rustup')
if rustup is None:
    raise SystemExit('Pinned rustup executable not available')
run('asset-seal-probe-build', [rustup, 'run', '1.99.1', 'cargo', 'build', '--offline',
                              '--manifest-path', str(probe / 'Cargo.toml')], 300)
binary = target / 'debug/krds-final-source-seal-probe'
_, executable = a.consume(binary, 'current-asset-seal-probe-binary', snapshot=False)
environment = {'PATH': '', 'TMPDIR': str(temporary), 'LANG': 'C.UTF-8'}
raw = run('asset-seal-probe-result', [str(binary), str(a.ROOT), str(a.PACKAGE / 'site')], 30)
result = json.loads(raw)
after = {path: a.consume(path, 'asset-seal-probe-source-after')[1] for path in sources}
result['binary'] = executable
result['source_before'] = before
result['source_after'] = after
result['source_changed_during_probe'] = [path for path in sources if before[path]['sha256'] != after[path]['sha256']]
resolved_raw, resolved = a.consume(probe / 'Cargo.lock', 'asset-seal-probe-resolved-private-lock')
result['initial_lock'] = initial_lock
result['resolved_private_lock'] = resolved


def packages(raw):
    return {(item['name'], item['version'], item.get('source')): item
            for item in tomllib.loads(raw.decode())['package']}


expected = packages(lock)
actual = packages(resolved_raw)
result['unchanged_host_descriptor_count'] = sum(actual.get(key) == value for key, value in expected.items())
result['initial_host_descriptor_count'] = len(expected)
result['changed_existing_descriptors'] = [{'key': list(key), 'before': value, 'after': actual.get(key)}
                                        for key, value in expected.items() if actual.get(key) != value]
result['additional_probe_descriptors'] = [list(key) for key in actual.keys() - expected.keys()]
result['current_root_lock_unchanged'] = before['rust/http-host/Cargo.lock']['sha256'] == after['rust/http-host/Cargo.lock']['sha256']
a.save('asset-seal-probe.json', result)
print(json.dumps({key: result[key] for key in ('observations', 'listeners_opened', 'upstream_calls',
      'source_changed_during_probe', 'unchanged_host_descriptor_count', 'initial_host_descriptor_count',
      'changed_existing_descriptors', 'additional_probe_descriptors', 'current_root_lock_unchanged')}, indent=2))
