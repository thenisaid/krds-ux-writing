#!/usr/bin/env python3
"""Freeze native source/cache inputs in owned storage for an offline pinned build."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tomllib
sys.dont_write_bytecode = True
from audit import OUT, ROOT, consume, now, save

def main():
    target = OUT / 'target'
    source = target / 'native-source'
    cache = target / 'cargo-home'
    source.mkdir(parents=True, exist_ok=False)
    cache.mkdir(parents=True, exist_ok=False)
    pending = [ROOT / 'rust/tools', ROOT / 'rust/cli']
    crates = set()
    rows = []
    while pending:
        crate = pending.pop().resolve()
        if crate in crates:
            continue
        crates.add(crate)
        raw, entry = consume(crate / 'Cargo.toml', 'native-build-manifest')
        doc = tomllib.loads(raw.decode())
        dependency_maps = [doc.get(key, {}) for key in
                           ('dependencies', 'dev-dependencies', 'build-dependencies')]
        for target_doc in doc.get('target', {}).values():
            dependency_maps += [target_doc.get(key, {}) for key in
                                ('dependencies', 'dev-dependencies', 'build-dependencies')]
        for dependencies in dependency_maps:
            for value in dependencies.values():
                if isinstance(value, dict) and 'path' in value:
                    pending.append(crate / value['path'])
    for crate in sorted(crates):
        for path in sorted(crate.rglob('*')):
            rel = path.relative_to(crate)
            if any(part in ('target', '.git', 'node_modules', '__pycache__', '.rust-anything')
                   for part in rel.parts):
                continue
            if not path.is_file():
                continue
            if not (len(rel.parts) == 1 and path.name in ('Cargo.toml', 'Cargo.lock', 'build.rs')) and not (
                    rel.parts[0] == 'assets' or rel.parts[0] == 'src' and path.suffix in ('.rs', '.json', '.js')):
                continue
            raw, entry = consume(path, 'frozen-native-build-source')
            dest = source / path.relative_to(ROOT)
            dest.parent.mkdir(parents=True, exist_ok=True)
            dest.write_bytes(raw)
            dest.chmod(0o444)
            rows.append(entry)
    for name in ('rust/web-common/assets/navigation.json',
                 'rust/web-product/host/offline-loader.js'):
        path = ROOT / name
        raw, entry = consume(path, 'frozen-native-embedded-host-data')
        dest = source / name
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_bytes(raw)
        dest.chmod(0o444)
        rows.append(entry)
    lock = tomllib.loads((source / 'rust/tools/Cargo.lock').read_text())
    cli_lock = tomllib.loads((source / 'rust/cli/Cargo.lock').read_text())
    packages = {(p['name'], p['version']) for p in lock['package'] + cli_lock['package']
                if p.get('source', '').startswith('registry+')}
    registry = Path.home() / '.cargo/registry'
    missing = []
    cached = []
    for name, version in sorted(packages):
        candidates = list((registry / 'cache').glob(f'*/{name}-{version}.crate'))
        if not candidates:
            missing.append(f'{name}-{version}')
            continue
        path = candidates[0]
        raw, entry = consume(path, 'offline-registry-archive', snapshot=False)
        dest = cache / 'registry/cache' / path.relative_to(registry / 'cache')
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_bytes(raw)
        cached.append(entry)
    # Copy only the public sparse index entries needed by the locked packages.
    for index in (registry / 'index').iterdir():
        if not index.is_dir() or not (index / 'config.json').is_file():
            continue
        wanted = [index / 'config.json']
        for name, version in packages:
            key = name.lower()
            sub = '1/' + key if len(key) == 1 else '2/' + key if len(key) == 2 else (
                '3/' + key[0] + '/' + key if len(key) == 3 else key[:2] + '/' + key[2:4] + '/' + key)
            wanted.append(index / '.cache' / sub)
        for path in sorted(set(wanted)):
            if not path.is_file():
                continue
            raw, entry = consume(path, 'offline-registry-index', snapshot=False)
            dest = cache / 'registry/index' / path.relative_to(registry / 'index')
            dest.parent.mkdir(parents=True, exist_ok=True)
            dest.write_bytes(raw)
            cached.append(entry)
    rustup = shutil.which('rustup')
    cargo = subprocess.check_output([rustup, 'which', '--toolchain', '1.99.1', 'cargo']).decode().strip()
    rustc = subprocess.check_output([rustup, 'which', '--toolchain', '1.99.1', 'rustc']).decode().strip()
    for tool in (cargo, rustc):
        consume(tool, 'pinned-build-tool', snapshot=False)
    env = {'PATH': '/opt/homebrew/bin:/usr/bin:/bin', 'CARGO_HOME': str(cache),
           'CARGO_TARGET_DIR': str(target / 'native-target'), 'RUSTC': rustc,
           'RUSTUP_TOOLCHAIN': '1.99.1', 'CARGO_NET_OFFLINE': 'true',
           'TMPDIR': str(target / 'build-tmp'), 'GIT_OPTIONAL_LOCKS': '0'}
    Path(env['TMPDIR']).mkdir()
    plan = {'captured_at': now(), 'source': str(source.relative_to(ROOT)),
            'source_inputs': rows, 'cache_inputs': cached, 'missing_archives': missing,
            'crates': [str(p.relative_to(ROOT)) for p in sorted(crates)],
            'environment': env, 'cargo': cargo,
            'argv': [cargo, 'build', '--locked', '--offline', '--release', '--manifest-path',
                     str(source / 'rust/tools/Cargo.toml')]}
    save('native-build-plan.json', plan)
    print(json.dumps({'crates': plan['crates'], 'source_files': len(rows),
                      'cache_files': len(cached), 'missing_archives': missing,
                      'plan': 'native-build-plan.json'}, indent=2))

if __name__ == '__main__':
    main()
