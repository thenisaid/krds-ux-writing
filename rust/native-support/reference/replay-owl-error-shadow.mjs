import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import {fileURLToPath,pathToFileURL} from 'node:url';
const crate=path.resolve(path.dirname(fileURLToPath(import.meta.url)),'../proof/owl-error-rs');
const records=fs.readFileSync(path.join(crate,'cases.jsonl'),'utf8').trim().split('\n').map(JSON.parse);
assert.equal(records.length,8);
const summaries=[];
for(const mode of ['shadow','new']) {
  process.env.RUST_ANYTHING_MODE=mode;
  const module=await import(pathToFileURL(path.join(crate,'shadow/native-owl-error-proof.shadow.ts')).href+`?mode=${mode}`);
  const mismatches=[];
  module.onMismatch(issue=>mismatches.push(issue));
  for(const record of records) assert.equal(JSON.stringify(module[record.fn](...record.args)),JSON.stringify(record.ok),record.args[0].id);
  assert.equal(mismatches.length,0);
  if(mode==='shadow') assert.equal(module.shadowStats.calls,records.length);
  summaries.push({mode,total:records.length,passed:records.length,nativeComparisons:module.shadowStats.calls,mismatches:module.shadowStats.mismatches});
}
console.log(JSON.stringify({summaries},null,2));
