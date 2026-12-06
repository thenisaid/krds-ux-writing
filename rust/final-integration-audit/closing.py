#!/usr/bin/env python3
"""Compare consumed working sources and frozen executable inputs at audit close."""
import json
from pathlib import Path
import sys
sys.dont_write_bytecode = True
from audit import OUT, ROOT, consume, git, now, save

def main():
    observations = [json.loads(line) for line in (OUT / 'consumed-inputs.jsonl').read_text().splitlines()]
    latest = {}
    for row in observations:
        name = row['path']
        if name.startswith(('/', 'installed-', 'graft:', 'rust/final-audit', 'rust/final-integration-audit')):
            continue
        if row['role'].startswith(('base-', 'original-base-', 'delta-original-base-')):
            continue
        if 'revision' in row and row['role'] != 'prospective-pr-lint-input':
            continue
        # Target and build payloads have their separate immutable manifest check.
        if any(part in Path(name).parts for part in ('target', 'build', 'dist', 'pkg')):
            continue
        if Path(name).name.startswith(('.env', 'terminal-')):
            continue
        latest[name] = row
    current, missing = {}, []
    for name, previous in sorted(latest.items()):
        if not (ROOT / name).is_file():
            missing.append({'path': name, 'previous_sha256': previous['sha256']})
            continue
        raw, entry = consume(name, 'closing-working-input-hash', snapshot=False)
        current[name] = entry
    changes = [{'path': name, 'previous_sha256': latest[name]['sha256'],
                'current_sha256': row['sha256']} for name, row in current.items()
               if row['sha256'] != latest[name]['sha256']]
    plan = json.loads((OUT / 'native-build-plan.json').read_text())
    frozen = []
    for row in plan['source_inputs']:
        name = row['path']
        if name not in current and (ROOT / name).is_file():
            current[name] = consume(name, 'closing-frozen-build-comparison', snapshot=False)[1]
        match = current.get(name, {}).get('sha256') == row['sha256']
        frozen.append({'path': name, 'compiled_input_sha256': row['sha256'],
                       'current_sha256': current.get(name, {}).get('sha256'), 'matches': match})
    report = ROOT / 'rust/pipeline-report.md'
    if report.is_file():
        pipeline = consume(report, 'closing-pipeline-report-state')[1]
    else:
        pipeline = {'path': 'rust/pipeline-report.md', 'missing': True}
    save('closing-input-check.json', {'at': now(), 'head': git('rev-parse', 'HEAD').decode().strip(),
        'checked_paths': len(current), 'changes_since_last_working_consumption': changes,
        'missing_since_consumption': missing, 'frozen_build_inputs': frozen,
        'frozen_build_input_changes': [r for r in frozen if not r['matches']],
        'pipeline_report': pipeline})
    print(json.dumps({'checked': len(current), 'changes': changes, 'missing': missing,
                      'frozen_build_changes': [r for r in frozen if not r['matches']],
                      'pipeline_report': pipeline}, ensure_ascii=False, indent=2))

if __name__ == '__main__':
    main()
