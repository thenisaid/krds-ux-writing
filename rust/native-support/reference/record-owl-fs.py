"""Additional raw filesystem failures; retain the first 34 records unchanged."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
here = Path(__file__).resolve().parent
target = here / 'owl-processes.jsonl'
records = target.read_text().splitlines()
original = records[:34]
frames = json.loads((here.parent/'assets/python-trace-frames.json').read_text())
scenarios = [
    ('owl-directory', {'krds-ontology.owl': {'type':'directory'}}, []),
    ('report-directory', {'ontology-report.json': {'type':'directory'}}, []),
    ('jargon-directory', {'jargon-dictionary.json': {'type':'directory'}}, []),
    ('issues-missing', {}, ['agency-issues.json']),
    ('owl-dangling-parent', {'krds-ontology.owl': {'type':'symlink','target':'missing-parent/out.owl'}}, []),
]
for name,initial,missing in scenarios:
    root=here/'runs/process-owl'/name
    shutil.rmtree(root,ignore_errors=True)
    (root/'scripts').mkdir(parents=True)
    script=root/'scripts/export-owl.py'
    shutil.copyfile(here/'original/scripts/export-owl.py',script)
    spec={'id':name,'now':'2026-12-05T12:34:56.123456','seed':0,'jargon':{'entries':[]},'issues':{'issues':[]},'initial':initial,'missing':['/virtual/krds/'+n for n in missing]}
    def setup():
        for filename,value in [('jargon-dictionary.json',spec['jargon']),('agency-issues.json',spec['issues'])]:
            if filename in missing or filename in initial: continue
            (root/filename).write_text(json.dumps(value,ensure_ascii=False))
        for filename,descriptor in initial.items():
            p=root/filename
            if descriptor['type']=='directory': p.mkdir(exist_ok=True)
            elif not p.is_symlink(): p.symlink_to(descriptor['target'])
    setup()
    env={**os.environ,'PYTHONHASHSEED':'0','KRDS_OWL_NOW':spec['now'],'PYTHON_COLORS':'0','PYTHONPATH':str(here/'clock')}
    result=subprocess.run([sys.executable,str(script)],env=env,capture_output=True,text=True)
    second=subprocess.run([sys.executable,str(script)],env=env,capture_output=True,text=True)
    assert (result.stdout,result.stderr,result.returncode)==(second.stdout,second.stderr,second.returncode),name
    files={n:(root/n).read_text() for n in ['krds-ontology.owl','ontology-report.json'] if (root/n).is_file()}
    record={'input':spec,'root':str(root),'args':[],'stdout':result.stdout,'stderr':result.stderr,'status':result.returncode,'files':files}
    records.append(json.dumps(record,ensure_ascii=True))
    site={'owl-directory':'write_owl','report-directory':'write_report','jargon-directory':'read_jargon','issues-missing':'read_issues','owl-dangling-parent':'write_owl'}[name]
    frames[site]=('\n'.join(result.stderr.splitlines()[:-1])+'\n').replace(str(script),'{SCRIPT}')
assert records[:34]==original
target.write_text('\n'.join(records)+'\n')
(here.parent/'assets/python-trace-frames.json').write_text(json.dumps(frames,ensure_ascii=False,indent=2)+'\n')
print(json.dumps({'total':len(records),'new_filesystem_cases':len(scenarios),'original_34_unchanged':records[:34]==original}))

