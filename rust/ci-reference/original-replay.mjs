import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';
import {fileURLToPath} from 'node:url';
import {scenario} from './index.ts';
const dir=path.dirname(fileURLToPath(import.meta.url));
const inputs=fs.readFileSync(path.join(dir,'inputs.jsonl'),'utf8').trim().split('\n').map(JSON.parse);
const results=[];
const run=async (input) => {
  try {return {ok:true,value:await scenario(input)};}
  catch(error) {return {ok:false,name:error.name,message:error.message};}
};
for (const {args:[input]} of inputs) {
  const first=await run(input), second=await run(input);
  assert.equal(JSON.stringify(second),JSON.stringify(first),'original CI must replay itself as exact ordered JSON bytes');
  results.push({input,...first});
}
fs.writeFileSync(path.join(dir,'original-cases.jsonl'),results.map(JSON.stringify).join('\n')+'\n');
fs.writeFileSync(path.join(dir,'original-replay.json'),JSON.stringify({passed:results.length,total:results.length,noise:0},null,2)+'\n');
console.log('Original CI replay '+results.length+'/'+results.length+'; noise 0');
