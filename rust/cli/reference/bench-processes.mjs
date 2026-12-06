// Actual standalone processes, including startup; no reference callback timing.
import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {fileURLToPath} from 'node:url';
const here=path.dirname(fileURLToPath(import.meta.url));
const root=path.resolve(here,'../../..');
const cli=path.join(root,'rust/cli/target/release/krds-lint');
const cases=JSON.parse(fs.readFileSync(path.join(here,'../fixtures/cli-cases.json'),'utf8')).cases;
function run(native,item) {
  const result=spawnSync(native?cli:process.execPath,native?item.args:[path.join(root,'bin/krds-lint'),...item.args],{
    cwd:item.cwd,input:Buffer.from(item.stdinBase64,'base64'),encoding:'utf8',maxBuffer:32*1024*1024});
  if(result.error)throw result.error;
  assert.equal(result.status,item.exitCode,item.name);
  assert.equal(result.stdout,item.stdout,item.name+' stdout');
  assert.equal(result.stderr,item.stderr,item.name+' stderr');
}
for(const item of cases){run(false,item);run(true,item);}
const rows=[];
for(const native of [false,true]) {
  const samples=[];
  for(let trial=0;trial<2;trial++) {
    const start=process.hrtime.bigint();
    for(const item of cases)run(native,item);
    samples.push(Number(process.hrtime.bigint()-start)/cases.length);
  }
  rows.push({side:native?'Rust release CLI':'original Node CLI',cases:cases.length,samples_ns_per_process:samples,
    mean_ns_per_process:samples.reduce((a,b)=>a+b,0)/samples.length});
}
console.log(JSON.stringify({profile:'host standalone processes including startup',rows,
  speedup:rows[0].mean_ns_per_process/rows[1].mean_ns_per_process,
  native_exact_cases:cases.length},null,2));
