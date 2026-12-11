// Disjoint byte-response diagnostic. Retain the existing json-field assertion failures.
import assert from 'node:assert/strict';
import { chromium } from '/Users/7457948/.claude/skills/gstack/node_modules/playwright/index.mjs';
import { readFile, writeFile, mkdir } from 'node:fs/promises';
import { resolve, join } from 'node:path';
import { createHash } from 'node:crypto';
import { isDeepStrictEqual } from 'node:util';

const owner = resolve(import.meta.dirname, '..');
const origin = process.env.PRODUCT_FINAL_FIXTURE_URL;
assert.match(origin, /^http:\/\/127\.0\.0\.1:[1-9][0-9]*$/);
const evidence = join(owner, 'evidence/http-coercion-byte-diagnostic'); await mkdir(evidence);
const host = await readFile(join(owner, 'inputs/host-sinks.js'), 'utf8');
const reference = JSON.parse(await readFile(join(owner, 'inputs/reference-sources.json'), 'utf8'));
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const rawResponse = JSON.stringify({ error: ['앞😀', { toString: 42 }] });
const browser = await chromium.launch({ headless: true }), records = [];
try {
  for (const status of [400, 429, 500]) {
    const pair = { status, rawResponse, variants: {} };
    for (const variant of ['original', 'rust']) {
      const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, locale: 'ko-KR', colorScheme: 'light', extraHTTPHeaders: { 'x-product-final-variant': variant } });
      const record = { valuesReadBack: [], consumed: [], requests: [], blocked: [], pageErrors: [] }, work = [];
      await context.addInitScript({ content: host });
      await context.route('**/*', route => {
        const request = route.request(), url = request.url();
        if (url.startsWith(origin + '/') || url.startsWith('blob:') || url.startsWith('data:')) return route.continue();
        if (variant === 'original' && url === 'https://cdn.jsdelivr.net/npm/markdown-it@14.1.0/dist/markdown-it.min.js') return route.fulfill({ status: 200, contentType: 'text/javascript', headers: { 'access-control-allow-origin': '*' }, body: reference.markdown });
        if (variant === 'original' && url === 'https://cdn.jsdelivr.net/npm/dompurify@3.1.6/dist/purify.min.js') return route.fulfill({ status: 200, contentType: 'text/javascript', headers: { 'access-control-allow-origin': '*' }, body: reference.purify });
        record.blocked.push({ url, method: request.method() }); return route.abort('blockedbyclient');
      });
      const page = await context.newPage();
      page.on('pageerror', error => record.pageErrors.push(String(error)));
      page.on('request', request => record.requests.push({ url: request.url(), type: request.resourceType() }));
      page.on('response', response => { if (['document', 'script', 'stylesheet'].includes(response.request().resourceType()) || /\.wasm(?:$|\?)/.test(response.url())) work.push(response.body().then(bytes => record.consumed.push({ url: response.url(), bytes: bytes.length, sha256: sha(bytes) }))); });
      try {
        await page.goto(origin + '/generator/', { waitUntil: 'load' }); await page.waitForTimeout(100);
        record.valuesReadBack = await page.evaluate(() => [['agency-name', '서울😀시', 'input'], ['agency-type', '지방자치단체', 'change'], ['sample-1', '귀하의 신청이 반려되었습니다.', 'input']].map(([id, configured, event]) => { const node = document.getElementById(id); node.value = configured; node.dispatchEvent(new Event(event, { bubbles: true })); return { id, configured, actual: node.value }; }));
        for (const value of record.valuesReadBack) assert.equal(value.actual, value.configured);
        await page.evaluate(({ status, rawResponse }) => { window.__productFinalHost.queueResponse({ status, raw: rawResponse }); document.getElementById('generator-form').dispatchEvent(new Event('submit', { bubbles: true, cancelable: true })); }, { status, rawResponse });
        await page.waitForTimeout(100);
        record.value = await page.evaluate(() => ({ output: document.getElementById('output-content').innerHTML, quality: document.getElementById('quality-gates').innerHTML, score: document.getElementById('quality-score').textContent, busy: document.getElementById('stream-output').getAttribute('aria-busy'), error: document.getElementById('generating-error').textContent, fallback: document.getElementById('fallback-area').style.display, sinks: JSON.parse(window.__productFinalHost.stateJson()) }));
      } catch (error) { record.failure = String(error.stack || error); }
      finally { await Promise.allSettled(work); await context.close(); }
      pair.variants[variant] = record;
    }
    pair.rawStatesMatch = isDeepStrictEqual(pair.variants.original.value, pair.variants.rust.value);
    pair.passed = pair.rawStatesMatch && !Object.values(pair.variants).some(record => record.failure);
    records.push(pair); console.log(JSON.stringify({ status, passed: pair.passed, rawStatesMatch: pair.rawStatesMatch, original: pair.variants.original.value?.error, rust: pair.variants.rust.value?.error }));
  }
} finally { await browser.close(); }
await writeFile(join(evidence, 'observations.json'), JSON.stringify({ schema: 'krds/product-final-http-coercion-bytes@1', origin, driverSha256: sha(await readFile(import.meta.filename)), hostSha256: sha(host), rawResponse, note: 'The unchanged full driver passed json instead of raw to its Web API sink. This separate diagnostic supplies actual JSON response bytes and does not replace that capture or its assertions.', records }, null, 2) + '\n', { flag: 'wx' });
if (records.some(record => !record.passed)) process.exitCode = 1;
