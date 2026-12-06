import fs from 'node:fs';
import assert from 'node:assert/strict';
import crypto from 'node:crypto';
import {runOriginal} from './reference.mjs';
const inputs = [null, [], {}, {tool:'unknown'}, {tool:'sync-commit'}];
for (const failed of ['configure-name','configure-email','diff','add','commit','push']) {
  for (const code of [0,1,2,128]) inputs.push({tool:'sync-commit',results:{diff:{code:1},[failed]:{code,stdout:`${failed}: 한글 😀\n`,stderr:code?`${failed}: 실패\n`:''}}});
}
for (const stdout of ['', 'https://krds.example.test\n', 'https://krds.example.test\n\n', '한국어 😀\r\n', 'first\nsecond\n', '  preserved  \n']) {
  for (const code of [0,1,2]) inputs.push({tool:'deploy-capture',env:{VERCEL_TOKEN:'recording-only'},results:{vercel:{stdout,stderr:code?'synthetic failure\n':'',code}}});
}
for (const env of [{},{KRDS_REF_NAME:'main',KRDS_SHA:'abc123',KRDS_DEPLOY_URL:'https://krds.example.test'},
  {KRDS_REF_NAME:'한글😀',KRDS_SHA:'abcdef',KRDS_DEPLOY_URL:'https://krds.example.test/a?b=1&c=2'},
  {KRDS_REF_NAME:'',KRDS_SHA:'',KRDS_DEPLOY_URL:''}]) inputs.push({tool:'deploy-summary',env});
const records = inputs.map(input => {
  try { const value=runOriginal(input);assert.deepEqual(value,runOriginal(input));return {input,ok:true,value}; }
  catch(error){assert.throws(()=>runOriginal(input),{name:error.name,message:error.message});return {input,ok:false,name:error.name,message:error.message};}
});
fs.writeFileSync('rust/ci-ops-reference/inputs.jsonl',inputs.map(input=>JSON.stringify({fn:'scenario',args:[input]})).join('\n')+'\n');
fs.writeFileSync('rust/ci-ops-reference/original-cases.jsonl',records.map(JSON.stringify).join('\n')+'\n');
const hashes = {};
for(const name of ['sync-prompts.yml','deploy-vercel.yml']) hashes[name]=crypto.createHash('sha256').update(fs.readFileSync('rust/reference-workflows/'+name)).digest('hex');
fs.writeFileSync('rust/ci-ops-reference/original.json',JSON.stringify({total:records.length,selfReplay:records.length,normalization:'none',hashes},null,2)+'\n');
console.log(`Original workflow operations replay ${records.length}/${records.length}`);
