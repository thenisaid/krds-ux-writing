#!/usr/bin/env python3
"""Close this review without rewriting historical evidence or shared inputs."""
from collections import Counter
import importlib.util
import difflib
import json
from pathlib import Path
import subprocess
import sys
import time

sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location('current_audit', Path(__file__).with_name('audit-current.py'))
a = importlib.util.module_from_spec(spec)
spec.loader.exec_module(a)


def load(name):
    spec = importlib.util.spec_from_file_location(name.replace('-', '_'), a.OUT / (name + '.py'))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def read(name):
    return json.loads((a.OUT / name).read_text())


def run_checker(name, output):
    module = load(name)
    original_save = module.a.save
    module.a.save = lambda _name, value: original_save(output, value)
    started = a.now()
    start = time.monotonic()
    module.main()
    a.save(output.replace('.json', '-command.json'), {
        'argv': ['python3', str((a.OUT / 'close-review.py').relative_to(a.ROOT)), name],
        'cwd': str(a.ROOT), 'started_at': started, 'elapsed_seconds': time.monotonic() - start,
        'source': a.consume(a.OUT / (name + '.py'), 'read-only-closing-checker')[1],
        'output': str((a.OUT / output).relative_to(a.ROOT)),
        'policy': 'Existing checker code, redirect only its new output filename; raw fixtures are not restored or replayed.',
        'subprocess_scope': 'Read-only Git metadata/blob reads for integrity; package/publication inspection executes no service.',
        'text_scan_limit_bytes': 2_000_000 if name == 'check-publication' else None,
        'presentation_limit': 'Tool response may be capped; the JSON output contains all enumerated results.'
    })


def source_review():
    rows = [json.loads(line) for line in (a.OUT / 'consumed-inputs.jsonl').read_text().splitlines()]
    latest = {row['path']: row for row in rows}
    changed = []
    checked = 0
    for label, row in latest.items():
        if label.startswith(str(a.OUT.relative_to(a.ROOT))) or Path(label).is_absolute():
            continue
        if any(part.startswith('.env') or part in ('terminal-internal-token', 'auth-state.json', 'browser-state.json')
               for part in Path(label).parts):
            continue
        path = a.ROOT / label
        if not path.is_file() or path.is_symlink():
            changed.append({'path': label, 'consumed_sha256': row['sha256'], 'current': 'absent or symlink'})
            continue
        checked += 1
        digest = a.sha(path.read_bytes())
        if digest != row['sha256']:
            changed.append({'path': label, 'consumed_sha256': row['sha256'], 'current_sha256': digest})
    critical = [
        'rust/app/src/main.rs', 'rust/http-host/src/lib.rs', 'rust/http-host/src/preview.rs',
        'rust/http-host/Cargo.toml', 'rust/http-host/Cargo.lock', 'rust/server-rs/src/port.rs',
        'rust/domain-core/src/port/values.rs', 'rust/package/src/lib.rs', 'rust/package/src/site.rs',
        'rust/package/Cargo.toml', 'rust/package/Cargo.lock', 'rust/web/host/boot.js',
        'rust/research/platform-runner/src/lib.rs', 'rust/research/platform-runner/Cargo.toml',
        'rust/research/platform-runner/Cargo.lock', 'rust/pipeline/src/app.rs',
        'rust/pipeline/Cargo.toml', 'rust/pipeline/Cargo.lock', 'rust/DECISIONS.md', 'rust/RULES.md',
        'rust/pipeline/src/cli.rs', 'rust/pipeline/src/stage.rs', 'rust/pipeline/src/runner.rs',
        '.github/workflows/rust-validation.yml', '.github/workflows/pages-rust.yml',
        '.github/workflows/deploy-vercel.yml', 'rust/web-product/src/text.rs',
        'rust/web-product/src/generator.rs', 'rust/web-product/src/lint.rs',
    ]
    states = [a.consume(path, 'closing-critical-source-review')[1] for path in critical]
    a.save('final-source-hashes.json', {'at': a.now(), 'inputs': states,
        'policy': 'Hash-qualified current source; no claim that active worker changes are final artifacts.'})
    token_path = 'rust/web-common/characterization/browser/terminal-internal-token'
    # Only the final tab-delimited path is retained. No blob is opened or hashed.
    history_raw = a.git('ls-tree', 'HEAD', '--', token_path)
    paths = [line.rsplit(b'\t', 1)[-1].decode() for line in history_raw.splitlines() if b'\t' in line]
    path_commits = a.git('rev-list', 'HEAD', '--', token_path).decode().splitlines()
    head = a.git('rev-parse', 'HEAD').decode().strip()
    parents = a.git('rev-list', '--parents', '-n', '1', 'HEAD').decode().strip().split()[1:]
    a.save('publication-history-names-only.json', {'at': a.now(), 'head': head, 'parents': parents,
        'argv': ['git', 'ls-tree', 'HEAD', '--', token_path], 'retained_paths_only': paths,
        'history_argv': ['git', 'rev-list', 'HEAD', '--', token_path],
        'reachable_path_history_commit_ids_only': path_commits,
        'current_path_exists': (a.ROOT / token_path).exists(),
        'sensitive_blob_opened': False, 'sensitive_value_printed_or_copied_or_compared': False,
        'remote_queried': False, 'coordinator_publication_plan': 'Retain worker history locally; create the public final integration tree with the original base as its parent.',
        'required_before_push': 'Verify the actual final tree, parent and all reachable history; this local HEAD is not the promised public commit.'})
    a.save('closing-source-drift.json', {'at': a.now(), 'head': head, 'paths_checked': checked,
        'changes_since_latest_consumption': changed,
        'sensitive_paths_excluded': True, 'git_index_written': False,
        'scope': 'Previously consumed physical inputs only; archived members remain sealed and are checked separately.'})
    print(json.dumps({'head': head, 'paths_checked': checked, 'changes': changed,
                      'local_sensitive_history_names_only': paths}, indent=2))


def lint():
    report = a.OUT / 'report.md'
    binary = a.PACKAGE / 'krds-lint'
    _, executable = a.consume(binary, 'final-native-review-linter', snapshot=False)
    _, document = a.consume(report, 'final-review-document')
    temporary = a.OUT / 'lint-tmp'
    temporary.mkdir(exist_ok=True)
    environment = {'PATH': '', 'TMPDIR': str(temporary), 'LANG': 'C.UTF-8'}
    argv = [str(binary), '--json', str(report)]
    output = subprocess.run(argv, cwd=a.ROOT, env=environment, capture_output=True, timeout=30)
    limit = 16 * 1024 * 1024
    for name, raw in [('stdout', output.stdout), ('stderr', output.stderr)]:
        (a.OUT / ('report-lint-final.' + name)).write_bytes(raw[:limit])
    value = json.loads(output.stdout) if output.stdout else None
    a.save('report-lint-final.json', value)
    record = {'argv': argv, 'cwd': str(a.ROOT), 'environment': environment,
              'timeout_seconds': 30, 'output_limit_bytes_per_stream': limit,
              'exit_code': output.returncode, 'binary': executable, 'document': document,
              'stdout_bytes': len(output.stdout), 'stderr_bytes': len(output.stderr),
              'stdout_sha256': a.sha(output.stdout), 'stderr_sha256': a.sha(output.stderr),
              'truncated': len(output.stdout) > limit or len(output.stderr) > limit,
              'result': value}
    a.save('report-lint-command-final.json', record)
    print(json.dumps(record, ensure_ascii=False, indent=2))


def recorded_validation():
    ready_raw, ready = a.consume('rust/verification/sealed-site/source-ready.json', 'recorded-seal-source-pin')
    matches = []
    for path, expected in json.loads(ready_raw).items():
        raw, state = a.consume(path, 'recorded-seal-current-source')
        matches.append({'input': state, 'recorded_sha256': expected, 'matches': state['sha256'] == expected})
    outputs = {}
    for name in ('host-tests.stdout', 'platform-tests.stdout', 'app-replay.stdout',
                 'app-replay.command.json', 'platform-vercel-build.command.json',
                 'platform-vercel-build.stderr', 'platform-vercel-source.command.json',
                 'platform-cloudflare-source.command.json'):
        raw, state = a.consume('rust/verification/sealed-site/' + name, 'recorded-seal-output')
        outputs[name] = state
    replay = json.loads((a.ROOT / 'rust/verification/sealed-site/app-replay.stdout').read_text())
    old_hash = '3f26b32812faca7e98f17e9d0f43eee635eadb08e7814c65695c23e08e4f16f5'
    previous = (a.OUT / 'inputs' / old_hash).read_bytes()
    current, validator = a.consume('rust/package/src/site.rs', 'formatted-current-validator')
    diff = ''.join(difflib.unified_diff(previous.decode().splitlines(keepends=True),
                  current.decode().splitlines(keepends=True), fromfile='probe-consumed-site.rs',
                  tofile='current-site.rs'))
    (a.OUT / 'validator-formatting.diff').write_text(diff)
    a.save('recorded-seal-validation.json', {
        'at': a.now(), 'source_ready': ready, 'source_checks': matches,
        'outputs': outputs, 'host_tests_observed': 14, 'platform_tests_observed': 5,
        'app_replay': replay,
        'package_test_count': 'Primary reports 9/9; a package-tests.stdout path was absent, so this review does not count that claim as an inspected recording.',
        'validator_probe_sha256': old_hash, 'current_validator': validator,
        'diff_sha256': a.sha(diff.encode()),
        'manual_diff_review': 'Three formatting hunks wrap two format calls and one required-path array; inspected literals, paths, operators and expressions are unchanged.',
        'scope': 'Read recorded results only; no root-bound fixture or original app replay is launched by this review.'})
    print(json.dumps({'source_pins_match': all(row['matches'] for row in matches),
                      'source_pin_count': len(matches), 'host_tests_observed': 14,
                      'platform_tests_observed': 5, 'app_replay': replay,
                      'current_validator_sha256': validator['sha256']}, indent=2))


def checks():
    package = read('package-independent-check-final.json')
    integrity = read('integrity-check-final.json')
    publication = read('publication-check-final.json')
    seal = read('asset-seal-probe.json')
    history = read('publication-history-names-only.json')
    native = read('native-package-audit-command.json')
    linter = read('report-lint-command-final.json')
    commands = [name for name in sorted(a.OUT.glob('*command*.json'))]
    inputs = []
    for path in commands:
        raw, state = a.consume(path, 'exact-process-or-check-command-record', snapshot=False)
        inputs.append({'record': state, 'value': json.loads(raw)})
    helper_files = sorted(a.OUT.glob('*.py'))
    for path in helper_files:
        a.consume(path, 'owned-analyzer-source', snapshot=False)
    a.consume(a.OUT / 'report.md', 'final-review-document')
    rows = [json.loads(line) for line in (a.OUT / 'consumed-inputs.jsonl').read_text().splitlines()]
    paths = {row['path'] for row in rows}
    versions = {(row['path'], row['sha256']) for row in rows}
    initial = read('report-lint-initial.json')
    result = {'schema': 'krds/final-source-review-checks@1', 'at': a.now(), 'base': a.BASE,
        'head': history['head'], 'required_package_manifest_sha256': a.MANIFEST_SHA,
        'package': {'passed': package['passed'], 'files': package['files'],
                    'directories': package['directories'], 'bytes': package['total_bytes'],
                    'target': package['target'], 'manifest': package['manifest'],
                    'build_source_inputs': package['build_input_count'],
                    'current_source_drift': package['current_source_drift']},
        'native_package_audit': {key: native[key] for key in ('exit_code', 'audit_summary',
            'binding_count', 'wasm_count', 'html_count', 'report_sha256')},
        'recorded_seal_validation': read('recorded-seal-validation.json'),
        'closing_live_drift_review': read('closing-live-drift-review.json'),
        'asset_selector_followup': {'source_before_after_equal': not seal['source_changed_during_probe'],
            'original_root_rejected': any(row['variant'] == 'original-source-root' and row['accepted'] is False
                                          for row in seal['observations']),
            'package_root_accepted': any(row['variant'] == 'pinned-product-site' and row['accepted'] is True
                                        for row in seal['observations']),
            'host_dependency_descriptors': seal['initial_host_descriptor_count'],
            'unchanged_descriptors': seal['unchanged_host_descriptor_count'],
            'changed_descriptors': seal['changed_existing_descriptors'],
            'listeners_opened': seal['listeners_opened'], 'upstream_calls': seal['upstream_calls'],
            'execution_environment': {'PATH': '', 'LANG': 'C.UTF-8', 'TMPDIR': str(a.OUT / 'asset-probe-tmp-seal')},
            'scope': 'Native in-memory current selector and three static paths; final product executables still require rebuilding.'},
        'integrity': {'passed': integrity['passed'] and all(row['matches'] for row in integrity['historical_audit']),
            'bundles': len(integrity['bundles']), 'opaque_objects': sum(len(row['objects']) for row in integrity['bundles']),
            'sealed_members': sum(row['entries'] for row in integrity['bundles']),
            'immutable_records': len(integrity['immutable_records']),
            'immutable_statuses': dict(Counter(row.get('status') for row in integrity['immutable_records'])),
            'original_sources': len(integrity['original_sources']),
            'original_differences': [row['path'] for row in integrity['original_sources'] if not row['matches']],
            'historical_files': len(integrity['historical_audit']),
            'historical_statuses': dict(Counter(row['status'] for row in integrity['historical_audit'])),
            'historical_differences': [row['path'] for row in integrity['historical_audit'] if not row['matches']]},
        'publication': {'eligible_files': publication['eligible_actual_files'],
            'archive_count': len(publication['archives']),
            'archive_members': sum(row['members'] for row in publication['archives']),
            'current_name_candidates': publication['suspicious_current_path_names'],
            'archive_name_candidates': [row['archive']['path'] for row in publication['archives'] if row['suspicious_names']],
            'sealed_name_candidates': [row['manifest']['path'] for row in publication['sealed_manifests'] if row['suspicious_names']],
            'explicit_auth_state_key_candidates_without_values': publication['auth_state_key_candidates_without_values'],
            'skipped_paths': len(publication['skipped']), 'text_limit_bytes': publication['text_scan_limit_bytes'],
            'history': history},
        'final_document_lint': {'exit_code': linter['exit_code'], 'result': linter['result'],
            'document_sha256': linter['document']['sha256'], 'truncated': linter['truncated'],
            'initial_result': initial},
        'input_ledger': {'distinct_paths': len(paths), 'distinct_path_hash_versions': len(versions),
                         'file': 'consumed-inputs.json'},
        'command_records': inputs,
        'graft': {'calls': 3, 'tokens_saved_estimate': 38260, 'dollar_figure_supplied': False},
        'analyzer_limits': ['No original root-bound fixture replay, archived-input reconstruction, production call, deployment, listener or PR.',
            'Broad graph/list output was sometimes ranked or capped; full byte snapshots and recorded JSON support the accepted findings.',
            'The first asset probe resolved sync_wrapper 1.0.3; exact-lock replay replaced this evidence for the original regression.',
            'The first private-cache attempt lacked unrelated gdk-sys checksum metadata; failure is retained.',
            'The seal probe could update only its new private lock; final descriptor comparison found every current host descriptor unchanged.',
            'A site-local manifest is not an independent authenticity seal or a wasm-bindgen reproduction; final release pin/audit remains required.',
            'Native stream captures are bounded at 16 MiB per stream; accepted captures are complete.',
            'Names/key syntax and finite characterization evidence do not prove arbitrary secret absence or universal behavioral equivalence.',
            'Final app lift, browser acceptance, Linux/Vercel/Cloudflare/desktop execution and public-tree history validation belong to the named owners.']}
    a.save('checks.json', result)
    print(json.dumps({key: result[key] for key in ('package', 'asset_selector_followup', 'integrity',
                                                 'input_ledger', 'graft')}, indent=2))


if __name__ == '__main__':
    command = sys.argv[1]
    if command in ('check-integrity', 'check-publication', 'check-package'):
        output = {'check-integrity': 'integrity-check-final.json',
                  'check-publication': 'publication-check-final.json',
                  'check-package': 'package-independent-check-final.json'}[command]
        run_checker(command, output)
    elif command == 'source-review':
        source_review()
    elif command == 'lint':
        lint()
    elif command == 'recorded-validation':
        recorded_validation()
    elif command == 'checks':
        checks()
    else:
        raise SystemExit('Unknown closing review command')
