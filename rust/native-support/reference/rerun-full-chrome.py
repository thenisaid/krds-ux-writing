"""Final actual-process recheck on the frozen consumed bundle; initial evidence stays intact."""
from importlib.util import module_from_spec, spec_from_file_location
import json
import os
from pathlib import Path
import subprocess

here=Path(__file__).resolve().parent
spec=spec_from_file_location('full_chrome',here/'full-python-chrome.py')
full=module_from_spec(spec)
spec.loader.exec_module(full)
run=full.RUN
env={**os.environ,'PLAYWRIGHT_BROWSERS_PATH':str(here/'playwright-browsers'),'KRDS_REAL_CHROMIUM':str(full.CHROMIUM),'KRDS_CHROMIUM_EXECUTABLE':str(full.LAUNCHER),'TMPDIR':str(run/'profiles'),'PYTHON_COLORS':'0'}
if not env.get('KRDS_REJECT_PROXY','').startswith('127.0.0.1:'):raise RuntimeError('Local reject proxy missing')
before={'site':full.hashes(run/'site'),'extension':full.hashes(run/'extension'),'native':full.hashes(full.SUPPORT/'target/release').get('krds-native-support')}
records=[]
owned=full.server(run/'site','chrome-followup-final-product')
try:
    records.append(full.run_pair('chrome-followup-final-success',run/'extension',env))
    records.append(full.run_pair('chrome-followup-final-optimized',run/'extension',{**env,'PYTHONOPTIMIZE':'1'}))
finally:
    full.stop_server(owned)
owned=full.server(run/'mock-site','chrome-followup-final-failure')
try:
    for case in ['backdrop','live','marks','hidden-popover','empty-popover','all','timeout-button','timeout-live']:
        (run/'mock-site/lint.html').write_text((here/'chrome-process-fixtures'/(case+'.html')).read_text())
        records.append(full.run_pair('chrome-followup-final-'+case,run/'empty-extension',env))
finally:
    full.stop_server(owned)
records.append(full.run_pair('chrome-followup-final-no-server',run/'extension',env))
after={'site':full.hashes(run/'site'),'extension':full.hashes(run/'extension')}
summary={'pairs':len(records),'exact_pairs':sum(all(r[k] for k in ['stdout_exact','stderr_exact','status_exact']) for r in records),'authored_failures_exact_pairs':sum(r['authored_failures_exact'] for r in records),'site_unchanged':before['site']==after['site'],'extension_unchanged':before['extension']==after['extension'],'native_sha256':before['native'],'records':records}
(full.EVIDENCE/'chrome-followup-final-full-python-pairs.json').write_text(json.dumps(summary,ensure_ascii=False,indent=2)+'\n')
print(json.dumps({k:summary[k] for k in ['pairs','exact_pairs','authored_failures_exact_pairs','site_unchanged','extension_unchanged']},indent=2),flush=True)
raise SystemExit(not all(summary[k] for k in ['site_unchanged','extension_unchanged']) or summary['exact_pairs']!=len(records))
