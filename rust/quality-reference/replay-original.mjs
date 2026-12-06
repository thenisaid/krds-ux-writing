// Re-run the immutable recording twice through the unchanged original programs.
import fs from 'node:fs';
import crypto from 'node:crypto';
import assert from 'node:assert/strict';
import {scenario} from './index.ts';
const data = fs.readFileSync(new URL('../quality-rs/cases.jsonl',import.meta.url));
const cases = data.toString('utf8').split('\n').filter(Boolean).map(JSON.parse);
const start = performance.now();
for (let repeat=0;repeat<2;repeat++) {
  for (const [index,record] of cases.entries()) assert.deepEqual(scenario(record.args[0]),record.ok,`original repeat=${repeat} case=${index}`);
}
const report = {passed:true,total:cases.length,repeats:2,record_sha256:crypto.createHash('sha256').update(data).digest('hex'),elapsed_ms:performance.now()-start};
fs.writeFileSync(new URL('original-replay.json',import.meta.url),JSON.stringify(report,null,2)+'\n');
console.log(JSON.stringify(report));
