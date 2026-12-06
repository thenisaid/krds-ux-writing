#!/usr/bin/env python3
"""Record literal process/import evidence without running any product service."""
import json
import re
from pathlib import Path
import sys
sys.dont_write_bytecode = True
from audit import ROOT, consume, now, save

CRATES = ('tools', 'ci-core', 'quality-core', 'quality-rs', 'pipeline',
          'package', 'web', 'web-common', 'web-product', 'extension',
          'native-support', 'app', 'release', 'vercel', 'cloudflare', 'http-host')
PATTERNS = {
    'process-construction': r'\bCommand::new|\b(?:std|tokio)::process|\.program\(',
    'literal-host-or-reference-path': r'\.(?:js|mjs|ts|py|sh)["\']|scripts/',
    'javascript-runtime-import': r'\bimport\s*(?:\(|[^;]*?\bfrom\s)|\brequire\s*\(',
    'dynamic-code-api': r'\b(?:eval\s*\(|new\s+Function\s*\(|js_sys::eval|new_no_args\s*\()',
}

def main():
    paths = set()
    for crate in CRATES:
        paths.update((ROOT / 'rust' / crate / 'src').rglob('*.rs'))
        paths.update((ROOT / 'rust' / crate / 'host').glob('*.js'))
    paths.update(ROOT / p for p in ('package.json', 'offline-app/electron/package.json',
                 'rust/dist/browser-final-initial/wasm/krds_web.js',
                 'rust/dist/browser-final-initial/wasm/boot.js'))
    rows, missing = [], []
    for path in sorted(paths):
        if not path.is_file():
            missing.append(str(path.relative_to(ROOT)))
            continue
        raw, entry = consume(path, 'literal-operational-import-scan')
        matches = []
        for line, value in enumerate(raw.decode(errors='replace').splitlines(), 1):
            kinds = [kind for kind, pattern in PATTERNS.items() if re.search(pattern, value)]
            if kinds:
                matches.append({'line': line, 'kinds': kinds, 'text': value.strip()})
        rows.append({'input': entry, 'matches': matches})
    save('runtime-import-check.json', {
        'at': now(), 'patterns': PATTERNS, 'source_roots': ['rust/' + p + '/src' for p in CRATES],
        'input_count': len(rows), 'missing': missing, 'files': rows,
        'classification': {
            'operational-native': ['rust/tools/src/main.rs', 'rust/ci-core/src/native.rs',
                                   'rust/ci-core/src/ops_bytes.rs', 'rust/native-support/src/chrome.rs'],
            'official-build-or-reference-infrastructure': ['rust/pipeline/src/runner.rs',
                'rust/pipeline/src/reference.rs', 'rust/pipeline/src/platform.rs', 'rust/pipeline/src/bytes.rs'],
            'generated-binding-and-host-adapters': ['rust/dist/browser-final-initial/wasm/krds_web.js',
                'rust/web/host/boot.js', 'rust/web-product/host/offline-loader.js',
                'rust/extension/host/popup-loader.js', 'rust/extension/host/content-loader.js',
                'rust/extension/host/page-hook.js'],
            'preserved-reference-runtime-entry': ['offline-app/electron/package.json'],
            'known-unlifted-app-reference-bridge': ['rust/app/src/main.rs', 'rust/app/src/original.rs'],
            'original-script-name-in-error-presentation': ['rust/native-support/src/chrome.rs:372',
                'rust/native-support/src/port.rs:35', 'rust/native-support/src/trace.rs:99'],
        },
        'limitations': ['Literal scanner is not a call graph or a universal dynamic import proof.',
            'Matches include strings used to rewrite/remove original HTML and test reference drivers.',
            'Generated krds_web_bg.js keys name WebAssembly imports, not JavaScript module imports.',
            'No fresh final product, browser, extension, desktop, or hosted execution was performed.'],
    })
    print(json.dumps({'inputs': len(rows), 'missing': missing,
                      'files_with_literal_matches': sum(bool(r['matches']) for r in rows)}))

if __name__ == '__main__':
    main()
