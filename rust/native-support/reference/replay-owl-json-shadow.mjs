import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import {fileURLToPath, pathToFileURL} from 'node:url';
const here=path.dirname(fileURLToPath(import.meta.url));
const crate=path.resolve(here,'../proof/owl-json-rs');
const records=fs.readFileSync(path.join(crate,'cases.jsonl'),'utf8').trim().split('\n').map(JSON.parse);
assert.equal(records.length,350);
const summaries=[];
for(const mode of ['shadow','new']) {
  process.env.RUST_ANYTHING_MODE=mode;
  const module=await import(pathToFileURL(path.join(crate,'shadow/native-owl-json-proof.shadow.ts')).href+`?mode=${mode}`);
  const mismatches=[];
  module.onMismatch(issue=>mismatches.push(issue));
  for(const record of records) {
    const actual=module[record.fn](...record.args);
    assert.equal(JSON.stringify(actual),JSON.stringify(record.ok),record.args[0].id);
  }
  assert.equal(mismatches.length,0);
  if(mode==='shadow') assert.equal(module.shadowStats.calls,records.length);
  summaries.push({mode,total:records.length,passed:records.length,nativeComparisons:module.shadowStats.calls,mismatches:module.shadowStats.mismatches});
}
console.log(JSON.stringify({summaries},null,2));
