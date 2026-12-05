"""Preserve the 350 records; separately characterize Python's serializer exception contexts."""
from importlib.util import module_from_spec, spec_from_file_location
import base64
import json
from pathlib import Path

here=Path(__file__).resolve().parent
spec=spec_from_file_location('process',here/'owl-json-process.py')
process=module_from_spec(spec)
spec.loader.exec_module(process)
records=[]
frames={}
for typ in ['list','dict']:
    for char,name in [('&','amp'),('<','lt'),('>','gt')]:
        value=[char,'한글😀','\ud800'] if typ=='list' else {char:'한글😀','\ud800':None}
        case={'id':f'serializer-{typ}-{name}','seed':42,'now':process.NOW,'jargonRaw':json.dumps({'entries':[{'banned':value}]},ensure_ascii=True),'issuesRaw':'{"issues":[]}'}
        first,second=process.run(case),process.run(case)
        assert first==second
        records.append({'fn':'exportOwlErrors','args':[case],'ok':first})
        if typ=='list':
            script=str((here/'runs/owl-json'/case['id']/'scripts/export-owl.py').resolve())
            text=base64.b64decode(first['stderr']).decode()
            frames['serialize_replace_'+name]=''.join(text.splitlines(keepends=True)[:-1]).replace(script,'{SCRIPT}').replace("'list'","'{VALUE_TYPE}'")
for typ,value in [('str','cat한글😀\ud800'),('list',['cat','한글😀','\ud800'])]:
    case={'id':f'category-subscript-{typ}','seed':42,'now':process.NOW,'jargonRaw':json.dumps({'entries':[value]},ensure_ascii=True),'issuesRaw':'{"issues":[]}'}
    first,second=process.run(case),process.run(case)
    assert first==second
    records.append({'fn':'exportOwlErrors','args':[case],'ok':first})
    if typ=='str':
        script=str((here/'runs/owl-json'/case['id']/'scripts/export-owl.py').resolve())
        text=base64.b64decode(first['stderr']).decode()
        frames['categories_subscript']=''.join(text.splitlines(keepends=True)[:-1]).replace(script,'{SCRIPT}')
(here/'owl-error-inputs.jsonl').write_text(''.join(json.dumps({'fn':r['fn'],'args':r['args']},ensure_ascii=True)+'\n' for r in records))
(here/'owl-error-processes.jsonl').write_text(''.join(json.dumps(r,ensure_ascii=True)+'\n' for r in records))
p=here.parent/'assets/python-json-trace-frames.json'
assets=json.loads(p.read_text())
assets.update(frames)
p.write_text(json.dumps(assets,ensure_ascii=False,indent=2)+'\n')
print(json.dumps({'processes':len(records),'repeat_exact':len(records),'serializer_error_contexts':list(frames)}))
