#!/usr/bin/env python3
"""Compile the read-only probe offline in this review's exclusive target."""
import importlib.util
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import time

sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location('current_audit', Path(__file__).with_name('audit-current.py'))
a = importlib.util.module_from_spec(spec)
spec.loader.exec_module(a)
probe = a.OUT / 'asset-probe'
target = a.OUT / 'asset-probe-target'
temporary = a.OUT / 'asset-probe-tmp'
temporary.mkdir(exist_ok=True)
lock, lock_entry = a.consume('rust/http-host/Cargo.lock', 'asset-probe-initial-lock')
(probe / 'Cargo.lock').write_bytes(lock)
rustup = shutil.which('rustup')
if not rustup:
    raise SystemExit('Pinned rustup unavailable')
environment = {'PATH': os.environ.get('PATH', ''), 'RUSTUP_TOOLCHAIN':'1.99.1',
               'CARGO_TARGET_DIR':str(target), 'CARGO_NET_OFFLINE':'true', 'CARGO_TERM_COLOR':'never',
               'CARGO_BUILD_JOBS':'4', 'TMPDIR':str(temporary), 'LANG':'C.UTF-8'}
# Preserve only tool-discovery paths; never inherit API/token/proxy variables.
for key in ('HOME','CARGO_HOME','RUSTUP_HOME'):
    if key in os.environ:
        environment[key] = os.environ[key]
commands = []
limit = 16 * 1024 * 1024


def run(label, argv, timeout):
    start = time.monotonic()
    result = subprocess.run(argv, cwd=a.ROOT, env=environment, capture_output=True, timeout=timeout)
    for kind, data in [('stdout',result.stdout),('stderr',result.stderr)]:
        (a.OUT / (label + '.' + kind)).write_bytes(data[:limit])
    commands.append({'label':label,'argv':argv,'cwd':str(a.ROOT),'environment_keys':sorted(environment),
                     'toolchain':'1.99.1','offline':True,'timeout_seconds':timeout,'output_limit_bytes_per_stream':limit,
                     'stdout_bytes':len(result.stdout),'stderr_bytes':len(result.stderr),'exit_code':result.returncode,
                     'stdout_sha256':a.sha(result.stdout),'stderr_sha256':a.sha(result.stderr),
                     'truncated':len(result.stdout)>limit or len(result.stderr)>limit,'elapsed_seconds':time.monotonic()-start})
    a.save('asset-probe-commands.json', {'initial_http_host_lock':lock_entry,'commands':commands})
    if result.returncode:
        print(json.dumps(commands[-1], indent=2))
        raise SystemExit(result.returncode)
    return result.stdout


run('asset-probe-lock', [rustup,'run','1.99.1','cargo','generate-lockfile','--offline','--manifest-path',str(probe/'Cargo.toml')],60)
run('asset-probe-build', [rustup,'run','1.99.1','cargo','build','--offline','--locked','--manifest-path',str(probe/'Cargo.toml')],240)
binary = target / 'debug/krds-final-source-asset-probe'
_, executable = a.consume(binary, 'in-memory-native-asset-probe', snapshot=False)
environment = {'PATH':'','TMPDIR':str(temporary),'LANG':'C.UTF-8'}
raw = run('asset-probe-result',[str(binary),str(a.ROOT),str(a.PACKAGE/'site')],30)
result = json.loads(raw)
result['binary'] = executable
result['initial_lock_sha256'] = a.sha(lock)
result['resolved_probe_lock_sha256'] = a.sha((probe/'Cargo.lock').read_bytes())
result['input_hashes'] = {}
for label in ['rust/http-host/src/lib.rs','rust/server-rs/src/port.rs','generator/app.js','krds-lint.js','index.html']:
    _, entry = a.consume(label,'asset-probe-read-only-source',snapshot=False)
    result['input_hashes'][label] = entry['sha256']
a.save('asset-root-probe.json',result)
print(json.dumps(result,indent=2))
