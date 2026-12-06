// Test infrastructure only. Reuse complete product pages and replace Web API sinks.
import assert from 'node:assert/strict';
import { chromium } from '/Users/7457948/.claude/skills/gstack/node_modules/playwright/index.mjs';
import { readFile, writeFile, mkdir } from 'node:fs/promises';
import { resolve, join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { createHash } from 'node:crypto';

const owner = resolve(import.meta.dirname, '..'), root = resolve(owner, '../../..');
const packageRoot = resolve(process.env.PRODUCT_FINAL_PACKAGE);
const origin = process.env.PRODUCT_FINAL_FIXTURE_URL;
assert.match(origin, /^http:\/\/127\.0\.0\.1:[1-9][0-9]*$/);
assert.ok(packageRoot.startsWith(join(root, 'rust/dist') + '/'));
const evidence = join(owner, 'evidence/screens-final-coercion');
await mkdir(evidence);
const host = await readFile(join(owner, 'inputs/host-sinks.js'), 'utf8');
const reference = JSON.parse(await readFile(join(owner, 'inputs/reference-sources.json'), 'utf8'));
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const browser = await chromium.launch({ headless: true });
const records = [];
try {
  for (const kind of ['generator', 'lint', 'offline']) for (const variant of ['original', 'rust']) {
    const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, colorScheme: 'light', locale: 'ko-KR', timezoneId: 'Asia/Seoul', extraHTTPHeaders: { 'x-product-final-variant': variant } });
    const record = { kind, variant, configured: [], requests: [], errors: [], blocked: [], consumed: [], screenshot: variant + '-' + kind + '.png' };
    const consumed = [];
    await context.addInitScript({ content: host });
    await context.route('**/*', route => {
      const request = route.request(), url = request.url();
      if (url.startsWith(origin + '/') || url.startsWith('file:') || url.startsWith('blob:') || url.startsWith('data:')) return route.continue();
      if (variant === 'original' && url === 'https://cdn.jsdelivr.net/npm/markdown-it@14.1.0/dist/markdown-it.min.js') return route.fulfill({ status: 200, contentType: 'text/javascript', headers: { 'access-control-allow-origin': '*' }, body: reference.markdown });
      if (variant === 'original' && url === 'https://cdn.jsdelivr.net/npm/dompurify@3.1.6/dist/purify.min.js') return route.fulfill({ status: 200, contentType: 'text/javascript', headers: { 'access-control-allow-origin': '*' }, body: reference.purify });
      record.blocked.push({ url, method: request.method() }); return route.abort('blockedbyclient');
    });
    const page = await context.newPage();
    page.on('request', request => record.requests.push({ url: request.url(), type: request.resourceType(), method: request.method() }));
    page.on('pageerror', error => record.errors.push(String(error)));
    page.on('response', response => {
      if (['document', 'script', 'stylesheet'].includes(response.request().resourceType()) || /\.wasm(?:$|\?)/.test(response.url())) consumed.push(response.body().then(bytes => record.consumed.push({ url: response.url(), bytes: bytes.length, sha256: sha(bytes) })));
    });
    try {
      const url = kind === 'offline' ? pathToFileURL(join(variant === 'original' ? join(root, 'offline-app') : join(packageRoot, 'offline'), 'index.html')).href : origin + (kind === 'generator' ? '/generator/' : '/lint.html');
      await page.goto(url, { waitUntil: 'load' }); await page.waitForTimeout(100);
      record.url = page.url();
      record.configured = await page.evaluate(kind => {
        const values = kind === 'generator' ? [['agency-name', '서울😀시', 'input'], ['agency-type', '지방자치단체', 'change'], ['sample-1', '귀하의 신청이 반려되었습니다.', 'input']] : [[kind === 'lint' ? 'inputText' : 'input-text', '😀귀하의 신청이 반려되었습니다.\n구비서류를 제출해 주세요.', 'input']];
        return values.map(([id, configured, event]) => { const node = document.getElementById(id); node.value = configured; node.dispatchEvent(new Event(event, { bubbles: true })); return { id, configured, actual: node.value }; });
      }, kind);
      for (const value of record.configured) assert.equal(value.actual, value.configured);
      if (kind === 'generator') {
        await page.evaluate(() => { window.__productFinalHost.queueResponse({ raw: 'data:{"type":"chunk","text":"# 서울😀시\\n\\n귀하의 신청입니다.\\n다시 시도해 주세요."}\ndata:{"type":"done"}\n', byteChunkSize: 1 }); document.getElementById('generator-form').dispatchEvent(new Event('submit', { bubbles: true, cancelable: true })); });
        await page.waitForTimeout(150);
        assert.equal(await page.locator('#stream-output').getAttribute('aria-busy'), 'false');
      } else await page.evaluate(kind => document.getElementById(kind === 'lint' ? 'lintBtn' : 'lint-btn').click(), kind);
      record.scripts = await page.evaluate(() => [...document.scripts].map(script => ({ src: script.src, type: script.type })));
      record.legacy = await page.evaluate(() => ({ linter: typeof window.KRDSLint, markdown: typeof window.markdownit, sanitizer: typeof window.DOMPurify, node: typeof window.process, require: typeof window.require, ipc: typeof window.electronAPI }));
      record.csp = await page.evaluate(() => document.querySelector('meta[http-equiv="Content-Security-Policy"]')?.content || null);
      if (variant === 'rust') for (const value of Object.values(record.legacy)) assert.equal(value, 'undefined');
      if (kind === 'offline') assert.equal(record.requests.filter(request => /^https?:/.test(request.url)).length, 0);
      await page.screenshot({ path: join(evidence, record.screenshot), fullPage: true });
      record.passed = true;
    } catch (error) { record.passed = false; record.failure = String(error.stack || error); }
    finally { await Promise.allSettled(consumed); await context.close(); }
    records.push(record); console.log(JSON.stringify({ kind, variant, passed: record.passed, screenshot: record.screenshot, failure: record.failure }));
  }
} finally { await browser.close(); }
await writeFile(join(evidence, 'observations.json'), JSON.stringify({ schema: 'krds/product-final-visuals@2', packageRoot, origin, driverSha256: sha(await readFile(import.meta.filename)), hostSha256: sha(host), records }, null, 2) + '\n', { flag: 'wx' });
if (records.some(record => !record.passed)) process.exitCode = 1;
