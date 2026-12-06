"""Compare the actual Rust binary to raw original process records byte for byte."""
import json
import os
from pathlib import Path
import subprocess
import sys
import shutil
import base64

here = Path(__file__).resolve().parent
binary = Path(sys.argv[1]).resolve()
records = [json.loads(line) for line in (here / 'owl-processes.jsonl').read_text().splitlines()]
failures = []
for record in records:
    root = Path(record['root'])
    spec = record['input']
    assert root.is_relative_to(here / 'runs')
    shutil.rmtree(root, ignore_errors=True)
    (root / 'scripts').mkdir(parents=True)
    for name,descriptor in spec.get('initial',{}).items():
        p = root/name
        if descriptor['type'] == 'directory': p.mkdir()
        elif descriptor['type'] == 'symlink': p.symlink_to(descriptor['target'])
        else: p.write_bytes(base64.b64decode(descriptor['base64']))
    for key,name in [('jargon','jargon-dictionary.json'),('issues','agency-issues.json')]:
        if name in spec.get('initial',{}) or '/virtual/krds/' + name in spec.get('missing',[]): continue
        (root/name).write_text(spec.get(key+'Raw',json.dumps(spec.get(key),ensure_ascii=True)))
    environment = {**os.environ, 'PYTHONHASHSEED': spec.get('seed_env', str(spec['seed'])), 'KRDS_OWL_NOW': spec['now']}
    result = subprocess.run([str(binary),'--root',str(root),'export-owl',*record['args']],capture_output=True,env=environment,cwd=root)
    actual = {'stdout': result.stdout.decode(), 'stderr': result.stderr.decode(), 'status': result.returncode,
              'files': {name: (root/name).read_text() for name in ['krds-ontology.owl','ontology-report.json'] if (root/name).is_file()}}
    differences = [key for key in actual if actual[key] != record[key]]
    if differences:
        detail = {'case': spec['id'], 'different': differences}
        for key in differences:
            if isinstance(actual[key],str):
                old, new = record[key], actual[key]
                at = next((i for i,(a,b) in enumerate(zip(old,new)) if a != b),min(len(old),len(new)))
                detail[key] = {'at': at,'expected': old[max(0,at-40):at+160],'actual': new[max(0,at-40):at+160]}
        failures.append(detail)
print(json.dumps({'total':len(records),'passed':len(records)-len(failures),'failures':failures},ensure_ascii=False,indent=2))
sys.exit(bool(failures))

