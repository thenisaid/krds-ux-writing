// Proof only: compare native outputs and error classes/messages without a
// generated shadow's original-error short circuit. No expected values change.
import fs from 'node:fs';
import assert from 'node:assert/strict';
import {createRequire} from 'node:module';
import {runOriginal} from './reference.mjs';
const native = createRequire(import.meta.url)('../ci-ops-rs/index.cjs');
function decode(value) {
  if (Array.isArray(value)) return value.map(decode);
  if (value === null || typeof value !== 'object') return value;
  if (Object.keys(value).length === 1) {
    if ('$undefined' in value) return undefined;
    if ('$num' in value) return Number(value.$num);
    if ('$utf16' in value) return String.fromCharCode(...value.$utf16);
    if ('$object' in value) return Object.fromEntries(Object.entries(value.$object).map(([key,item])=>[key,decode(item)]));
  }
  return Object.fromEntries(Object.entries(value).map(([key,item])=>[key,decode(item)]));
}
let total=0, successes=0, errors=0;
for (const line of fs.readFileSync('rust/ci-ops-rs/cases.jsonl','utf8').trim().split('\n')) {
  const item=JSON.parse(line), args=item.args.map(decode);
  if ('error' in item) {
    let originalError;
    try {runOriginal(args[0]);} catch (error) {originalError=error;}
    assert.ok(originalError, `original error ${total}`);
    assert.equal(originalError.message,item.error,`original immutable message ${total}`);
    await assert.rejects(native[item.fn](...args),{name:originalError.name,message:item.error},`native error ${total}`);
    errors++;
  } else {
    const actual=await native[item.fn](...args);
    assert.equal(JSON.stringify(actual),JSON.stringify(item.ok),`ordered output ${total}`);
    successes++;
  }
  total++;
}
console.log(JSON.stringify({total,successes,errors,nativeCompared:total,normalization:'none'},null,2));
