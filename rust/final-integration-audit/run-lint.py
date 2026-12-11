#!/usr/bin/env python3
"""Run actual Rust PR collection/delta and per-file native lint on frozen inputs."""
import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import time
sys.dont_write_bytecode = True
from audit import OUT, ROOT, consume, now, save

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--capture', default='')
    capture = parser.parse_args().capture
    if capture and not capture.replace('-', '').isalnum():
        raise ValueError('Capture must be an alphanumeric evidence label')
    prefix = capture + '-' if capture else ''
    manifest = json.loads((OUT / (prefix + 'lint-fixture-manifest.json')).read_text())
    tools = OUT / 'target/native-target/release/krds-tools'
    lint = OUT / 'target/native-target/release/krds-lint'
    git_only = OUT / 'target/git-only-bin'
    git_only.mkdir(exist_ok=True)
    if not (git_only / 'git').exists():
        (git_only / 'git').symlink_to('/usr/bin/git')
    processes = []
    results = {}
    output = OUT / (prefix + 'lint-output')
    output.mkdir(exist_ok=False)
    def run(argv, cwd, env, name):
        started = time.monotonic()
        done = subprocess.run([str(s) for s in argv],cwd=cwd,env=env,
                              stdout=subprocess.PIPE,stderr=subprocess.PIPE,timeout=30)
        out = output / (name + '.stdout')
        err = output / (name + '.stderr')
        out.write_bytes(done.stdout)
        err.write_bytes(done.stderr)
        processes.append({'argv': [str(s) for s in argv], 'cwd': str(cwd), 'environment': env,
                          'exit': done.returncode, 'seconds': time.monotonic() - started,
                          'timeout_seconds': 30, 'output_limit_bytes': None,
                          'stdout': str(out.relative_to(ROOT)),
                          'stdout_bytes': len(done.stdout), 'stdout_sha256': hashlib.sha256(done.stdout).hexdigest(),
                          'stderr': str(err.relative_to(ROOT)),
                          'stderr_bytes': len(done.stderr), 'stderr_sha256': hashlib.sha256(done.stderr).hexdigest()})
        return done
    for scope, info in manifest['scopes'].items():
        root = ROOT / info['root']
        env = {**manifest['environments'][scope], 'PATH': str(git_only),
               'GITHUB_EVENT_NAME': 'pull_request', 'GITHUB_BASE_REF': 'main',
               'LINT_FILE_LIST': str(output / f'{scope}.file-list'),
               'GITHUB_OUTPUT': str(output / f'{scope}.collector-output')}
        selected = run([tools, '--root', root, 'ci-changed-files'], root, env, scope + '-collect')
        raw_list = Path(env['LINT_FILE_LIST']).read_text()
        actual_paths = raw_list.splitlines()
        raw_git = run([git_only / 'git', 'diff', '--name-only', 'origin/main...HEAD'],
                      root, env, scope + '-git-name-only')
        # The unchanged workflow filters literal default Git output, including
        # quotes around Unicode filenames. NUL inventory is for byte snapshots only.
        expected_paths = [line.removeprefix('./') for line in raw_git.stdout.decode().splitlines()
                          if line.endswith(('.md','.txt','.html')) and 'node_modules' not in line
                          and line.removeprefix('./') not in ['TRD.md','DESIGN.md','design-guide.md']]
        selection_matches = sorted(actual_paths) == sorted(expected_paths)
        if not selection_matches or selected.returncode:
            save(prefix + 'lint-selection-error.json', {'scope': scope, 'expected': expected_paths, 'actual': actual_paths,
                                             'collector_exit': selected.returncode})
            raise RuntimeError('Actual collector differs from captured scope; qualify before continuing')
        env['GITHUB_OUTPUT'] = str(output / f'{scope}.delta-output')
        env['LINT_BASE_REF'] = 'origin/main'
        gate = run([tools, '--root', root, 'lint-delta-run'], root, env, scope + '-delta')
        native_outputs = Path(env['GITHUB_OUTPUT']).read_text()
        totals = {k: int(v) for k, v in (line.split('=',1) for line in native_outputs.splitlines()
                                       if '=' in line and line.split('=',1)[0] in
                                       ['linted_count','new_errors','existing_errors','total_warnings','fail_count'])}
        per_path = []
        for index, row in enumerate(info['paths']):
            name = row['path']
            if name not in actual_paths:
                per_path.append({'path': name, 'not_selected_by_actual_collector': True,
                                 'input_sha256': row.get('sha256')})
                continue
            if row.get('missing'):
                per_path.append({'path': name, 'skipped_missing': True})
                continue
            empty_path = {**env, 'PATH': ''}
            pr = run([lint, '--json', name], root, empty_path, f'{scope}-{index:03}-lint')
            pr_path = output / f'{scope}-{index:03}-lint.stdout'
            parse_error = None
            try:
                lint_json = json.loads(pr.stdout)
            except (ValueError, UnicodeError) as error:
                lint_json = {}
                parse_error = str(error)
            argv = [tools, '--root', root, 'lint-delta', '--pr', pr_path, '--pr-exit', str(pr.returncode), '--file', name]
            if row['new_to_original_base']:
                argv += ['--new-file']
            else:
                base_bytes = subprocess.check_output(['git','show',f"origin/main:{name}"],cwd=root,env=env)
                base_file = output / f'{scope}-{index:03}-base{Path(name).suffix}'
                base_file.write_bytes(base_bytes)
                base_file.chmod(0o444)
                base = run([lint,'--json',base_file],root,empty_path,f'{scope}-{index:03}-base-lint')
                argv += ['--base',output / f'{scope}-{index:03}-base-lint.stdout','--base-exit',str(base.returncode)]
            delta = run(argv, root, empty_path, f'{scope}-{index:03}-evaluate')
            status, new, old, warnings, score, reason = delta.stdout.decode().strip().split('|',5)
            errors = [issue for issue in lint_json.get('issues',[]) if issue.get('severity') == 'error']
            per_path.append({'path': name, 'input_sha256': row['sha256'],
                             'added': row['new_to_original_base'], 'status': status,
                             'new_errors': int(new), 'existing_errors': int(old), 'warnings': int(warnings),
                             'native_linter_exit': pr.returncode, 'native_delta_exit': delta.returncode,
                             'lint_json_parse_error': parse_error,
                             'reason': reason, 'errors_by_category': dict(Counter(i['category'] for i in errors)),
                             'error_examples': errors[:3], 'lint_output': str(pr_path.relative_to(ROOT))})
        comparable = [r for r in per_path if not r.get('skipped_missing')
                      and not r.get('not_selected_by_actual_collector')]
        sums = {'linted_count': len(comparable), 'new_errors': sum(r['new_errors'] for r in comparable),
                'existing_errors': sum(r['existing_errors'] for r in comparable),
                'total_warnings': sum(r['warnings'] for r in comparable),
                'fail_count': sum(r['status']=='FAIL' for r in comparable)}
        unchanged = []
        for row in info['paths']:
            if not row.get('missing'):
                actual = hashlib.sha256((root / row['path']).read_bytes()).hexdigest()
                if actual != row['sha256']:
                    unchanged.append(row['path'])
        results[scope] = {'collector_exit': selected.returncode, 'selection_matches': selection_matches,
                          'collector_file_count': len(actual_paths), 'gate_exit': gate.returncode,
                          'actual_gate_totals': totals, 'per_path_totals': sums,
                          'totals_match': sums == totals, 'input_mutations': unchanged,
                          'quoted_name_omissions': [r['path'] for r in per_path if r.get('not_selected_by_actual_collector')],
                          'blocking_paths': [r for r in comparable if r['new_errors'] > 0], 'paths': per_path}
    binaries = [consume(p,'executed-native-lint-binary',snapshot=False)[1] for p in (tools,lint)]
    save(prefix + 'lint-processes.json', {'at': now(),'processes':processes})
    save(prefix + 'lint-results.json', {'at':now(),'base':manifest['base'],'captured_head':manifest['captured_head'],
                             'binaries':binaries,'results':results})
    print(json.dumps({s:{k:v for k,v in r.items() if k not in ['paths','blocking_paths']} |
                       {'blocking_files':len(r['blocking_paths'])} for s,r in results.items()},indent=2))

if __name__ == '__main__':
    main()
