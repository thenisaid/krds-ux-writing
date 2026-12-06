// Characterization only: replay actual async shadow calls, including failures.
import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';
import {pathToFileURL} from 'node:url';
const crate = path.resolve(process.argv[2]);
const metadata = JSON.parse(fs.readFileSync(path.join(crate, 'rust-anything.json')));
const stem = metadata.crate_name.replace(/-rs$/, '');
const shadowPath = path.join(crate, 'shadow', `${stem}.shadow.ts`);
let shadowSource = fs.readFileSync(shadowPath, 'utf8');
if (!shadowSource.includes('comparisons: 0')) {
  shadowSource = shadowSource.replace('shadowStats = { calls: 0, mismatches: 0 }',
    'shadowStats = { calls: 0, mismatches: 0, comparisons: 0 }');
  shadowSource = shadowSource.replace('function compare(name: string, args: unknown[], expected: unknown, actual: unknown): void {',
    'function compare(name: string, args: unknown[], expected: unknown, actual: unknown): void {\n  shadowStats.comparisons++');
  assert.ok(shadowSource.includes('shadowStats.comparisons++'), 'generated comparison observer');
  fs.writeFileSync(shadowPath, shadowSource);
}
const shadow = await import(pathToFileURL(shadowPath));
const differences = [];
shadow.onMismatch(value => differences.push(value));
function decode(value) {
  if (Array.isArray(value)) return value.map(decode);
  if (value === null || typeof value !== 'object') return value;
  if (Object.keys(value).length === 1) {
    if ('$undefined' in value) return undefined;
    if ('$num' in value) return Number(value.$num);
    if ('$utf16' in value) {
      let text='';
      for (let i=0;i<value.$utf16.length;i+=8192) text+=String.fromCharCode(...value.$utf16.slice(i,i+8192));
      return text;
    }
    if ('$bytes' in value) return Uint8Array.from(value.$bytes);
    if ('$buffer' in value) return Buffer.from(value.$buffer);
    if ('$bigint' in value) return BigInt(value.$bigint);
    if ('$map' in value) return new Map(value.$map.map(([key,item])=>[decode(key),decode(item)]));
    if ('$set' in value) return new Set(value.$set.map(decode));
    if ('$date' in value) return new Date(value.$date);
    if ('$typed' in value) return globalThis[value.$typed.kind].from(value.$typed.values.map(decode));
    if ('$object' in value) return Object.fromEntries(Object.entries(value.$object).map(([k, v]) => [k, decode(v)]));
  }
  return Object.fromEntries(Object.entries(value).map(([k, v]) => [k, decode(v)]));
}
let succeeded = 0, threw = 0;
let index = 0;
for (const line of fs.readFileSync(path.join(crate, 'cases.jsonl'), 'utf8').trim().split('\n')) {
  const item = JSON.parse(line);
  let actualError;
  try {
    await shadow[item.fn](...item.args.map(decode));
  } catch (error) {
    actualError=error;
  }
  if ('error' in item) {
    assert.ok(actualError, `original error record ${index} must throw`);
    assert.equal(actualError.message, item.error, `original error record ${index}`);
    threw++;
  } else {
    assert.equal(actualError, undefined, `original success record ${index}`);
    succeeded++;
  }
  index++;
}
assert.equal(shadow.shadowStats.calls, succeeded);
const deadline = Date.now()+30000;
while (shadow.shadowStats.comparisons < succeeded && Date.now() < deadline) {
  await new Promise(resolve=>setTimeout(resolve,5));
}
assert.equal(shadow.shadowStats.comparisons, succeeded, 'every native async comparison settled');
assert.equal(shadow.shadowStats.mismatches, 0, JSON.stringify(differences));
console.log(JSON.stringify({total: succeeded + threw, compared: succeeded, originalThrows: threw, ...shadow.shadowStats}, null, 2));
