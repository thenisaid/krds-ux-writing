#!/usr/bin/env python3
"""Make audit summaries from named read-only inputs; never assemble products."""
import hashlib
import json
import re
from pathlib import Path

import audit

inventory = json.loads((audit.OUT / 'entrypoint-inventory.json').read_text())
seen = {}
def target(path, name=None):
    if path not in seen:
        seen[path] = audit.consume(path, 'verified-entrypoint-target')
    raw, entry = seen[path]
    lines = raw.decode(errors='replace').splitlines()
    matches = [i for i, line in enumerate(lines, 1) if name and re.search(r'\bfn\s+' + re.escape(name) + r'\b', line)]
    return {'path': path, 'line': matches[0] if matches else 1, 'symbol': name,
            'symbol_found': bool(matches) if name else None, 'sha256': entry['sha256']}

core = ('rust/domain-core/src/port.rs', 'lint')
domain_data = ('rust/domain-core/src/port.rs', None)
common = ('rust/web-common/src/lib.rs', 'init')
product = ('rust/web-product/src/lib.rs', 'init')
mapping = {
    'api/generate.js': [('rust/vercel/src/lib.rs', 'router'), ('rust/generation-core/src/lib.rs', None)],
    'api/shared/anthropic-edge.js': [('rust/server-rs/src/port.rs', None), ('rust/cloudflare/src/lib.rs', 'pump')],
    'api/shared/generate-shared.js': [('rust/api-shared-rs/src/port.rs', None)],
    'archive.js': [('rust/web-common/src/archive.rs', 'init')],
    'bin/krds-lint': [('rust/cli/src/port.rs', 'run'), ('rust/cli/src/main.rs', 'main')],
    'dictionary/dict.js': [('rust/web-common/src/dictionary.rs', 'init')],
    'dictionary/full.js': [('rust/web-common/src/dictionary.rs', 'init')],
    'functions/api/generate.js': [('rust/cloudflare/src/lib.rs', 'fetch')],
    'generator/app.js': [('rust/web-product/src/generator.rs', 'init')],
    'generator/theme-toggle.js': [('rust/web-product/src/dom.rs', 'theme')],
    'jargon-dictionary.js': [domain_data],
    'krds-extension/content.js': [('rust/extension/src/content.rs', 'init')],
    'krds-extension/generate-icons.js': [('rust/extension/src/bin/generate-icons.rs', 'main'), ('rust/extension/src/icons.rs', 'create_png')],
    'krds-extension/lib/jargon-dictionary.js': [domain_data],
    'krds-extension/lib/krds-lint.js': [core],
    'krds-extension/page-hook.js': [('rust/extension/src/page_hook.rs', 'init'), ('rust/extension/host/page-hook.js', None)],
    'krds-extension/popup.js': [('rust/extension/src/popup.rs', 'init')],
    'krds-extension/scripts/verify-real-chrome.py': [('rust/native-support/src/chrome.rs', None), ('rust/native-support/src/port.rs', 'run_tool')],
    'krds-lint.js': [core],
    'lint-ui.js': [('rust/web-product/src/lint.rs', 'init')],
    'offline-app/app.js': [('rust/web-product/src/offline.rs', 'init')],
    'offline-app/dist/jargon-dictionary.js': [domain_data],
    'offline-app/dist/krds-lint.js': [core],
    'offline-app/dist/rulepack-schema.js': [('rust/domain-core/assets/rulepack-schema.json', None)],
    'offline-app/dist/rulepack-validator.js': [('rust/domain-core/src/port.rs', 'validate_rule_pack')],
    'offline-app/electron/main.js': [('rust/desktop/src/main.rs', 'main'), ('rust/desktop/src/shell.rs', None)],
    'offline-app/electron/preload.js': [('rust/desktop/src/shell.rs', None)],
    'rulepack-schema.js': [('rust/domain-core/assets/rulepack-schema.json', None)],
    'rulepack-validator.js': [('rust/domain-core/src/port.rs', 'validate_rule_pack')],
    'script.js': [('rust/web-common/src/home.rs', 'init')],
    'scripts/apply-mcst-approved.js': [('rust/tools-core/src/mcst.rs', 'apply')],
    'scripts/build-offline-app.js': [('rust/web-product/tooling/src/runtime.rs', 'run_tool')],
    'scripts/export-owl.py': [('rust/native-support/src/owl.rs', None), ('rust/native-support/src/port.rs', 'run_tool')],
    'scripts/extract-jargon.js': [('rust/domain/src/tool/native.rs', 'run_tool')],
    'scripts/fetch-mcst-terms.js': [('rust/tools-core/src/mcst.rs', 'fetch'), ('rust/tools-core/src/mcst.rs', 'download')],
    'scripts/lint-delta-run.sh': [('rust/ci-core/src/native.rs', 'run_tool_with_env')],
    'scripts/lint-delta.js': [('rust/tools-core/src/lint_delta.rs', 'run')],
    'scripts/score-mcst-candidates.js': [('rust/tools-core/src/mcst.rs', 'score')],
    'scripts/switch-ai-mode.sh': [('rust/native-support/src/switch.rs', None), ('rust/native-support/src/port.rs', 'run_tool')],
    'scripts/sync-prompts.js': [('rust/web-common/tooling/native/src/prompts.rs', 'run')],
    'scripts/sync-site-nav.js': [('rust/web-common/tooling/native/src/nav.rs', 'run')],
    'scripts/verify-offline-app-bundle.js': [('rust/web-product/tooling/src/runtime.rs', 'run_tool')],
    'scripts/verify-release-manifest.js': [('rust/web-product/tooling/src/runtime.rs', 'run_tool')],
    'server.js': [('rust/http-host/src/lib.rs', 'handle'), ('rust/generation-core/src/lib.rs', None)],
    'shared/base-path.js': [('rust/web-common/src/shared.rs', 'init_base')],
    'shared/drawer.js': [('rust/web-common/src/shared.rs', 'init_drawer')],
    'shared/nav-definition.js': [('rust/web-common/src/shared.rs', 'init_base'), ('rust/web-common/src/functional.rs', None)],
    'shared/nav.js': [('rust/web-common/src/shared.rs', 'init_navigation')],
    'shared/prompt-copy.js': [('rust/web-common/src/shared.rs', 'init_prompt_copy')],
    'vitest.config.js': [('vitest.config.js', None)],
}
original_names = {r['path'] for r in inventory['programs']}
if original_names != set(mapping):
    raise ValueError({'unmapped': sorted(original_names - set(mapping)), 'extra': sorted(set(mapping) - original_names)})
programs = []
for original in inventory['programs']:
    p = original['path']
    role = 'test configuration retained for original verification' if p == 'vitest.config.js' else 'source implementation present; final operational cutover must be qualified'
    if p.endswith('preload.js'):
        role = 'original preload exposed no API; native shell supplies no IPC/preload business runtime'
    if p.endswith('page-hook.js'):
        role = 'Rust event decisions plus explicitly permitted MAIN-world native textarea setter adapter'
    programs.append({'original': p, 'original_sha256': original['sha256'], 'role': role,
                     'targets': [target(*t) for t in mapping[p]]})

pages = []
for p in inventory['pages']:
    name = p['path']
    if name == 'krds-extension/popup.html':
        entry, qualification = ('rust/extension/src/popup.rs', 'init'), 'separate MV3 artifact'
    elif name == 'offline-app/index.html':
        entry, qualification = ('rust/web-product/src/offline.rs', 'init'), 'separate offline and desktop artifact'
    elif name in ('term-graph.html', 'ontology-query.html'):
        entry, qualification = common, 'intentionally private in original _config.yml; separate include-internal artifact unqualified'
    elif name in ('generator/index.html', 'lint.html'):
        entry, qualification = product, 'fresh combined common/product WASM and packaged-browser integration pending'
    else:
        entry, qualification = common, 'fresh common WASM, exact direct browser and inline-controller qualification pending'
    pages.append({'original': name, 'original_sha256': p['sha256'], 'entry': target(*entry),
                  'inline_scripts': [{k: v for k, v in s.items() if k in ('line','src','type','inline_lines','body_sha256')} for s in p['scripts']],
                  'inline_event_handlers': p.get('inline_handlers', []), 'qualification': qualification})

workflow_targets = {
    '.github/workflows/krds-lint.yml': [('rust/ci-core/src/workflow.rs','run_tool'), ('rust/ci-core/src/native.rs','run_tool_with_env'), ('rust/ci-core/src/comment.rs','scenario')],
    '.github/workflows/ux-lint.yml': [('rust/ci-core/src/manual.rs','scenario'), ('rust/ci-core/src/workflow.rs','run_tool')],
    '.github/workflows/sync-prompts.yml': [('rust/web-common/tooling/native/src/prompts.rs','run'), ('rust/ci-core/src/ops.rs','run_tool_with_env')],
    '.github/workflows/deploy-vercel.yml': [('rust/ci-core/src/ops.rs','run_tool_with_env'), ('rust/vercel/src/lib.rs','router')],
    '.github/workflows/test.yml': [('rust/release/src/cli.rs',None)],
}
workflows = []
for w in inventory['workflows']:
    current, e = audit.consume(w['path'], 'workflow-source-integrity-and-routing')
    copy, c = audit.consume('rust/reference-workflows/' + Path(w['path']).name, 'workflow-immutable-reference-copy')
    workflows.append({'original': w['path'], 'sha256': e['sha256'], 'reference_sha256': c['sha256'],
                      'reference_equal': current == copy, 'operations': w['operations'],
                      'targets': [target(*t) for t in workflow_targets[w['path']]],
                      'qualification': 'primary owns final YAML wiring and actual CI; checkout/cache, Git, official deployment tools and original-test runners remain infrastructure/reference'})
audit.save('coverage-map.json', {'created_at':audit.now(), 'base':audit.BASE, 'scope':'review snapshot only; existence is not universal equivalence or final delivery', 'programs':programs, 'pages':pages, 'workflows':workflows})

saved = json.loads((audit.OUT / 'saved-validation-results.json').read_text())
diffs, historic_failures, gates = [], [], []
for r in saved['records']:
    s = r.get('summary', {})
    if isinstance(s.get('total'), int):
        row = {'path':r['path'], 'sha256':r['sha256'], **{k:v for k,v in s.items() if isinstance(v,(int,float,bool,str))}}
        diffs.append(row)
        if s.get('failed', 0):
            historic_failures.append(row)
    if 'gate' in r['path']:
        lines = r.get('significant_lines', [])
        gates.append({'path':r['path'],'sha256':r['sha256'],'evidence':lines})
audit.save('validation-summary.json', {'saved_inputs_checked_at':saved['checked_at'], 'diffs':diffs, 'historical_failed_diffs':historic_failures, 'gates':gates,
    'qualification':'earlier failed attempts are retained; latest production replay and per-unit final evidence must be assessed separately; totals from successive diffs overlap'})

platform = []
for p in ['rust/vercel/evidence/local-runtime-final.json','rust/vercel/evidence/kv-bytestring-final.json',
          'rust/cloudflare/evidence/workerd-runtime-final.json','rust/cloudflare/evidence/wrangler-runtime-final.json',
          'rust/cloudflare/evidence/wrangler-routing-final.json']:
    raw,e = audit.consume(p,'independent-platform-count-check')
    x = json.loads(raw)
    platform.append({'path':p,'sha256':e['sha256'],'runtime':x['runtime'],'fixtures':len(x['cases']),
                     'requests':sum(c['requests'] for c in x['cases']), 'skips':len(x['skipped']),
                     'routing_rows':len(x['routes']), 'failures':len(x['failures']), 'passed':x['passed'],
                     **{k:x[k] for k in ('artifact','loader','wasm','records','routingRuntime') if k in x}})
audit.save('platform-count-check.json', {'created_at':audit.now(), 'runs':platform,
    'qualification':'historical compiled inputs; development Mach-O run is not Linux ELF execution, local routing is not account hosting; both Cloudflare runs precede the later guard/source change'})

recording = json.loads((audit.OUT / 'recording-integrity.json').read_text())
audit.save('recording-count-summary.json', {'checked_at':recording['checked_at'], 'proof_units':len(recording['units']),
    'recorded_cases':sum(r['cases'] for r in recording['units']), 'all_metadata_hashes_match':all(r['hash_matches'] and r['count_matches'] for r in recording['units']),
    'units':[{k:r[k] for k in ('unit','path','cases','sha256','original_throws','recorded_from_sha256','hash_matches','count_matches')} for r in recording['units']],
    'original_prefixes':recording['immutable_prefixes']})
print(json.dumps({'programs':len(programs),'pages':len(pages),'workflows':len(workflows),'target_files':len(seen),
    'unresolved_symbol_labels':[t for p in programs for t in p['targets'] if t['symbol_found'] is False],
    'proof_units':len(recording['units']),'recorded_cases':sum(r['cases'] for r in recording['units']),
    'platform_counts':[{k:r[k] for k in ('path','fixtures','requests','skips','routing_rows','failures')} for r in platform]},ensure_ascii=False,indent=2))
