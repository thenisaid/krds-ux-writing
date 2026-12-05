#!/usr/bin/env python3
"""Repeat the static probe with exact host dependency descriptors and private cache."""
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
probe = a.OUT / 'asset-probe-pinned'
target = a.OUT / 'asset-probe-target-pinned'
temporary = a.OUT / 'asset-probe-tmp-pinned'
cache = a.OUT / 'pinned-cargo-home'
for path in (probe/'src', temporary, cache):
    path.mkdir(parents=True, exist_ok=True)
manifest_raw = (a.OUT/'asset-probe/Cargo.toml').read_bytes()
source_raw = (a.OUT/'asset-probe/src/main.rs').read_bytes()
(probe/'Cargo.toml').write_bytes(manifest_raw)
(probe/'src/main.rs').write_bytes(source_raw)
lock, lock_entry = a.consume('rust/http-host/Cargo.lock','pinned-asset-probe-exact-lock')
root_entry = b'\n[[package]]\nname = "krds-final-source-asset-probe"\nversion = "0.0.0"\ndependencies = [\n "krds-generation-core",\n "krds-http-host",\n "serde_json",\n "tokio",\n]\n'
(probe/'Cargo.lock').write_bytes(lock + root_entry)
original_cache = Path(os.environ.get('CARGO_HOME', str(Path.home()/'.cargo')))
sources = list((original_cache/'registry/src').glob('index.crates.io-*'))
if len(sources) != 1:
    raise SystemExit('Expected one already cached crates.io directory; no tool installation is authorized')
registry = cache/'registry'
registry.mkdir(exist_ok=True)
# Seed only public cached registry metadata and immutable crate archives. Cargo
# unpacks into this private home, without touching the original registry source.
if not (registry/'index').exists():
    shutil.copytree(original_cache/'registry/index', registry/'index')
for original in (original_cache/'registry/cache').glob('*/*.crate'):
    private = registry/'cache'/original.parent.name/original.name
    private.parent.mkdir(parents=True,exist_ok=True)
    if not private.exists():
        private.symlink_to(original)
config = '[net]\noffline = true\n'
(cache/'config.toml').write_text(config)
rustup = shutil.which('rustup')
environment = {'PATH':os.environ.get('PATH',''),'CARGO_HOME':str(cache),'CARGO_TARGET_DIR':str(target),
               'CARGO_NET_OFFLINE':'true','RUSTUP_TOOLCHAIN':'1.99.1','CARGO_BUILD_JOBS':'4',
               'CARGO_TERM_COLOR':'never','TMPDIR':str(temporary),'LANG':'C.UTF-8'}
for key in ('HOME','RUSTUP_HOME'):
    if key in os.environ:
        environment[key] = os.environ[key]
commands = []
limit = 16 * 1024 * 1024


def run(label, argv, timeout):
    start = time.monotonic()
    result = subprocess.run(argv,cwd=a.ROOT,env=environment,capture_output=True,timeout=timeout)
    for kind,data in [('stdout',result.stdout),('stderr',result.stderr)]:
        (a.OUT/(label+'.'+kind)).write_bytes(data[:limit])
    commands.append({'argv':argv,'cwd':str(a.ROOT),'environment_keys':sorted(environment),
                     'cargo_home':str(cache),'cargo_target_dir':str(target),'cached_dependency_source_read_only':str(sources[0]),
                     'toolchain':'1.99.1','offline':True,'timeout_seconds':timeout,'output_limit_bytes_per_stream':limit,
                     'stdout_bytes':len(result.stdout),'stderr_bytes':len(result.stderr),'exit_code':result.returncode,
                     'stdout_sha256':a.sha(result.stdout),'stderr_sha256':a.sha(result.stderr),
                     'truncated':len(result.stdout)>limit or len(result.stderr)>limit,'elapsed_seconds':time.monotonic()-start})
    a.save('asset-probe-pinned-commands-attempt2.json',{'initial_http_host_lock':lock_entry,'commands':commands,
                                           'cache_config_sha256':a.sha(config.encode())})
    if result.returncode:
        print(json.dumps(commands[-1],indent=2))
        raise SystemExit(result.returncode)
    return result.stdout


run('asset-probe-pinned-build-attempt2',[rustup,'run','1.99.1','cargo','build','--offline','--locked','--manifest-path',str(probe/'Cargo.toml')],240)
binary = target/'debug/krds-final-source-asset-probe'
_, executable = a.consume(binary,'exact-dependency-in-memory-asset-probe',snapshot=False)
environment = {'PATH':'','TMPDIR':str(temporary),'LANG':'C.UTF-8'}
raw = run('asset-probe-pinned-result-attempt2',[str(binary),str(a.ROOT),str(a.PACKAGE/'site')],30)
result = json.loads(raw)
result['binary'] = executable
result['initial_lock_sha256'] = a.sha(lock)
result['resolved_probe_lock_sha256'] = a.sha((probe/'Cargo.lock').read_bytes())
def packages(raw):
    return {(p['name'],p['version'],p.get('source')):p for p in tomllib.loads(raw.decode())['package']}
expected = packages(lock)
actual = packages((probe/'Cargo.lock').read_bytes())
result['exact_host_dependency_descriptors'] = all(actual.get(k)==v for k,v in expected.items())
result['host_dependency_count'] = len(expected)
result['additional_probe_packages'] = [list(k) for k in actual.keys()-expected.keys()]
result['input_hashes'] = {}
for label in ['rust/http-host/src/lib.rs','rust/server-rs/src/port.rs','generator/app.js','krds-lint.js','index.html']:
    _, entry = a.consume(label,'pinned-asset-probe-read-only-source',snapshot=False)
    result['input_hashes'][label] = entry['sha256']
a.save('asset-root-probe-pinned.json',result)
print(json.dumps(result,indent=2))
