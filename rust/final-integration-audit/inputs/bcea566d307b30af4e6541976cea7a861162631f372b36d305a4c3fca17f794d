// Execute the actual native dispatcher with PATH empty; fixtures are owned.
import fs from 'node:fs';
import path from 'node:path';
import cp from 'node:child_process';
import crypto from 'node:crypto';
import assert from 'node:assert/strict';
import {scenario} from './index.ts';
const directory=path.dirname(new URL(import.meta.url).pathname);
const binary=path.resolve(process.argv[2]||path.join(directory,'../tools/target/release/krds-tools'));
const records=fs.readFileSync(path.join(directory,'../quality-rs/cases.jsonl'));
const rows=records.toString('utf8').split('\n').filter(Boolean).map(JSON.parse);
const real=fs.readFileSync(path.join(directory,'../../principles.md'),'utf8');
const additional=[];
for(const mode of ['lint','deploy']) {
  const input={mode,content:real};
  const expected=scenario(input);
  assert.deepEqual(scenario(input),expected,'real original repeats exactly');
  rows.push({fn:'scenario',args:[input],ok:expected});
  additional.push({input,ok:expected});
}
const results=[];
for(const [index,record] of rows.entries()) {
  let input=record.args[0];
  input=input&&typeof input==='object'&&!Array.isArray(input)?input:{};
  const root=fs.mkdtempSync(path.join(directory,'target/native-'));
  try {
    if(input.kind==='directory') fs.mkdirSync(path.join(root,'principles.md'));
    else if(input.kind!=='missing') fs.writeFileSync(path.join(root,'principles.md'),typeof input.bytes==='string'?Buffer.from(input.bytes,'base64'):typeof input.content==='string'?input.content:'');
    const args=['--root',root,'principles-lint',...(input.mode==='deploy'?['--deploy']:[])];
    const run=cp.spawnSync(binary,args,{cwd:root,env:{PATH:'',LANG:'C.UTF-8'},encoding:'utf8',timeout:10000});
    if(run.error) throw run.error;
    const actual={stdout:run.stdout,stderr:run.stderr,code:run.status};
    assert.deepEqual(actual,record.ok,`native process case=${index}`);
    results.push({index,passed:true,actual});
  } finally {fs.rmSync(root,{recursive:true,force:true});}
}
const hash=data=>crypto.createHash('sha256').update(data).digest('hex');
const report={passed:true,total:rows.length,record_sha256:hash(records),binary_sha256:hash(fs.readFileSync(binary)),runtime_PATH:'',additional_real_original_records:additional,rows:results};
fs.writeFileSync(path.join(directory,'process-replay.json'),JSON.stringify(report,null,2)+'\n');
console.log(JSON.stringify({passed:true,total:report.total,binary_sha256:report.binary_sha256}));
