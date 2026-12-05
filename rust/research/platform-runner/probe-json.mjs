// Verification only: these diagnostics are never copied into a deployable project.
import { Miniflare, convertV4MiniflareOptions } from 'miniflare';
import { writeFile } from 'node:fs/promises';
import { resolve } from 'node:path';

const mf = new Miniflare(convertV4MiniflareOptions({
  workers: [{
  name: 'krds-json-probe',
  modules: true,
  compatibilityDate: '2026-12-05',
  script: `export default { async fetch(request) {
    const copy = request.clone();
    const text = await copy.text();
    let parsed = null, error = null;
    try { parsed = await request.json(); } catch (e) { error = e.message; }
    return Response.json({ firstUnits: Array.from(text.slice(0, 4), c => c.charCodeAt(0)), parsed, error });
  } };`,
  }],
}));
const results = [];
try {
  for (let boms = 0; boms < 4; boms++) {
    const body = new TextEncoder().encode('\ufeff'.repeat(boms) + '{"한국어":"서울😀시","lone":"\\ud800"}');
    let parsed = null, error = null;
    try { parsed = await new Request('https://probe.invalid', { method: 'POST', body }).json(); } catch (e) { error = e.message; }
    const response = await mf.dispatchFetch('https://probe.invalid', { method: 'POST', body });
    results.push({ boms, node: { parsed, error }, workerd: await response.json() });
  }
  const output = { nodeVersion: process.version, compatibilityDate: '2026-12-05', cases: results };
  await writeFile(resolve(import.meta.dirname, '../../cloudflare/evidence/workerd-json-bom.json'), JSON.stringify(output, null, 2) + '\n');
  process.stdout.write(JSON.stringify(output, null, 2) + '\n');
} finally {
  await mf.dispose();
}
