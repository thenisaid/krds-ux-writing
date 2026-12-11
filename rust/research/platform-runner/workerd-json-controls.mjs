// Independent vendor-host controls; this worker is never a product input.
import assert from 'node:assert/strict';
import { readFile, lstat } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import { Miniflare, convertV4MiniflareOptions, Log, LogLevel } from 'miniflare';
import { nativeFetch, sha } from './runtime-fixtures.mjs';

export async function workerdJSONControls() {
  const producer = fileURLToPath(import.meta.url);
  const raw = await readFile(producer), mode = (await lstat(producer)).mode & 0o777;
  const script = `export default { async fetch(request) {
    const bytes = [...new Uint8Array(await request.clone().arrayBuffer())];
    const text = await request.clone().text();
    let parsed;
    try { parsed = { passed: true, value: await request.json() }; }
    catch (error) { parsed = { passed: false, name: error.name, message: error.message }; }
    return Response.json({ bytes, text, parsed, bodyUsed: request.bodyUsed });
  } };`;
  const runtime = new Miniflare(convertV4MiniflareOptions({ log: new Log(LogLevel.ERROR), workers: [{
    name: 'workerd-json-host-control', modules: true, script, compatibilityDate: '2026-12-05',
    unsafeDirectSockets: [{ host: '127.0.0.1', port: 0, proxy: false }],
    outboundService: 'workerd-json-no-outbound',
  }, {
    name: 'workerd-json-no-outbound', modules: true, compatibilityDate: '2026-12-05',
    script: `export default { fetch() { throw new Error('Independent JSON host control forbids outbound requests'); } };`,
  }] }));
  const observations = [];
  const text = '{"agencyName":"서울😀시","samples":["다음 행동"]}';
  try {
    const url = await runtime.unsafeGetDirectURL('workerd-json-host-control');
    assert.equal(url.hostname, '127.0.0.1');
    for (const bomCount of [0, 1, 2]) {
      const input = Buffer.from('\ufeff'.repeat(bomCount) + text);
      const response = await nativeFetch(url, { method: 'POST', body: input,
        headers: { 'Content-Type': 'application/json' } });
      assert.equal(response.status, 200);
      const actual = await response.json();
      assert.deepEqual(actual.bytes, [...input]);
      assert.equal(actual.text, '\ufeff'.repeat(Math.max(0, bomCount - 1)) + text);
      assert.equal(actual.parsed.passed, bomCount <= 1);
      assert.equal(actual.bodyUsed, true);
      if (bomCount <= 1) assert.deepEqual(actual.parsed.value, JSON.parse(text));
      else assert.equal(actual.parsed.name, 'SyntaxError');
      observations.push({ bom_count: bomCount, request_bytes: input.length,
        request_sha256: sha(input), actual, passed: true });
    }
  } finally { await runtime.dispose(); }
  assert.equal(sha(await readFile(producer)), sha(raw));
  assert.equal((await lstat(producer)).mode & 0o777, mode);
  return { schema: 'krds/independent-actual-workerd-json-bom-controls@1',
    runtime: 'actual workerd via pinned Miniflare loopback HTTP', compatibility_date: '2026-12-05',
    producer: { path: producer, bytes: raw.length, sha256: sha(raw), mode },
    worker_script_sha256: sha(script), actual_Node_version: process.version,
    observations, request_json_total_BOM_consumption: 1, passed: true,
    product_or_original_callback_executed: false, outbound_network_called: false };
}

if (process.argv[1] === fileURLToPath(import.meta.url)) console.log(JSON.stringify(await workerdJSONControls()));
