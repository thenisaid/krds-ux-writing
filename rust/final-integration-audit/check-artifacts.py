#!/usr/bin/env python3
"""Read-only hash/count checks of existing products and worker evidence."""
import hashlib
import json
from pathlib import Path
import sys
sys.dont_write_bytecode = True
from audit import OUT, ROOT, consume, now, save

def safe_path(root, name):
    path = (root / name).resolve()
    if not path.is_relative_to(root.resolve()):
        raise ValueError(f'path outside artifact/source root: {name}')
    if any(p == '.env' or p.startswith('.env.') or p in
           ('.npmrc','.netrc','.pypirc','.curlrc','.git-credentials','credentials','browser-state')
           for p in path.relative_to(root.resolve()).parts):
        raise ValueError(f'credential/state path excluded from audit: {name}')
    return path

def main():
    native_root = ROOT / 'rust/release/target/local-release-final'
    raw, actual_entry = consume(native_root / 'release-manifest.json', 'existing-native-artifact-manifest')
    native = json.loads(raw)
    recorded, recorded_entry = consume('rust/release/evidence/release-manifest-final.json','existing-native-recorded-manifest')
    payload = []
    for item in native['files']:
        path = safe_path(native_root, item['path'])
        if not path.is_file():
            payload.append({'path': item['path'], 'missing': True}); continue
        data, entry = consume(path,'existing-native-payload',snapshot=path.suffix=='.js')
        payload.append({'path': item['path'],'role': item.get('role'),'sha256': entry['sha256'],
                        'declared_sha256': item['sha256'],'matches': entry['sha256']==item['sha256']
                        and len(data)==item['bytes'],'bytes':len(data)})
    info_raw, info_entry = consume('rust/release/evidence/build-info-final.json','existing-native-source-provenance')
    info = json.loads(info_raw)
    sources = []
    for name, item in info['sources_before'].items():
        path = safe_path(ROOT, name)
        if not path.is_file():
            sources.append({'path': name, 'missing': True}); continue
        data, entry = consume(path,'compare-current-source-to-old-release',snapshot=False)
        sources.append({'path': name,'current_sha256':entry['sha256'],'release_sha256':item['sha256'],
                        'matches':entry['sha256']==item['sha256']})
    browser_root = ROOT / 'rust/dist/browser-final-initial'
    browser_raw, browser_entry = consume(browser_root / 'rust-assets.json','existing-browser-integration-manifest')
    browser = json.loads(browser_raw)
    browser_payload = []
    for item in browser['assets']:
        path = safe_path(browser_root,item['path'])
        if not path.is_file():
            browser_payload.append({'path':item['path'],'missing':True}); continue
        data, entry = consume(path,'existing-browser-payload',snapshot=path.suffix=='.js')
        browser_payload.append({'path':item['path'],'sha256':entry['sha256'],
                                'matches':entry['sha256']==item['sha256'] and len(data)==item['bytes'],
                                'bytes':len(data)})
    common_root = ROOT / 'rust/web-common/characterization'
    common_raw, common_entry = consume(common_root / 'verification-handoff.json','common-final-evidence-collector')
    common = json.loads(common_raw)
    common_inputs = []
    for item in common['evidence'] + common['binaries']:
        path = safe_path(common_root,item['file'])
        if not path.is_file():
            common_inputs.append({'path':item['file'],'missing':True}); continue
        _, entry = consume(path,'common-declared-evidence-hash',snapshot=False)
        common_inputs.append({'path':item['file'],'sha256':entry['sha256'],
                              'declared_sha256':item['sha256'],'matches':entry['sha256']==item['sha256']})
    result = {'at':now(),'native': {'manifest':actual_entry,'recorded_manifest':recorded_entry,
              'manifest_matches_recorded':raw==recorded,'payload':payload,
              'source_record':info_entry,'source_head':info['git_head'],
              'recorded_before_after_match':info['sources_before']==info['sources_after'],
              'current_source_comparison':sources},
              'browser': {'manifest':browser_entry,'declared': {k:browser[k] for k in
                         ['pages','generated_javascript','host_glue','original_runtime_fallbacks']},
                          'payload':browser_payload},
              'common': {'collector':common_entry,'proof_cases':common['proofCases'],
                         'proofs':common['proofs'],'shadow':common['shadow'],
                         'strict_direct_sweep':common['strictDirectSweep'],
                         'qualification':common['qualification'],
                         'radar_states':common['radarStates'],'radar_pixels':common['radarPixels'],
                         'source_check_sha256':common['sourceCheckSha256'],
                         'declared_input_hashes':common_inputs}}
    save('artifact-and-common-check.json',result)
    summary = {'native_manifest_sha256':actual_entry['sha256'],
               'native_manifest_matches_recorded':raw==recorded,
               'native_payload_files':len(payload),'native_payload_mismatches':[r for r in payload if not r.get('matches')],
               'old_native_current_source_changes':[r for r in sources if not r.get('matches')],
               'browser_manifest_sha256':browser_entry['sha256'],'browser_payload_files':len(browser_payload),
               'browser_payload_mismatches':[r for r in browser_payload if not r.get('matches')],
               'browser_js':[r for r in browser_payload if r['path'].endswith('.js')],
               'common_collector_sha256':common_entry['sha256'],'common_input_files':len(common_inputs),
               'common_input_mismatches':[r for r in common_inputs if not r.get('matches')],
               'common_proof_cases':common['proofCases'],'common_strict_direct_sweep':common['strictDirectSweep']}
    save('artifact-check-summary.json',summary)
    print(json.dumps(summary,ensure_ascii=False,indent=2))

if __name__ == '__main__':
    main()
