// Local MV3 qualification only. gstack blocks chrome-extension navigation;
// this isolated Playwright profile exercises the real packaged popup and worlds.
// Nothing in this file is shipped with the Rust extension.
import assert from 'node:assert/strict';
import { chromium } from '/Users/7457948/.claude/skills/gstack/node_modules/playwright/index.mjs';
import { createHash } from 'node:crypto';
import { resolve } from 'node:path';
import { mkdir, writeFile } from 'node:fs/promises';

const extension = resolve('rust/extension/dist');
const evidence = resolve('rust/extension/evidence');
const id = [...createHash('sha256').update(extension).digest('hex').slice(0,32)]
  .map(digit => String.fromCharCode(97 + parseInt(digit,16))).join('');
await mkdir(evidence, { recursive: true });
const context = await chromium.launchPersistentContext(resolve(evidence, 'mv3-profile'), {
  headless: false,
  args: ['--headless=new', `--disable-extensions-except=${extension}`, `--load-extension=${extension}`],
  viewport: { width: 1280, height: 900 },
});
await context.route('https://**', route => route.abort('blockedbyclient'));
const errors = [], requests = [], checks = [];
context.on('page', page => {
  page.on('pageerror', error => errors.push(String(error)));
  page.on('console', message => { if (['error','warning'].includes(message.type())) errors.push(message.text()); });
});
context.on('request', request => requests.push(request.url()));
try {
  const page = await context.newPage();
  await page.goto('http://127.0.0.1:8300/lint.html');
  await page.waitForSelector('.krds-inline-lint-backdrop');
  assert.equal(await page.evaluate(() => window.__krdsValueHookInstalled),true);
  assert.equal(await page.locator('.krds-inline-lint-backdrop').count(),1);
  assert.equal(await page.evaluate(() => typeof window.KRDSLint),'undefined');
  checks.push('MAIN-world native setter hook and isolated WASM overlay initialize once without a legacy engine');
  const source = String.fromCharCode(0xD800) + '😀귀하의 신청이 반려되었습니다.\n구비서류를 제출해 주세요.' + String.fromCharCode(0xDC00);
  await page.evaluate(source => {
    const area = document.querySelector('#inputText');
    area.value = source;
    area.dispatchEvent(new Event('input',{ bubbles:true }));
  },source);
  await page.waitForFunction(source => document.querySelector('.krds-inline-lint-highlights').textContent === source + '\n',source);
  assert.equal(await page.locator('#charCount').textContent(),String(source.length));
  await page.locator('#lintBtn').click();
  assert.ok((await page.locator('#issuesList').textContent()).includes('4열'));
  const jargon = page.locator('mark.krds-inline-lint-mark').filter({ hasText: '귀하' }).first();
  await jargon.click();
  assert.equal(await page.locator('.krds-inline-lint-popover').getAttribute('role'),'dialog');
  assert.equal(await page.locator('.krds-popover-apply').count(),0);
  checks.push('Korean/emoji/lone-surrogate text retains UTF-16 column 4 and non-applyable alternatives');
  await page.locator('mark.krds-inline-lint-mark').filter({ hasText: '구비서류' }).first().click();
  await page.locator('.krds-popover-apply').click();
  assert.equal(await page.locator('#inputText').inputValue(),source.replace('구비서류','준비할 서류'));
  assert.equal(await page.evaluate(() => document.execCommand('undo')),true);
  assert.equal(await page.locator('#inputText').inputValue(),source);
  checks.push('Exact-range application preserves surrogate units and the native undo stack');
  const changed = '추가😀 ' + source;
  await page.evaluate(source => document.querySelector('#inputText').value = source,changed);
  await page.waitForFunction(source => document.querySelector('.krds-inline-lint-highlights').textContent === source + '\n',changed);
  checks.push('MAIN-world programmatic value changes reach the isolated 400ms debounce');
  await page.locator('mark.krds-inline-lint-mark').first().click();
  await page.keyboard.press('Escape');
  assert.equal(await page.locator('.krds-inline-lint-popover').isVisible(),false);
  await page.locator('mark.krds-inline-lint-mark').first().click();
  await page.locator('h1').click();
  assert.equal(await page.locator('.krds-inline-lint-popover').isVisible(),false);
  checks.push('Escape and outside clicks close the real popover');
  await page.evaluate(() => {
    const area = document.querySelector('#inputText');
    area.style.height = '220px';
    area.value = ('구비서류를 제출해 주세요.\n').repeat(25);
  });
  await page.waitForTimeout(450);
  const scrolled = await page.evaluate(() => {
    const area = document.querySelector('#inputText');
    area.scrollTop = 24;
    area.dispatchEvent(new Event('scroll'));
    window.dispatchEvent(new Event('resize'));
    const backdrop = document.querySelector('.krds-inline-lint-backdrop');
    return { top:area.scrollTop,transform:document.querySelector('.krds-inline-lint-highlights').style.transform,
      width:backdrop.style.width,height:backdrop.style.height,expectedWidth:area.offsetWidth+'px',expectedHeight:area.offsetHeight+'px' };
  });
  assert.ok(scrolled.top > 0);
  assert.equal(scrolled.transform,`translate(0px, ${-scrolled.top}px)`);
  assert.equal(scrolled.width,scrolled.expectedWidth);
  assert.equal(scrolled.height,scrolled.expectedHeight);
  checks.push('Native scroll, resize and matching CSS geometry stay aligned');
  await page.locator('.opt-chip[data-opt="checkAdminJargon"]').click();
  await page.waitForTimeout(450);
  assert.equal(await page.locator('.opt-chip[data-opt="checkAdminJargon"]').getAttribute('aria-checked'),'false');
  assert.equal(await page.locator('mark.krds-inline-lint-mark').filter({ hasText:'구비서류' }).count(),0);
  checks.push('Product option chips control the independent isolated linter');
  await page.screenshot({ path:resolve(evidence,'packaged-content.png'), fullPage:true });
  const popup = await context.newPage();
  await popup.goto(`chrome-extension://${id}/popup.html`);
  await popup.waitForFunction(() => document.activeElement.id === 'searchInput');
  // Only the platform navigation API is mocked. Actual Rust event handlers run.
  await popup.evaluate(() => {
    window.__testTabs = [];
    chrome.tabs.create = options => { window.__testTabs.push(options.url); return Promise.resolve(options); };
  });
  await popup.locator('#searchInput').fill('에러');
  assert.ok(await popup.locator('.result-item').count() > 0);
  assert.ok(await popup.locator('.result-item mark').count() > 0);
  await popup.locator('#searchInput').press('ArrowDown');
  assert.equal(await popup.locator('.result-item').first().evaluate(element => document.activeElement === element),true);
  await popup.keyboard.press('Enter');
  assert.ok((await popup.evaluate(() => window.__testTabs[0])).startsWith('https://thenisaid.github.io/krds-ux-writing/'));
  checks.push('Packaged popup WASM focuses search, highlights matches and navigates results by keyboard');
  await popup.locator('#clearBtn').click();
  assert.equal(await popup.locator('#searchInput').inputValue(),'');
  assert.equal(await popup.evaluate(() => document.activeElement.id),'searchInput');
  await popup.locator('.chip[data-section="button"]').click();
  assert.equal(await popup.locator('.chip[data-section="button"]').getAttribute('aria-pressed'),'true');
  await popup.locator('#fullGuideBtn').click();
  assert.equal(await popup.evaluate(() => window.__testTabs.at(-1)),'https://thenisaid.github.io/krds-ux-writing/');
  checks.push('Popup clear/focus, category state and full-guide links use the original routes');
  await popup.screenshot({ path:resolve(evidence,'packaged-popup.png'), fullPage:true });
  assert.deepEqual(errors,[]);
  assert.ok(requests.every(url => url.startsWith('http://127.0.0.1:8300/') || url.startsWith(`chrome-extension://${id}/`)));
  assert.ok(!requests.some(url => /krds-lint\.js|jargon-dictionary\.js|rulepack-validator\.js|api\/generate/.test(url)));
  const result = { passed:true,checks,errors,requests,scrolled,externalRequests:0,paidRequests:0,extensionId:id };
  await writeFile(resolve(evidence,'packaged-result.json'),JSON.stringify(result,null,2)+'\n');
  console.log(JSON.stringify(result,null,2));
} finally { await context.close(); }
