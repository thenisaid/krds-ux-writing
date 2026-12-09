import assert from 'node:assert/strict';
import { observeInput } from '../hosted-238f5bc-native-method-counterpart-20261209/02-exact-unchanged-Request-construction-block.mjs';

assert.equal(process.version, 'v22.23.5');
const inputs = ['GET', 'HEAD', 'get', 'POST', 'OPTIONS', 'options']
  .map(method => ({ label: 'unrecorded-array-method-' + method,
    input: { request: { method: [method], body: '{}' } } }));
const records = [];
for (let repeat = 0; repeat < 2; repeat++) {
  for (const item of inputs) {
    const observations = observeInput(item);
    assert.equal(observations.length, 1);
    const [actual] = observations;
    const method = item.input.request.method || 'POST';
    records.push({ repeat, label: item.label, exact_input: item.input,
      raw_method_type: typeof method,
      raw_exact_GET_or_HEAD_body_omission: method === 'GET' || method === 'HEAD',
      raw_Cloudflare_callback_selection: method === 'OPTIONS' ? 'OPTIONS' : 'POST',
      actual_constructor_observation: actual,
      actual_Vercel_constructed_method: actual.actual_host_request?.method ?? null });
  }
}
const pairs = inputs.map(item => {
  const [first, second] = records.filter(record => record.label === item.label);
  const strip = ({ repeat, ...record }) => record;
  assert.deepEqual(strip(first), strip(second));
  return { label: item.label, equal: true };
});
process.stdout.write(JSON.stringify({ schema: 'krds/unrecorded-actual-Node-raw-method-value-controls@1',
  Node_version: process.version, actual_executable: process.execPath, exact_inputs: inputs,
  actual_records: records, exact_repeat_pairs: pairs,
  original_or_provider_handlers_executed: false, original_wire_fixtures_recorded_or_rewritten: false,
  native_or_provider_execution_claimed: false }, null, 2) + '\n');
