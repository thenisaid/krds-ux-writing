// Local reference verification only; never loaded by the Rust application.
import assert from 'node:assert/strict';
import { readFile, readdir } from 'node:fs/promises';
import { resolve, join } from 'node:path';
import { pathToFileURL } from 'node:url';

const crate = resolve(process.argv[2]);
let shadow = process.argv[3];
if (!shadow) {
  const files = (await readdir(join(crate, 'shadow'))).filter(file => file.endsWith('.shadow.ts'));
  assert.equal(files.length, 1, 'one generated shadow per characterization unit');
  shadow = join(crate, 'shadow', files[0]);
}
process.env.RUST_ANYTHING_MODE = 'shadow';
const module = await import(pathToFileURL(resolve(shadow)));
const mismatches = [];
module.onMismatch(value => mismatches.push(value));
const cases = (await readFile(join(crate, 'cases.jsonl'), 'utf8')).trim().split('\n').map(line => JSON.parse(line));
for (const test of cases) {
  try {
    await module[test.fn](...test.args);
    assert.ok(!('error' in test), 'recorded error must still throw');
  } catch (error) {
    if (!('error' in test)) throw error;
    assert.equal(error.message, test.error);
  }
}
// A generated async shadow compares in a microtask after the original settles.
await new Promise(resolve => setImmediate(resolve));
await new Promise(resolve => setImmediate(resolve));
assert.equal(module.shadowStats.calls, cases.length, 'Rust compared every recorded call');
assert.equal(module.shadowStats.mismatches, 0, JSON.stringify(mismatches));
assert.equal(mismatches.length, 0);
console.log(JSON.stringify({ cases: cases.length, ...module.shadowStats, mismatchesReported: mismatches.length, passed: true }, null, 2));
