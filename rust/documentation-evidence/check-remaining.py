#!/usr/bin/env python3
"""Read-only qualification of former audit blockers outside document ownership."""
import csv
import importlib.util
import json
from pathlib import Path
import subprocess
import sys
sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location('audit_docs', Path(__file__).with_name('audit-docs.py'))
audit = importlib.util.module_from_spec(spec)
spec.loader.exec_module(audit)

def main():
    source_raw, source = audit.consume('rust/final-integration-audit/closing-lint-blocking-paths.tsv',
                                      'remaining-audit-blocker-input', True)
    records = list(csv.DictReader(source_raw.decode().splitlines(), delimiter='\t'))
    selected = {r['path']: r for r in records if r['scope'] == 'prospective'
                and r['path'] not in audit.DOCUMENTS}
    for name in ('rust/final-integration-audit/orca-orchestration-guide.md',
                 'rust/final-integration-audit/lint-gate-escalation.txt'):
        selected.setdefault(name, {'path': name, 'scope': 'previous-audit-supplement'})
    manifest_raw, manifest_entry = audit.consume('rust/fixture-assets/bundle/manifest.json',
                                                'remaining-path-archive-mapping', True)
    archived = {r.get('path_utf8'): r for r in json.loads(manifest_raw)['entries']}
    binary = audit.consume(audit.BINARY, 'remaining-path-native-binary')[1]
    rows = []
    env = {'PATH':'','LANG':'C.UTF-8','LC_ALL':'C.UTF-8','TMPDIR':str(audit.OUT/'target/tmp')}
    for name, previous in sorted(selected.items()):
        path = audit.ROOT / name
        if not path.is_file():
            archive = archived.get(name)
            rows.append({'path': name, 'status': 'absent-in-current-checkout',
                         'previous_sha256': previous.get('input_sha256'),
                         'archive_manifest_entry': archive,
                         'archive_hash_matches_previous': bool(archive) and archive['sha256'] == previous.get('input_sha256'),
                         'known_asset_replacement': 'rust/web-common/assets/ontology-context.asset'
                           if name == 'rust/web-common/assets/ontology-context.txt' else None})
            continue
        raw, entry = audit.consume(name, 'remaining-path-native-input', True)
        argv = [str(audit.BINARY),'--json',str(path)]
        done = subprocess.run(argv,cwd=audit.ROOT,env=env,capture_output=True,timeout=30)
        sink = audit.OUT/'remaining-output'/name
        sink.parent.mkdir(parents=True,exist_ok=True)
        Path(str(sink)+'.stdout').write_bytes(done.stdout)
        Path(str(sink)+'.stderr').write_bytes(done.stderr)
        try:
            result=json.loads(done.stdout)
        except (ValueError,UnicodeError):
            result=None
        rows.append({'path': name, 'input': entry, 'argv': argv, 'environment': env,
            'status':'lint-errors' if done.returncode else 'lint-clean', 'exit':done.returncode,
            'summary':result['summary'] if result else None, 'issues':result['issues'] if result else None,
            'stdout_sha256':audit.sha(done.stdout),'stderr_sha256':audit.sha(done.stderr),
            'timeout_seconds':30,'output_limit_bytes':None})
    data={'source':source,'archive_manifest':manifest_entry,'binary':binary,'rows':rows,
          'scope_limit':'Former prospective audit blockers plus two known raw audit captures; not a full final-tree PR gate.'}
    audit.save('remaining-paths.json',data)
    print(json.dumps({'paths':len(rows),'present':sum('exit' in r for r in rows),
        'remaining_error_paths':[{'path':r['path'],'errors':r['summary']['errors'] if r.get('summary') else None}
                                 for r in rows if r.get('exit')],
        'errors':sum(r['summary']['errors'] for r in rows if r.get('summary'))},indent=2))

if __name__ == '__main__':
    main()
