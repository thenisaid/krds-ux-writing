#!/usr/bin/env python3
"""Replay immutable quality expectations through the freshly built dispatcher."""
import base64
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import time
sys.dont_write_bytecode = True
from audit import OUT, ROOT, consume, now, save

def main():
    raw, record_entry = consume('rust/quality-rs/cases.jsonl', 'quality-process-expected-records')
    records = [json.loads(line) for line in raw.splitlines() if line]
    raw_report, report_entry = consume('rust/quality-reference/process-replay.json', 'real-document-expected-records')
    prior = json.loads(raw_report)
    for row in prior['additional_real_original_records']:
        records.append({'fn': 'scenario', 'args': [row['input']], 'ok': row['ok']})
    binary = OUT / 'target/native-target/release/krds-tools'
    _, binary_entry = consume(binary, 'quality-process-native-binary', snapshot=False)
    target = OUT / 'target/quality-fixtures'
    target.mkdir(exist_ok=False)
    outputs = []
    started = time.monotonic()
    for index, record in enumerate(records):
        value = record['args'][0]
        value = value if isinstance(value, dict) else {}
        root = target / f'{index:03}'
        root.mkdir()
        file_entry = None
        if value.get('kind') == 'directory':
            (root / 'principles.md').mkdir(mode=0o555)
        elif value.get('kind') != 'missing':
            contents = value.get('bytes')
            contents = base64.b64decode(contents) if isinstance(contents, str) else (
                value['content'].encode() if isinstance(value.get('content'), str) else b'')
            path = root / 'principles.md'
            path.write_bytes(contents)
            path.chmod(0o444)
            file_entry = {'sha256': hashlib.sha256(contents).hexdigest(), 'bytes': len(contents)}
        root.chmod(0o555)
        argv = [str(binary), '--root', str(root), 'principles-lint']
        if value.get('mode') == 'deploy':
            argv.append('--deploy')
        env = {'PATH': '', 'LANG': 'C.UTF-8'}
        before = time.monotonic()
        result = subprocess.run(argv, cwd=root, env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=10)
        actual = {'stdout': result.stdout.decode(), 'stderr': result.stderr.decode(), 'code': result.returncode}
        outputs.append({'index': index, 'argv': argv, 'cwd': str(root.relative_to(ROOT)), 'environment': env,
                        'timeout_seconds': 10, 'output_limit_bytes': None, 'fixture': file_entry,
                        'passed': actual == record['ok'], 'actual': actual, 'expected': record['ok'],
                        'seconds': time.monotonic() - before})
    report = {'at': now(), 'total': len(records), 'passed': all(row['passed'] for row in outputs),
              'passed_count': sum(row['passed'] for row in outputs), 'expected_inputs': [record_entry, report_entry],
              'binary': binary_entry, 'seconds': time.monotonic() - started, 'rows': outputs}
    save('quality-process-replay.json', report)
    print(json.dumps({key: value for key, value in report.items() if key != 'rows'}, ensure_ascii=False, indent=2))

if __name__ == '__main__':
    main()
