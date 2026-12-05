"""Record JSON syntax and XML line/column boundaries before porting them."""
import json
from pathlib import Path
here=Path(__file__).resolve().parent
target=here/'owl-inputs.jsonl'
lines=target.read_text().splitlines()[:34]
raws=['', ' ', '{', '[', '{oops', '{"entries":}', '{"entries":[]', '{"entries" []}', '{"entries":[],}', '[1,]', '[]x', 'nullx', '{"한글😀":1 x}', '"미완성😀', '"\\q"', '"\\u00x0"', '"줄\n바꿈"', '\ufeff{}', '01', '-x', '1.', '1e+', '{"entries": [ ] } false', '{"entries": [], "a":}', '{"entries": [,1]}', '{"entries": true}', '[]', '"문자😀"', 'null']
for i,raw in enumerate(raws):
    spec={'id':f'json-boundary-{i}','now':'2026-12-05T12:34:56.123456','seed':0,'jargonRaw':raw,'issues':{'issues':[]}}
    lines.append(json.dumps({'fn':'exportOwl','args':[spec]},ensure_ascii=True))
for i,text in enumerate(['한😀\r\x01','한😀\r\n\x01','한😀\n\x01','한😀\t\x01']):
    spec={'id':f'xml-line-{i}','now':'2026-12-05T12:34:56.123456','seed':0,'jargon':{'entries':[{'banned':text}]},'issues':{'issues':[]}}
    lines.append(json.dumps({'fn':'exportOwl','args':[spec]},ensure_ascii=True))
target.write_text('\n'.join(lines)+'\n')
print(json.dumps({'initial_34_unchanged':True,'total':len(lines)}))

