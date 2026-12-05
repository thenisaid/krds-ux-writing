import fs from 'node:fs';
import {createOriginalValidator,createOriginalSchema} from './original-factories.js';
const original=createOriginalValidator(createOriginalSchema());
const inputs=[
  '{"agencyName":"기관😀","version":1,"entries":[],"\\ud800":"extra"}',
  '{"agencyName":"기관","version":1,"entries":[],"extra":{"\\ud83d":"\\ude00"}}',
  '{"agencyName":"기관","version":1e400,"entries":[]}',
  '{"agencyName":"기관","version":-0,"entries":[]}',
  '{"agencyName":"기관","version":1,"entries":[],"b":0,"2":1,"a":2,"1":3,"b":4}',
  '{"agencyName":"기관","version":1,"entries":[],"extra":{"$utf16":[55357]}}',
  '{"agencyName":"기관","version":1,"entries":[],"extra":{"$num":"Infinity"}}',
  '{"agencyName":"기관","version":1,"entries":[],"extra":{"$undefined":true}}',
  '{"agencyName":"기관","version":1,"entries":[],"extra":{"$object16":[["x",1]]}}',
  '{"agencyName":"기관","version":1,"entries":[],"__proto__":{"polluted":true}}',
];
const entry={term:'\ud800',agencyName:'기관',rationale:'승인',approver:'홍길동',approvedDate:'2026-01-01',reviewDate:'2026-06-01'};
inputs.push(JSON.stringify({agencyName:'기관',version:1,entries:[entry]}));
inputs.push(JSON.stringify({agencyName:'기관',version:1,entries:[entry,entry]}));
const fixtures=inputs.map(input=>({input,outputJson:JSON.stringify(original.validateRulePack(input))}));
fs.mkdirSync(new URL('../domain-core/fixtures/',import.meta.url),{recursive:true});
fs.writeFileSync(new URL('../domain-core/fixtures/json-boundaries.json',import.meta.url),JSON.stringify(fixtures,null,2)+'\n');
console.log(fixtures.length+' exact original JSON/surrogate boundary fixtures');
