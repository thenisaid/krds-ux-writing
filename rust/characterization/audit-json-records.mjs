// Verify that added cases have not changed any earlier recorded expected output.
import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';
const here=import.meta.dirname;
const root=path.resolve(here,'..');
const rows=[];
for (const [directory,stem] of [['server-rs','native'],['api-rs','api'],['functions-rs','functions']]) {
  const read=file=>fs.readFileSync(file,'utf8').trim().split('\n').map(JSON.parse);
  const before=read(path.join(here,stem+'-cases-before-json.jsonl'));
  const after=read(path.join(root,directory,'cases.jsonl'));
  for (const original of before) {
    const actual=after.find(row=>JSON.stringify([row.fn,row.args,row.kwargs])===JSON.stringify([original.fn,original.args,original.kwargs]));
    assert.deepEqual(actual,original,'prior immutable recording: '+directory);
  }
  const diff=JSON.parse(fs.readFileSync(path.join(here,stem+'-json-diff-before.json')));
  rows.push({directory,original:before.length,total:after.length,priorRecordsUnchanged:true,diffSummary:Object.fromEntries(Object.entries(diff).filter(([key])=>!['cases','mismatches','differences','groups'].includes(key))),firstDifferences:(diff.differences||diff.mismatches||[]).slice(0,3).map(({fn,at})=>({fn,at}))});
}
fs.writeFileSync(path.join(here,'json-record-audit.json'),JSON.stringify(rows,null,2)+'\n');
console.log(JSON.stringify(rows,null,2));
