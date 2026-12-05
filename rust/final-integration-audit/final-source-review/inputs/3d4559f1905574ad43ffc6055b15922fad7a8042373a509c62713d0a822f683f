#!/usr/bin/env python3
"""Independently enumerate a pinned package without running its services."""
import base64
from collections import Counter
from html.parser import HTMLParser
import importlib.util
import json
from pathlib import Path
import re
import stat
import sys

sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location('current_audit', Path(__file__).with_name('audit-current.py'))
a = importlib.util.module_from_spec(spec)
spec.loader.exec_module(a)


class Entries(HTMLParser):
    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.scripts = []
        self.inert = 0
        self.csp = []
        self.head = False
        self.violations = []

    def handle_starttag(self, tag, attrs):
        values = dict(attrs)
        if tag == 'head':
            self.head = True
        if tag == 'script':
            kind = (values.get('type') or '').strip().lower()
            if kind in ('application/json', 'application/ld+json'):
                self.inert += 1
                if values.get('src'):
                    self.violations.append('inert script with src')
            else:
                self.scripts.append({'src': values.get('src') or '', 'type': kind})
        for name, value in attrs:
            if name.lower().startswith('on'):
                self.violations.append('event attribute ' + name)
            if name.lower() == 'srcdoc' or (value or '').strip().lower().startswith(('javascript:', 'data:text/html')):
                self.violations.append('inline executable attribute ' + name)
        if tag == 'meta' and (values.get('http-equiv') or '').lower() == 'content-security-policy':
            self.csp.append(values.get('content') or '')


def main():
    raw, anchor = a.consume(a.PACKAGE / 'release-manifest.json', 'corrected-package-anchor')
    declared = json.loads(raw)
    violations = []
    if anchor['sha256'] != a.MANIFEST_SHA:
        violations.append('External manifest anchor differs')
    listed = {}
    for entry in declared['files']:
        path = entry['path']
        if path in listed:
            violations.append('Duplicate manifest path: ' + path)
        listed[path] = entry
        if path.startswith('/') or any(p in ('', '.', '..') for p in path.split('/')) or any(c in path for c in '\\:\0'):
            violations.append('Unsafe manifest path: ' + path)
    actual = {}
    directories = []
    html = []
    javascript = []
    adapters = {
        'site/wasm/boot.js': 'rust/web/host/boot.js',
        'offline/dist/offline-loader.js': 'rust/web-product/host/offline-loader.js',
        'extension/page-hook.js': 'rust/extension/host/page-hook.js',
        'extension/content-loader.js': 'rust/extension/host/content-loader.js',
        'extension/popup-loader.js': 'rust/extension/host/popup-loader.js',
    }
    for file in sorted(a.PACKAGE.rglob('*')):
        relative = file.relative_to(a.PACKAGE).as_posix()
        metadata = file.lstat()
        if stat.S_ISLNK(metadata.st_mode):
            violations.append('Symlink: ' + relative)
            continue
        if stat.S_ISDIR(metadata.st_mode):
            directories.append(relative)
            continue
        if not stat.S_ISREG(metadata.st_mode):
            violations.append('Nonregular entry: ' + relative)
            continue
        if relative == 'release-manifest.json':
            continue
        data, consumed = a.consume(file, 'corrected-package-payload', snapshot=False)
        actual[relative] = {'sha256': consumed['sha256'], 'bytes': len(data), 'mode': stat.S_IMODE(metadata.st_mode)}
        expected = listed.get(relative)
        if expected is None or any(actual[relative][key] != expected[key] for key in actual[relative]):
            violations.append('Missing or differing bytes/hash/mode: ' + relative)
        forbidden = {'.git', 'node_modules', 'test', 'tests', 'proof', 'proofs', 'fixtures', 'characterization', 'shadows', 'napi'}
        if any(p.lower() in forbidden or p.lower().startswith('.env') for p in file.relative_to(a.PACKAGE).parts):
            violations.append('Forbidden containment path: ' + relative)
        if file.suffix in ('.ts', '.py', '.sh', '.ps1', '.mjs', '.cjs', '.gz', '.zip', '.tar'):
            violations.append('Unexpected source/archive payload: ' + relative)
        if relative.endswith(('.html', '.svg')):
            parser = Entries()
            parser.feed(data.decode())
            prefix = file.parent
            for script in parser.scripts:
                target = script['src']
                if not target or '://' in target or not (prefix / target).is_file():
                    violations.append('Unresolved/external executable script: ' + relative + ': ' + target)
            if parser.violations:
                violations.extend(relative + ': ' + v for v in parser.violations)
            html.append({'path': relative, 'sha256': consumed['sha256'], 'head': parser.head,
                         'scripts': parser.scripts, 'inert_scripts': parser.inert, 'csp': parser.csp,
                         'violations': parser.violations})
        if file.suffix == '.js':
            text = data.decode()
            imports = re.findall(r'(?:\bfrom\s*|\bimport\s*\(|\brequire\s*\()([\'\"])(.*?)\1', text)
            javascript.append({'path': relative, 'sha256': consumed['sha256'],
                               'role': expected['role'] if expected else None,
                               'literal_imports': [value for _, value in imports],
                               'lines': len(text.splitlines())})
        if relative in adapters:
            source, entry = a.consume(adapters[relative], 'reviewed-host-adapter')
            if source != data:
                violations.append('Host adapter differs from reviewed source: ' + relative)
    if set(actual) != set(listed):
        violations.append('Actual/listed file sets differ')
    if sorted(directories) != declared['directories']:
        violations.append('Actual/listed directories differ')
    static, _ = a.consume(a.PACKAGE / 'offline/dist/offline-wasm-bytes.js', 'offline-static-data', snapshot=False)
    prefix = b"// Generated WebAssembly asset data; no authored product logic.\nconst KRDS_OFFLINE_WASM_BYTES = '"
    suffix = b"';\n"
    if not static.startswith(prefix) or not static.endswith(suffix):
        violations.append('Offline static data framing differs')
        decoded_sha = None
    else:
        encoded = static[len(prefix):-len(suffix)]
        decoded = base64.b64decode(encoded, validate=True)
        decoded_sha = a.sha(decoded)
        if base64.b64encode(decoded) != encoded or decoded_sha != actual['offline/dist/krds_web_product_bg.wasm']['sha256']:
            violations.append('Offline embedded/module bytes differ')
    provenance_raw, provenance_entry = a.consume(a.PACKAGE / 'build-info.json', 'package-build-provenance')
    provenance = json.loads(provenance_raw)
    source_drift = []
    source_current = []
    for label, state in provenance.get('sources_before', {}).items():
        source = a.ROOT / label
        if source.name.startswith('.env'):
            source_drift.append({'path': label, 'reason': 'environment input omitted by auditor'})
        elif not source.is_file():
            source_drift.append({'path': label, 'reason': 'current source absent'})
        else:
            data, entry = a.consume(source, 'package-provenance-current-source', snapshot=False)
            source_current.append(entry)
            expected_sha = state['sha256'] if isinstance(state, dict) else state
            if entry['sha256'] != expected_sha:
                source_drift.append({'path': label, 'packaged_sha256': expected_sha, 'current_sha256': entry['sha256']})
    result = {
        'schema': 'krds/final-source-review-package@1', 'at': a.now(), 'package': str(a.PACKAGE.relative_to(a.ROOT)),
        'manifest': anchor, 'target': declared['target'], 'files': len(actual), 'directories': len(directories),
        'total_bytes': sum(v['bytes'] for v in actual.values()), 'roles': dict(Counter(v['role'] for v in listed.values())),
        'native_executables': [p for p,v in listed.items() if v['role'] == 'native-executable'],
        'hashes': actual, 'javascript': javascript, 'html': html, 'offline_decoded_sha256': decoded_sha,
        'build_info': provenance_entry, 'build_input_count': len(provenance.get('sources_before', {})),
        'build_sources_before_after_equal': provenance.get('sources_before') == provenance.get('sources_after'),
        'build_changed_inputs': provenance.get('changed_inputs'), 'current_source_drift': source_drift,
        'limitations': ['Static HTML parsing does not execute browser behavior or validate hosted headers.',
                        'Literal import regex is inventory evidence; binding reproduction is a separate native audit.',
                        'Package target is ARM64 macOS, not an executed Linux ELF or Windows GUI.'],
        'violations': violations, 'passed': not violations,
    }
    a.save('package-independent-check.json', result)
    print(json.dumps({k:result[k] for k in ('manifest','target','files','directories','total_bytes','roles',
                                          'native_executables','build_input_count','current_source_drift','violations','passed')}, indent=2))


if __name__ == '__main__':
    main()
