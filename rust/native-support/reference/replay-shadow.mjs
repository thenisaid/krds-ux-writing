// Execute generated shadows and require both strict outputs and native comparisons.
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import {createRequire} from 'node:module';
import {fileURLToPath, pathToFileURL} from 'node:url';
const support = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const unit = process.argv[2];
assert.ok(['owl', 'switch', 'chrome'].includes(unit));
const crate = path.join(support, 'proof', `${unit}-rs`);
const shadowURL = pathToFileURL(process.argv[3] || path.join(crate, 'shadow', `native-${unit}-final.shadow.ts`));
const records = fs.readFileSync(path.join(crate, 'cases.jsonl'), 'utf8').trim().split('\n').map(JSON.parse);
const native = createRequire(import.meta.url)(path.join(crate, 'index.cjs'));
assert.ok(records.length > 0);
const summaries = [];
for (const mode of ['shadow', 'new']) {
  process.env.RUST_ANYTHING_MODE = mode;
  const module = await import(`${shadowURL.href}?mode=${mode}`);
  const mismatches = [];
  module.onMismatch(issue => mismatches.push(issue));
  let errors = 0;
  let supplementalComparisons = 0;
  for (const [index, record] of records.entries()) {
    let actual, error;
    try { actual = module[record.fn](...record.args); } catch (caught) { error = caught; }
    if (Object.hasOwn(record, 'error')) {
      assert.ok(error instanceof Error, `${mode} case ${index} must throw`);
      assert.equal(error.message, record.error, `${mode} case ${index} exact error`);
      if (mode === 'shadow') {
        // The generated TS shadow stops when the original throws. Supplement
        // that tool limitation with an actual native call and exact error text.
        let nativeError;
        try { native[record.fn](...record.args); } catch (caught) { nativeError = caught; }
        assert.ok(nativeError instanceof Error, `native case ${index} must throw`);
        assert.equal(nativeError.message, error.message, `case ${index} original/native error`);
        supplementalComparisons++;
      }
      errors++;
    } else {
      assert.equal(error, undefined, `${mode} case ${index} unexpected error`);
      assert.equal(JSON.stringify(actual), JSON.stringify(record.ok), `${mode} case ${index} exact output/order`);
    }
  }
  assert.equal(mismatches.length, 0, 'shadow reported a mismatch');
  if (mode === 'shadow') assert.equal(module.shadowStats.calls + supplementalComparisons, records.length, 'every native comparison must execute');
  summaries.push({mode, total: records.length, passed: records.length, errors,
                  nativeComparisons: module.shadowStats.calls, supplementalComparisons,
                  mismatches: module.shadowStats.mismatches});
}
console.log(JSON.stringify({unit, summaries}, null, 2));
