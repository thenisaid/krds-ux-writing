// Index captures without changing observations or pass/fail comparisons.
import { readFile, readdir, writeFile } from 'node:fs/promises';
import { resolve, join } from 'node:path';
import { isDeepStrictEqual } from 'node:util';
import assert from 'node:assert/strict';
const owner = resolve(import.meta.dirname, '..'), evidence = join(owner, 'evidence');
const [output, ...groups] = process.argv.slice(2);
assert.ok(output && groups.length, 'Usage: aggregate-final.mjs <output name> <evidence groups...>');
for (const name of [output, ...groups]) assert.match(name, /^[a-z0-9-]+$/);
const selected = new Map(), occurrences = [];
for (const group of groups) {
  for (const file of (await readdir(join(evidence, group))).sort()) {
    if (!file.endsWith('.json') || file.startsWith('summary')) continue;
    const record = JSON.parse(await readFile(join(evidence, group, file), 'utf8'));
    if (record.name) {
      occurrences.push({ name: record.name, path: group + '/' + file, passed: record.passed, differences: record.differences.length, failures: record.failures.length });
      selected.set(record.name, { record, path: group + '/' + file });
    }
  }
}
const records = [], keyOrderDifferences = [];
let pairedCheckpoints = 0, matchingCheckpoints = 0, configuredValuesReadBack = 0;
for (const [name, { record, path }] of selected) {
  const original = record.original.steps, rust = record.rust.steps;
  pairedCheckpoints += original.length;
  matchingCheckpoints += original.filter((step, index) => isDeepStrictEqual(step, rust[index])).length;
  configuredValuesReadBack += (record.original.observations.valuesReadBack?.length || 0) + (record.rust.observations.valuesReadBack?.length || 0);
  for (let index = 0; index < Math.min(original.length, rust.length); index++) {
    const left = original[index].value?.sinks?.requests || [], right = rust[index].value?.sinks?.requests || [];
    for (let request = 0; request < Math.min(left.length, right.length); request++) {
      if (!isDeepStrictEqual(Object.keys(left[request].body), Object.keys(right[request].body))) {
        keyOrderDifferences.push({ name, checkpoint: original[index].label, request, original: Object.keys(left[request].body), rust: Object.keys(right[request].body) });
      }
    }
  }
  records.push({ name, path, kind: record.kind, passed: record.passed, checkpoints: original.length, differences: record.differences, failures: record.failures,
    rustPageErrors: record.rust.observations.pageErrors || [], unexpectedRustScripts: record.unexpectedRustScripts || [],
    rustRequestedScripts: (record.rust.observations.requests || []).filter(request => request.type === 'script').map(request => request.url),
    originalConsumed: record.original.observations.consumed || [], rustConsumed: record.rust.observations.consumed || [] });
}
const report = { schema: 'krds/product-final-evidence-index@2', note: 'The last occurrence selects the independent completed run; all historical captures and raw comparison failures remain intact.',
  groups, occurrences, scenarios: records.length, strictlyPassingScenarios: records.filter(record => record.passed).length,
  pairedCheckpoints, matchingCheckpoints, configuredValuesReadBack, keyOrderDifferences,
  rustPageErrors: records.flatMap(record => record.rustPageErrors.map(error => ({ name: record.name, error }))), unexpectedRustScripts: records.flatMap(record => record.unexpectedRustScripts), records };
await writeFile(join(evidence, output + '.json'), JSON.stringify(report, null, 2) + '\n', { flag: 'wx' });
console.log(JSON.stringify({ output, scenarios: report.scenarios, strictlyPassingScenarios: report.strictlyPassingScenarios,
  pairedCheckpoints, matchingCheckpoints, configuredValuesReadBack, keyOrderDifferences: keyOrderDifferences.length,
  rustPageErrors: report.rustPageErrors.length, unexpectedRustScripts: report.unexpectedRustScripts.length }));
