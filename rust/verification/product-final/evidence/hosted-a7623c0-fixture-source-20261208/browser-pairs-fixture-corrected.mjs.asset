// Test infrastructure only: load complete, unchanged pages and replace Web API sinks.
import assert from 'node:assert/strict';
import { chromium } from '/Users/7457948/.claude/skills/gstack/node_modules/playwright/index.mjs';
import { readFile, writeFile, mkdir } from 'node:fs/promises';
import { resolve, join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { createHash } from 'node:crypto';

const owner = resolve(import.meta.dirname, '..');
const root = resolve(owner, '../../..');
const origin = process.env.PRODUCT_FINAL_FIXTURE_URL || (await readFile(join(owner, 'live/fixture-url.txt'), 'utf8')).trim();
assert.match(origin, /^http:\/\/127\.0\.0\.1:[1-9][0-9]*$/);
const packageRoot = process.env.PRODUCT_FINAL_PACKAGE ? resolve(process.env.PRODUCT_FINAL_PACKAGE) : null;
const runName = process.env.PRODUCT_FINAL_RUN || 'browser-pairs';
assert.match(runName, /^[a-z0-9-]+$/);
const evidence = join(owner, 'evidence', runName);
await mkdir(evidence, { recursive: true });
const source = JSON.parse(await readFile(join(owner, 'inputs/reference-sources.json'), 'utf8'));
const host = await readFile(join(owner, 'inputs/host-sinks.js'), 'utf8');
const sha = value => createHash('sha256').update(value).digest('hex');
const browser = await chromium.launch({ headless: true });
const SOURCE = '😀귀하의 신청이 반려되었습니다.\n다시 시도해 주세요.';
const FILTER_SOURCE = '😀귀하의 신청이 반려되었습니다.\n구비서류를 제출하시기 바랍니다. 오류가 발생했습니다.';
const RULEPACK = '{"agencyName":"서울😀시","version":"1.0","entries":[{"term":"귀하","rationale":"공식 서식에서 사용","agencyName":"서울😀시","approver":"김검토","approvedDate":"2026-01-01","reviewDate":"2027-12-31"}]}';
const LONE = '\ud800😀귀하의 신청이 반려되었습니다.\udc00';
const LONE_PACK = '{"agencyName":"서울\\ud800😀시","version":"1.0","entries":[{"term":"귀하","rationale":"공식\\udc00서식","agencyName":"서울\\ud800😀시","approver":"김검토","approvedDate":"2026-01-01","reviewDate":"2027-12-31"}]}';
const raw = text => 'data:' + JSON.stringify({ type: 'chunk', text }) + '\ndata:{"type":"done"}\n';
const GENERATOR_RAW = 'data:null\n\ndata:bad\n\ndata:{"type":"chunk","text":"# 서울😀시\\n\\n귀하의 신청입니다.\\n다시 시도해 주세요."}\n\ndata:{"type":"done"}\n';
const results = [], differences = [];
const filter = process.argv[2] || '';
const clock = '(function(){const D=Date;class FixedDate extends D{constructor(...a){super(...(a.length?a:[1796515200000]));}static now(){return 1796515200000;}}window.Date=FixedDate;})();';

function diff(a, b, path = '') {
  if (Object.is(a, b)) return [];
  if (a === null || b === null || typeof a !== 'object' || typeof b !== 'object') {
    let firstUtf16Difference;
    if (typeof a === 'string' && typeof b === 'string') {
      firstUtf16Difference = 0;
      while (firstUtf16Difference < Math.min(a.length, b.length) && a.charCodeAt(firstUtf16Difference) === b.charCodeAt(firstUtf16Difference)) firstUtf16Difference++;
    }
    return [{ path, original: a, rust: b, firstUtf16Difference }];
  }
  return [...new Set([...Object.keys(a), ...Object.keys(b)])].flatMap(key => diff(a[key], b[key], path + '/' + key));
}

async function pageFor(variant, kind, options) {
  const context = await browser.newContext({
    viewport: { width: 1280, height: 900 }, colorScheme: 'light', locale: 'ko-KR', timezoneId: 'Asia/Seoul',
    extraHTTPHeaders: { 'x-product-final-variant': variant },
  });
  const observations = { requests: [], responses: [], consumed: [], blocked: [], console: [], pageErrors: [], valuesReadBack: [], initializer: null };
  const responseWork = [];
  await context.addInitScript({ content: clock + '\n' + 'window.__productFinalNativeFetch=window.fetch.bind(window);\n' + host });
  if (options.theme) await context.addInitScript(theme => localStorage.setItem('krds-theme', theme), options.theme);
  await context.route('**/*', async route => {
    const request = route.request(), url = request.url();
    if (url.startsWith(origin + '/') || url.startsWith('file:') || url.startsWith('blob:') || url.startsWith('data:')) return route.continue();
    if (variant === 'original' && url === 'https://cdn.jsdelivr.net/npm/markdown-it@14.1.0/dist/markdown-it.min.js') {
      return route.fulfill({ status: 200, contentType: 'text/javascript', headers: { 'access-control-allow-origin': '*' }, body: source.markdown });
    }
    if (variant === 'original' && url === 'https://cdn.jsdelivr.net/npm/dompurify@3.1.6/dist/purify.min.js') {
      return route.fulfill({ status: 200, contentType: 'text/javascript', headers: { 'access-control-allow-origin': '*' }, body: source.purify });
    }
    observations.blocked.push({ url, type: request.resourceType(), method: request.method() });
    return route.abort('blockedbyclient');
  });
  const page = await context.newPage();
  page.on('request', request => observations.requests.push({ url: request.url(), type: request.resourceType(), method: request.method() }));
  page.on('response', response => {
    if (['script', 'document', 'stylesheet'].includes(response.request().resourceType()) || /\.wasm(?:$|\?)/.test(response.url())) {
      observations.responses.push({ url: response.url(), status: response.status(), mime: response.headers()['content-type'] });
      responseWork.push(response.body().then(bytes => observations.consumed.push({ url: response.url(), type: response.request().resourceType(), bytes: bytes.length, sha256: sha(bytes) })));
    }
  });
  page.on('console', message => { if (['warning', 'error'].includes(message.type())) observations.console.push({ type: message.type(), text: message.text() }); });
  page.on('pageerror', error => observations.pageErrors.push(String(error)));
  const path = kind === 'generator' ? '/generator/' : kind === 'lint' ? '/lint.html' : '/offline/';
  let url = origin + path + (options.search || '');
  if (options.file) url = pathToFileURL(variant === 'original' ? join(root, 'offline-app/index.html') : packageRoot ? join(packageRoot, 'offline/index.html') : join(root, 'rust/web-product/offline-dist/index.html')).href;
  await page.goto(url, { waitUntil: 'load', timeout: 20000 });
  await page.waitForTimeout(100);
  observations.initializer = await page.evaluate(() => ({
    href: location.href, scripts: [...document.scripts].map(s => ({ src: s.src, type: s.type })),
    legacy: { linter: typeof window.KRDSLint, markdown: typeof window.markdownit, sanitizer: typeof window.DOMPurify },
    csp: document.querySelector('meta[http-equiv="Content-Security-Policy"]')?.content || null,
    resources: performance.getEntriesByType('resource').map(r => ({ url: r.name, type: r.initiatorType })),
    theme: document.documentElement.getAttribute('data-theme'),
  }));
  const steps = [];
  const api = {
    page, observations, steps,
    async put(id, value, event = '') {
      const actual = await page.evaluate(({ id, value, event }) => {
        const node = document.getElementById(id); if (!node) throw new Error('Missing real product field: ' + id);
        node.value = value;
        if (event) node.dispatchEvent(new Event(event, { bubbles: true }));
        return node.value;
      }, { id, value, event });
      observations.valuesReadBack.push({ id, configured: value, actual });
      assert.equal(actual, value, 'Configured form value did not read back: ' + id);
    },
    async click(id) { await page.evaluate(id => { const node = document.getElementById(id); if (!node) throw new Error('Missing real product control: ' + id); node.click(); }, id); },
    async selectorClick(selector) { await page.evaluate(selector => { const node = document.querySelector(selector); if (!node) throw new Error('Missing real selector: ' + selector); node.click(); }, selector); },
    async submit() { await page.evaluate(() => document.getElementById('generator-form').dispatchEvent(new Event('submit', { bubbles: true, cancelable: true }))); },
    async flags(spec) { await page.evaluate(spec => window.__productFinalHost.setMockFlags(spec), spec); },
    async queue(spec) { await page.evaluate(spec => window.__productFinalHost.queueResponse(spec), spec); },
    async pause(ms = 100) { await page.waitForTimeout(ms); },
    async imported(id, text, size = -1) {
      await page.evaluate(({ id, text, size }) => window.__productFinalHost.fileInput('#' + id, text, size), { id, text, size });
    },
    async checkpoint(label, fields = {}, extra = null) {
      const value = await page.evaluate(fields => {
        const result = {};
        for (const [id, props] of Object.entries(fields)) {
          const node = document.getElementById(id);
          result[id] = node ? Object.fromEntries(props.map(prop => [prop, prop.startsWith('@') ? node.getAttribute(prop.slice(1)) : prop === 'display' ? node.style.display : prop === 'focus' ? document.activeElement === node : node[prop]])) : null;
        }
        result.sinks = JSON.parse(window.__productFinalHost.stateJson());
        return result;
      }, fields);
      if (extra) value.extra = await page.evaluate(extra);
      steps.push({ label, value }); return value;
    },
    async generatorSetup(mode = null, agency = '서울😀시', sample = '귀하의 신청이 반려되었습니다.') {
      await api.put('agency-name', agency, 'input'); await api.put('agency-type', '지방자치단체', 'change');
      await api.put('sample-1', sample, 'input');
      if (mode) await api.put('generator-mode', mode, 'change');
      await api.checkpoint('configured-generator', { 'agency-name': ['value'], 'agency-type': ['value'], 'sample-1': ['value'], 'sample-2': ['value'], 'sample-3': ['value'], 'generator-mode': ['value'], 'submit-btn': ['disabled'] });
    },
    async lintSetup(text = SOURCE) { await api.put('inputText', text, 'input'); await api.click('lintBtn'); },
  };
  return { api, context, responseWork };
}

const genFields = {
  'output-content': ['innerHTML'], 'output-title': ['textContent'], 'quality-gates': ['innerHTML'],
  'quality-issues-list': ['innerHTML'], 'quality-score': ['textContent'], 'stream-output': ['@aria-busy'],
  'generating-error': ['textContent', 'className'], 'fallback-area': ['display'],
  'copy-md-btn': ['textContent'], 'screen-input': ['className'], 'screen-generating': ['className'], 'screen-output': ['className'],
};
const lintFields = {
  'highlightedText': ['innerHTML'], 'issuesList': ['innerHTML'], 'improvedText': ['textContent'],
  'issuesTitle': ['textContent'], 'scoreSection': ['innerHTML'], 'rulepackStatus': ['innerHTML'],
  'shareLinkBtn': ['disabled', 'title'], 'copyBtn': ['textContent'], 'charCount': ['textContent'],
};
const aiFields = { 'aiSuggestBtn': ['disabled'], 'aiSuggestText': ['textContent'], 'aiSuggestCard': ['display'], 'copyAiSuggestBtn': ['disabled'], 'toast': ['textContent'] };
const offlineFields = { 'result-panel': ['innerHTML', 'textContent'], 'rulepack-status': ['innerHTML'], 'input-text': ['value'] };

async function run(name, kind, exercise, options = {}) {
  if (filter && !name.includes(filter)) return;
  const record = { name, kind, options, original: null, rust: null };
  for (const variant of ['original', 'rust']) {
    let context;
    try {
      const opened = await pageFor(variant, kind, options); context = opened.context;
      const api = opened.api;
      try { await exercise(api); } catch (error) { api.observations.failure = String(error.stack || error); }
      const consumed = await Promise.allSettled(opened.responseWork);
      for (const result of consumed) if (result.status === 'rejected') api.observations.console.push({ type: 'artifact-hash-error', text: String(result.reason) });
      record[variant] = { steps: api.steps, observations: api.observations };
    } catch (error) { record[variant] = { steps: [], observations: { failure: String(error.stack || error) } }; }
    finally { if (context) await context.close(); }
  }
  record.differences = diff(record.original.steps, record.rust.steps);
  record.failures = ['original', 'rust'].filter(x => record[x].observations.failure).map(x => ({ variant: x, error: record[x].observations.failure }));
  const unexpectedRustScripts = (record.rust.observations.requests || []).filter(r => /(?:\/app\.js|\/lint-ui\.js|krds-lint\.js|jargon-dictionary\.js|rulepack-validator\.js|theme-toggle\.js|markdown-it|purify)/.test(r.url));
  record.unexpectedRustScripts = unexpectedRustScripts;
  record.passed = record.differences.length === 0 && record.failures.length === 0 && unexpectedRustScripts.length === 0;
  results.push({ name, kind, passed: record.passed, checkpoints: record.original.steps.length, rustCheckpoints: record.rust.steps.length, differences: record.differences.length, failures: record.failures, unexpectedRustScripts });
  if (!record.passed) differences.push({ name, differences: record.differences, failures: record.failures });
  await writeFile(join(evidence, name + '.json'), JSON.stringify(record, null, 2) + '\n');
  console.log(JSON.stringify(results.at(-1)));
}

try {
  for (const mode of ['guide-draft', 'rewrite', 'message-pack', 'tone-adjust', 'derivative-guide']) {
    await run('generator-mode-' + mode, 'generator', async a => {
      await a.generatorSetup(mode);
      await a.put('screen-type', '에러/경고', 'change'); await a.put('task-brief', '신청 접수 실패😀 안내', 'input');
      await a.queue({ raw: GENERATOR_RAW, byteChunkSize: 1, delay: 20 }); await a.submit();
      const busy = await a.checkpoint('busy', { 'stream-output': ['@aria-busy'], 'screen-generating': ['className'] });
      assert.equal(busy['stream-output']['@aria-busy'], 'true');
      await a.pause(160); const result = await a.checkpoint('rendered', genFields);
      assert.equal(result['stream-output']['@aria-busy'], 'false');
      assert.equal(result.sinks.requests[0].body.mode, mode);
      assert.equal(result.sinks.requests[0].body.agencyName, '서울😀시');
      await a.click('copy-md-btn'); await a.pause(25); await a.checkpoint('copied', genFields);
      await a.click('download-btn'); await a.pause(40); const downloaded = await a.checkpoint('downloaded', { 'download-error': ['textContent', 'className'] });
      assert.equal(downloaded.sinks.downloads.length, 1);
      assert.ok(!downloaded.sinks.downloads[0].text.includes('<script'));
      await a.flags({ downloadFailure: true }); await a.click('download-btn');
      const error = await a.checkpoint('download-error', { 'download-error': ['textContent', 'className'] });
      assert.equal(error['download-error'].textContent, 'HTML 다운로드에 실패했습니다. 다시 시도해 주세요.');
    });
    await run('generator-fallback-' + mode, 'generator', async a => {
      await a.generatorSetup(mode); await a.click('fallback-btn'); await a.pause(80); await a.checkpoint('fallback', genFields);
    });
  }
  for (const [id, search, mode] of [
    ['template', '?' + new URLSearchParams({ template: 'error-message', agency: '울산😀시', 'agency-type': '지방자치단체', 'screen-type': '에러/경고' }), 'message-pack'],
    ['explicit', '?mode=rewrite&template=error-message', 'rewrite'],
    ['unknown-template', '?template=unknown', 'guide-draft'],
    ['unknown-mode', '?mode=unknown&template=error-message', 'guide-draft'],
  ]) await run('generator-query-' + id, 'generator', async a => {
    const value = await a.checkpoint('prefill', { 'generator-mode': ['value'], 'agency-name': ['value'], 'agency-type': ['value'], 'screen-type': ['value'] });
    assert.equal(value['generator-mode'].value, mode);
    if (id === 'template') { assert.equal(value['agency-name'].value, '울산😀시'); assert.equal(value['screen-type'].value, '에러/경고'); }
  }, { search });

  await run('generator-validation', 'generator', async a => {
    await a.generatorSetup(); await a.put('agency-name', '😀'.repeat(26), 'input'); await a.submit();
    const long = await a.checkpoint('52-UTF16-units', { 'agency-name': ['className', 'focus'], 'submit-btn': ['disabled'] });
    assert.ok(long['agency-name'].className.includes('has-error')); assert.equal(long.sinks.requests.length, 0);
    await a.put('agency-name', '서울😀시', 'input'); await a.put('sample-1', '', 'input'); await a.submit();
    const empty = await a.checkpoint('empty-sample', { 'sample-1': ['className', 'focus'], 'agency-name': ['className'] });
    assert.ok(empty['sample-1'].className.includes('has-error'));
    await a.put('sample-1', '새 문구', 'input'); await a.put('agency-type', '', 'change'); await a.submit();
    await a.checkpoint('empty-agency-type', { 'agency-type': ['className', 'focus'], 'form-alert': ['textContent'] });
  });

  const errors = [
    ['429', { raw: '', status: 429 }, '요청이 너무 많습니다. 1시간 후 다시 시도해 주세요.'],
    ['400-json', { raw: '{"error":"기관😀 오류"}', status: 400 }, '기관😀 오류'],
    ['400-text', { raw: 'bad', status: 400 }, '입력값을 확인해 주세요.'],
    ['500', { raw: 'not json', status: 500 }, '서버 오류가 발생했습니다. (500)'],
    ['sse-error', { raw: 'data:{"type":"error"}\n' }, '가이드라인 생성 중 오류가 발생했습니다.'],
    ['sse-error-korean', { raw: 'data:{"type":"error","message":"기관😀 오류"}\n' }, '기관😀 오류'],
    ['empty', { raw: '' }, '응답을 끝까지 받지 못했습니다. 다시 시도하거나 기본 양식을 사용해 주세요.'],
    ['malformed', { raw: 'data:null\ndata:bad\ndata:[DONE]\n' }, '응답을 끝까지 받지 못했습니다. 다시 시도하거나 기본 양식을 사용해 주세요.'],
    ['no-body', { noBody: true }, '응답 스트림을 읽을 수 없습니다. 다시 시도해 주세요.'],
    ['no-reader', { noReader: true }, '응답 스트림을 읽을 수 없습니다. 다시 시도해 주세요.'],
    ['read-error', { raw: 'data:{"type":"chunk","text":"부분😀"}\n', readError: 'stream denied' }, '연결이 끊겼습니다. 다시 시도하거나 기본 양식을 사용해 주세요.'],
    ['network', { error: 'network denied' }, '네트워크 오류가 발생했습니다. 인터넷 연결을 확인하고 다시 시도해 주세요.'],
  ];
  for (const [id, spec, message] of errors) await run('generator-error-' + id, 'generator', async a => {
    await a.generatorSetup(); await a.queue(spec); await a.submit(); await a.pause(90);
    const value = await a.checkpoint('error', genFields);
    assert.equal(value['generating-error'].textContent, message); assert.equal(value['stream-output']['@aria-busy'], 'false');
    assert.equal(value['fallback-area'].display, 'block');
    await a.click('cancel-btn'); await a.queue({ raw: raw('다시😀 성공') }); await a.submit(); await a.pause(90);
    await a.checkpoint('retry-success', genFields);
  });

  await run('generator-cancel-stale', 'generator', async a => {
    await a.generatorSetup(); await a.queue({ raw: raw('오래된 결과'), delay: 65, ignoreAbort: true }); await a.submit();
    await a.pause(10); await a.click('cancel-btn'); await a.checkpoint('cancelled', { 'stream-output': ['@aria-busy'], 'screen-input': ['className'] });
    await a.queue({ raw: 'data:{"type":"chunk","text":"최신😀 결과"}\n', delay: 5 }); await a.submit(); await a.pause(150);
    const latest = await a.checkpoint('latest-only', genFields);
    assert.ok(latest['output-content'].innerHTML.includes('최신😀 결과')); assert.ok(!latest['output-content'].innerHTML.includes('오래된'));
    await a.click('restart-btn'); await a.page.locator('#agency-name').focus(); await a.pause(80);
    await a.checkpoint('restart-focus', { 'agency-name': ['focus'], 'screen-output': ['className'] });
  });

  await run('generator-menu-keyboard', 'generator', async a => {
    await a.generatorSetup(); await a.queue({ raw: GENERATOR_RAW }); await a.submit(); await a.pause(120);
    const menu = async label => a.checkpoint(label, { 'dl-menu': ['className'], 'dl-chevron': ['@aria-expanded'] }, () => ({ focus: document.activeElement.id, format: document.activeElement.getAttribute('data-format') }));
    await a.click('dl-chevron'); await menu('opened-html');
    await a.page.keyboard.press('ArrowUp'); await menu('up-wrap-docx'); await a.page.keyboard.press('ArrowDown'); await menu('down-html');
    await a.page.keyboard.press('ArrowDown'); await menu('down-hwp'); await a.page.keyboard.press('Shift+Tab'); await menu('shift-tab-chevron');
    await a.click('dl-chevron'); await a.page.keyboard.press('Tab'); await menu('tab-restart');
    await a.click('dl-chevron'); await a.page.keyboard.press('Escape'); await menu('escape-chevron');
    for (const format of ['hwp', 'docx']) {
      await a.click('dl-chevron'); await a.selectorClick('#dl-menu [data-format="' + format + '"]');
      await a.checkpoint('conversion-' + format, { 'download-error': ['textContent', 'className'], 'dl-menu': ['className'] });
    }
    await a.click('dl-chevron'); await a.click('output-title'); await menu('outside-close');
  });

  for (const theme of ['dark', 'light']) await run('generator-theme-' + theme, 'generator', async a => {
    const themeState = () => ({ theme: document.documentElement.getAttribute('data-theme'), stored: localStorage.getItem('krds-theme'), sun: document.querySelector('.gen-icon-sun').style.display, moon: document.querySelector('.gen-icon-moon').style.display });
    await a.checkpoint('initial-theme', { 'genThemeToggle': ['@aria-label'] }, themeState); await a.click('genThemeToggle');
    await a.checkpoint('toggled-theme', { 'genThemeToggle': ['@aria-label'] }, themeState);
  }, { theme });

  for (const kind of ['generator', 'lint']) for (const [name, flag] of [
    ['reject-async', { asyncCopyFailure: true }], ['unavailable', { clipboardAvailable: false }], ['fail-both', { copyFailures: true }],
  ]) await run(kind + '-clipboard-' + name, kind, async a => {
    if (kind === 'generator') { await a.generatorSetup(); await a.queue({ raw: GENERATOR_RAW, byteChunkSize: 1 }); await a.submit(); await a.pause(120); }
    else await a.lintSetup('😀귀하의 신청이 반려되었습니다.');
    await a.flags(flag); await a.click(kind === 'generator' ? 'copy-md-btn' : 'copyBtn'); await a.pause(35);
    const value = await a.checkpoint('copy-result', kind === 'generator' ? { 'copy-md-btn': ['textContent'] } : { 'copyBtn': ['textContent'], 'toast': ['textContent'] });
    assert.equal(value.sinks.temporaryTextareas, 0);
  });

  const markdown = [
    '# 서울😀시\n\n안녕하세요.\n다시 시도해 주세요.', '**강조**와 *설명* ~~삭제~~ [링크](https://example.test/)',
    '<script>alert(\'한글😀\')</script>\n\n<img src=x onerror=alert(1)>', '![대체 텍스트](https://example.test/x.png)',
    '| 문구 | 안내 |\n| :--- | ---: |\n| 귀하 | 사용자😀 |', '> 인용\n> 다음 줄\n\n---\n\n3. 신청\n4. 완료',
    '\u0060\u0060\u0060rust\nlet x = "<귀하😀>";\n\u0060\u0060\u0060', '&copy; &amp; &lt; &quot; &#39; &#x1f600;',
    'https://example.test/\n<a href=\'javascript:alert(1)\'>클릭</a>', '[위험](javascript:alert(1)) ![위험](javascript:alert(1))',
    'a  \nb\n\n<div>문구</div>\n', '😀_한글_\\\n끝', '| a | b |\n| --- | --- |\n| <b>안내</b> | \\| 문자 |',
    '    <b>코드😀</b>\n\n&nbsp;\u00a0\ufeff\n', '## [제목](mailto:test@example.test)\n\n<https://example.test/>', '',
    '\ud800', '**\udc00문구**', '\u0060\udfff귀하\u0060', '# \ue000\ud800😀시\n\n- \udc00', '[\ud800문구](https://example.test/)',
  ];
  for (let i = 0; i < markdown.length; i++) await run('generator-markdown-' + String(i).padStart(2, '0'), 'generator', async a => {
    await a.generatorSetup(); await a.queue({ raw: raw(markdown[i]), byteChunkSize: 1 }); await a.submit(); await a.pause(120);
    await a.checkpoint('markdown-through-real-output', genFields);
  });

  await run('generator-lone-surrogates', 'generator', async a => {
    await a.generatorSetup(null, '서울\ud800😀시', LONE);
    await a.queue({ raw: 'data:{"type":"chunk","text":"# 서울\\ud800😀시\\n\\n\\udc00귀하의 신청입니다.\\n다시 시도해 주세요."}\ndata:{"type":"done"}\n', byteChunkSize: 1 });
    await a.submit(); await a.pause(140); await a.click('copy-md-btn'); await a.pause(30); await a.checkpoint('lone-output-request-copy', genFields);
  });

  await run('lint-severity-options', 'lint', async a => {
    await a.lintSetup(FILTER_SOURCE);
    for (const type of ['all', 'error', 'warning', 'info']) {
      await a.selectorClick('.filter-tab[data-filter="' + type + '"]');
      await a.checkpoint('filter-' + type, lintFields, () => [...document.querySelectorAll('.filter-tab')].map(t => ({ filter: t.dataset.filter, pressed: t.getAttribute('aria-pressed') })));
    }
    await a.page.locator('.opt-chip[data-opt="checkAdminJargon"]').focus(); await a.page.keyboard.press('Space');
    await a.checkpoint('space-disable-jargon', lintFields, () => document.querySelector('.opt-chip[data-opt="checkAdminJargon"]').getAttribute('aria-checked'));
    await a.click('lintBtn'); await a.checkpoint('without-jargon', lintFields);
    await a.page.keyboard.press('Enter'); await a.click('lintBtn'); await a.checkpoint('enter-enable-jargon', lintFields);
    await a.selectorClick('.opt-chip[data-opt="checkPatterns"]'); await a.click('lintBtn'); await a.checkpoint('without-patterns', lintFields);
  });

  await run('lint-rulepack-history-export-consent', 'lint', async a => {
    await a.put('inputText', SOURCE, 'input'); await a.checkpoint('dirty-input', lintFields); await a.click('lintBtn'); await a.checkpoint('linted', lintFields);
    await a.click('copyBtn'); await a.pause(30); const copied = await a.checkpoint('copied', { 'copyBtn': ['textContent'], 'toast': ['textContent'] });
    assert.ok(copied.sinks.copies[0].includes('[1:3]'));
    await a.click('downloadBtn'); await a.pause(40); const csv = await a.checkpoint('csv-export', { 'toast': ['textContent'] });
    assert.equal(csv.sinks.downloads[0].filename, 'krds-lint-result.csv'); assert.deepEqual(csv.sinks.downloads[0].firstBytes, [239, 187, 191]); assert.equal(csv.sinks.revoked.length, 1);
    await a.flags({ confirmAnswer: false }); await a.click('shareLinkBtn'); await a.pause(25); await a.checkpoint('share-consent-denied', { 'toast': ['textContent'] });
    await a.flags({}); await a.click('shareLinkBtn'); await a.pause(25); const shared = await a.checkpoint('share-consent-allowed', { 'toast': ['textContent'] });
    assert.equal(new URL(shared.sinks.copies.at(-1)).searchParams.get('t'), SOURCE);
    await a.put('rulepackInput', RULEPACK); await a.click('rulepackApplyBtn'); await a.checkpoint('valid-rulepack', lintFields);
    await a.put('rulepackInput', '{invalid😀}'); await a.click('rulepackApplyBtn'); await a.checkpoint('invalid-retains-prior', lintFields);
    await a.imported('rulepackFile', RULEPACK); await a.pause(50); await a.checkpoint('file-import', { 'rulepackInput': ['value'], 'rulepackStatus': ['innerHTML'] });
    await a.imported('rulepackFile', RULEPACK, 102401); const oversize = await a.checkpoint('100KB-boundary', { 'rulepackStatus': ['innerHTML'] }); assert.equal(oversize.sinks.fileReads, 1);
    await a.put('inputText', '변경😀', 'input'); await a.checkpoint('dirty-invalidates-analysis', lintFields);
    await a.selectorClick('#historyList [data-idx]'); await a.checkpoint('history-restores-full', { 'inputText': ['value'] });
    await a.click('clearHistoryBtn'); await a.checkpoint('history-cleared', {}, () => localStorage.getItem('krds-lint-history'));
    await a.put('inputText', '가'.repeat(79) + '😀귀하', 'input'); await a.click('lintBtn');
    const history = await a.checkpoint('history-80-unit-split', {}, () => JSON.parse(localStorage.getItem('krds-lint-history')));
    assert.equal(history.extra[0].text.length, 80); assert.equal(history.extra[0].text.charCodeAt(79), 0xd83d);
  });

  for (const size of [499, 500, 501]) await run('lint-share-utf16-' + size, 'lint', async a => {
    const text = '😀'.repeat(249) + '가'.repeat(size - 498), input = ' \ufeff' + text + '\u00a0\n';
    await a.lintSetup(input); await a.click('shareLinkBtn'); await a.pause(30);
    const value = await a.checkpoint('share-boundary', { 'charCount': ['textContent'], 'shareLinkBtn': ['disabled', 'title'], 'toast': ['textContent'] });
    assert.equal(value['charCount'].textContent, String(input.length)); assert.equal(value['shareLinkBtn'].disabled, size > 500);
    if (size <= 500) { assert.equal(new URL(value.sinks.copies[0]).searchParams.get('t'), text); await a.click('shareLinkBtn'); await a.pause(30); await a.checkpoint('consent-reused', { 'toast': ['textContent'] }); }
    else { await a.page.evaluate(() => document.getElementById('shareLinkBtn').dispatchEvent(new Event('click', { bubbles: true }))); await a.checkpoint('disabled-handler-boundary', { 'toast': ['textContent'] }); }
  });

  await run('lint-lone-surrogates-rulepack', 'lint', async a => {
    await a.lintSetup(LONE); await a.click('copyImprovedBtn'); await a.pause(30);
    const value = await a.checkpoint('lone-text-history-copy', lintFields, () => JSON.parse(localStorage.getItem('krds-lint-history')));
    assert.equal(value.extra[0].fullText, LONE); assert.equal(value.sinks.copies.at(-1).charCodeAt(0), 0xd800); assert.equal(value.sinks.copies.at(-1).at(-1).charCodeAt(0), 0xdc00);
    await a.put('rulepackInput', LONE_PACK); await a.click('rulepackApplyBtn'); await a.checkpoint('lone-rulepack', lintFields);
  });

  await run('lint-ai-consent-success-errors-timeout', 'lint', async a => {
    await a.lintSetup(); await a.flags({ confirmAnswer: false }); await a.click('aiSuggestBtn'); await a.pause(25);
    const denied = await a.checkpoint('ai-consent-denied', aiFields); assert.equal(denied.sinks.requests.length, 0);
    await a.flags({}); await a.queue({ raw: 'data:null\ndata:bad\ndata:{"type":"chunk","text":"새 안내😀"}\ndata:{"type":"done"}\n', byteChunkSize: 1, delay: 15 }); await a.click('aiSuggestBtn');
    await a.checkpoint('ai-loading', aiFields); await a.pause(120); const done = await a.checkpoint('ai-done', aiFields);
    assert.equal(done['aiSuggestText'].textContent, '새 안내😀'); assert.equal(done.sinks.requests[0].body.mode, 'rewrite');
    assert.ok(done.sinks.requests[0].body.samples.length <= 3); assert.ok(!done.sinks.requests[0].body.samples.includes(SOURCE));
    await a.click('copyAiSuggestBtn'); await a.pause(25); await a.checkpoint('ai-copy', aiFields);
    for (const [status, message] of [[429, 'AI 제안 한도를 초과했습니다. 1시간 후 다시 시도해 주세요.'], [503, 'AI 서비스 연결에 실패했습니다. (오류 코드: 503)']]) {
      await a.queue({ raw: '', status }); await a.click('aiSuggestBtn'); await a.pause(65); const value = await a.checkpoint('ai-http-' + status, aiFields); assert.equal(value['aiSuggestText'].textContent, message);
    }
    await a.flags({ fastTimeout: true }); await a.queue({ raw: '', delay: 90 }); await a.click('aiSuggestBtn'); await a.pause(65);
    const timeout = await a.checkpoint('ai-timeout-abort', aiFields); assert.equal(timeout['aiSuggestText'].textContent, 'AI 서비스 응답이 지연되고 있습니다. 잠시 후 다시 시도해 주세요.'); assert.equal(timeout.sinks.requests.at(-1).aborted, true);
    await a.flags({}); await a.queue({ error: 'offline network' }); await a.click('aiSuggestBtn'); await a.pause(65);
    const network = await a.checkpoint('ai-network', aiFields); assert.equal(network['aiSuggestText'].textContent, 'AI 서비스에 연결할 수 없습니다. 잠시 후 다시 시도해 주세요.');
  });

  for (const [id, spec] of [
    ['sse-error', { raw: 'data:{"type":"error","message":"무시😀"}\n' }],
    ['empty', { raw: '' }], ['no-body', { noBody: true }], ['read-error', { raw: raw('부분😀'), readError: 'stream denied' }],
    ['offline', { error: 'offline network' }],
  ]) await run('lint-ai-boundary-' + id, 'lint', async a => {
    await a.lintSetup(); if (id === 'offline') await a.page.evaluate(() => Object.defineProperty(navigator, 'onLine', { configurable: true, value: false }));
    await a.queue(spec); await a.click('aiSuggestBtn'); await a.pause(90); await a.checkpoint('ai-boundary-result', aiFields);
  });

  await run('lint-ai-clear-stale-focus', 'lint', async a => {
    await a.lintSetup(); await a.page.locator('#aiSuggestBtn').focus(); await a.queue({ raw: raw('늦은😀 결과'), delay: 60 }); await a.click('aiSuggestBtn');
    await a.pause(10); await a.click('clearBtn');
    await a.page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => setTimeout(resolve, 0))));
    await a.checkpoint('clear-during-ai', { ...aiFields, 'inputText': ['value'] }, () => document.activeElement.id);
    await a.pause(120); await a.checkpoint('late-ai-after-clear', { ...aiFields, 'inputText': ['value'] }, () => document.activeElement.id);
  });

  await run('lint-theme-empty-sample-cli-focus', 'lint', async a => {
    await a.click('lintBtn'); await a.checkpoint('empty-focus', { 'inputText': ['focus'], 'charCount': ['textContent'] });
    await a.click('themeToggle'); await a.checkpoint('theme', { 'themeToggle': ['@aria-label'] }, () => ({ stored: localStorage.getItem('krds-theme'), theme: document.documentElement.getAttribute('data-theme') }));
    await a.click('sampleBtn'); await a.click('lintBtn'); await a.checkpoint('sample-lint', lintFields);
    await a.click('copyCliBtn'); await a.pause(30); await a.checkpoint('cli-copy', { 'toast': ['textContent'] });
    await a.click('cliBannerClose'); await a.checkpoint('cli-banner-close', { 'cliBanner': ['display'] });
    await a.click('clearBtn'); await a.checkpoint('clear', lintFields);
  });

  for (const file of [false, true]) for (const lone of [false, true]) await run('offline-' + (file ? 'file' : 'http') + (lone ? '-lone' : '-korean'), 'offline', async a => {
    await a.click('lint-btn'); const empty = await a.checkpoint('empty', offlineFields); assert.equal(empty['result-panel'].textContent, '검사할 문구를 입력하세요.');
    await a.put('input-text', lone ? LONE : '😀귀하의 신청이 반려되었습니다.'); await a.click('lint-btn'); await a.checkpoint('linted', offlineFields);
    await a.put('rulepack-input', lone ? LONE_PACK : RULEPACK); await a.click('rulepack-apply-btn'); await a.checkpoint('valid-rulepack', offlineFields);
    await a.put('rulepack-input', 'not json😀'); await a.click('rulepack-apply-btn'); await a.checkpoint('invalid-retains-prior', offlineFields);
    await a.imported('rulepack-file', RULEPACK); await a.pause(50); await a.checkpoint('file-import', { 'rulepack-input': ['value'], 'rulepack-status': ['innerHTML'] });
    await a.imported('rulepack-file', RULEPACK, 102401); await a.checkpoint('file-100KB', { 'rulepack-status': ['innerHTML'] });
    await a.flags({ fileReadFailure: true }); await a.put('rulepack-input', '현재 입력😀'); await a.imported('rulepack-file', RULEPACK); await a.pause(25); await a.checkpoint('file-read-failure', { 'rulepack-input': ['value'], 'rulepack-status': ['innerHTML'] });
    await a.click('clear-btn'); const clear = await a.checkpoint('clear-focus-no-network', { ...offlineFields, 'input-text': ['value', 'focus'] });
    assert.equal(clear['input-text'].value, ''); assert.equal(clear['input-text'].focus, true); assert.equal(clear.sinks.requests.length, 0);
  }, { file });

  // These checks use actual native HTTP chunk framing and browser TextDecoder,
  // instead of a mocked Response. The API transport alone is redirected to a
  // local GET sink; product initialization and event handlers remain intact.
  for (const [name, kind, text, size, done] of [
    ['generator-native-sse-onebyte', 'generator', '# 서울\ud800😀시\n\n\udc00귀하의 신청입니다.', 1, true],
    ['generator-native-sse-final-buffer', 'generator', '최종😀 한 줄', 13, false],
    ['lint-native-sse-onebyte', 'lint', '새 안내\ud800😀\udc00', 1, true],
  ]) {
    if (filter && !name.includes(filter)) continue;
    const responseRoot = join(owner, 'inputs/responses', name);
    await mkdir(responseRoot, { recursive: true });
    const body = done ? raw(text) : 'data:' + JSON.stringify({ type: 'chunk', text });
    await writeFile(join(responseRoot, 'response.sse'), body); await writeFile(join(responseRoot, 'chunk-size.txt'), String(size));
    await run(name, kind, async a => {
      if (kind === 'generator') await a.generatorSetup(null, '서울\ud800😀시', LONE); else await a.lintSetup();
      await a.page.evaluate(({ url }) => {
        window.__productFinalLiveRequests = [];
        const prior = window.fetch;
        window.fetch = (urlValue, options) => {
          if (!String(urlValue).endsWith('/api/generate')) return prior(urlValue, options);
          const record = { url: String(urlValue), body: JSON.parse(options.body), aborted: false };
          window.__productFinalLiveRequests.push(record);
          options.signal?.addEventListener('abort', () => { record.aborted = true; }, { once: true });
          return window.__productFinalNativeFetch(url, { signal: options.signal });
        };
      }, { url: origin + '/__fixture/stream/' + name });
      if (kind === 'generator') await a.submit(); else await a.click('aiSuggestBtn');
      await a.pause(40); await a.checkpoint('native-stream-in-progress', kind === 'generator' ? { 'stream-output': ['@aria-busy'] } : { 'aiSuggestBtn': ['disabled'] });
      await a.pause(1000);
      const result = await a.checkpoint('native-stream-finished', kind === 'generator' ? genFields : aiFields, () => window.__productFinalLiveRequests);
      assert.equal(result.extra.length, 1);
      if (kind === 'generator') { assert.equal(result.extra[0].body.agencyName, '서울\ud800😀시'); assert.equal(result.extra[0].body.samples[0], LONE); }
      else assert.equal(result['aiSuggestText'].textContent, text);
    });
  }

  await run('lint-ai-focus-synchronous', 'lint', async a => {
    await a.lintSetup(); await a.queue({ raw: raw('늦은😀 결과'), delay: 400 });
    const immediate = await a.page.evaluate(() => {
      const button = document.getElementById('aiSuggestBtn'); button.focus(); const before = document.activeElement.id;
      button.click(); const afterStart = document.activeElement.id; document.getElementById('clearBtn').click();
      return { before, afterStart, afterClear: document.activeElement.id };
    });
    a.steps.push({ label: 'same-task-focus', value: immediate });
    await a.pause(35); await a.checkpoint('focus-after-frame', { 'inputText': ['value'], ...aiFields }, () => document.activeElement.id);
    await a.pause(450); await a.checkpoint('late-ai-preserved', aiFields);
  });

  await run('lint-ai-focus-physical-clear', 'lint', async a => {
    await a.lintSetup(); await a.queue({ raw: raw('늦은😀 결과'), delay: 400 });
    await a.page.locator('#aiSuggestBtn').click(); await a.pause(10); await a.page.locator('#clearBtn').click();
    const clear = await a.checkpoint('physical-clear-during-ai', { 'inputText': ['value'], 'clearBtn': ['focus'], ...aiFields }, () => document.activeElement.id);
    assert.equal(clear['clearBtn'].focus, true); await a.pause(450); await a.checkpoint('physical-clear-late-ai', aiFields);
  });

  await run('generator-timeout-error-class', 'generator', async a => {
    await a.generatorSetup(); await a.queue({ error: 'timeout' }); await a.submit(); await a.pause(100);
    const value = await a.checkpoint('timeout-reported-as-network-error', genFields);
    assert.equal(value['generating-error'].textContent, '네트워크 오류가 발생했습니다. 인터넷 연결을 확인하고 다시 시도해 주세요.');
  });

  if (!filter || 'generator-native-sse-cancel'.includes(filter)) {
    const name = 'generator-native-sse-cancel', responseRoot = join(owner, 'inputs/responses', name);
    await mkdir(responseRoot, { recursive: true }); await writeFile(join(responseRoot, 'response.sse'), raw('오래된😀 결과'.repeat(40))); await writeFile(join(responseRoot, 'chunk-size.txt'), '1');
    await run(name, 'generator', async a => {
      await a.generatorSetup();
      await a.page.evaluate(url => {
        window.__productFinalLiveRequests = [];
        const prior = window.fetch;
        window.fetch = (requested, options) => {
          if (!String(requested).endsWith('/api/generate')) return prior(requested, options);
          const record = { url: String(requested), body: JSON.parse(options.body), aborted: false };
          window.__productFinalLiveRequests.push(record); options.signal.addEventListener('abort', () => { record.aborted = true; }, { once: true });
          return window.__productFinalNativeFetch(url, { signal: options.signal });
        };
      }, origin + '/__fixture/stream/' + name);
      await a.submit(); await a.pause(30); await a.checkpoint('native-response-pending', { 'stream-output': ['@aria-busy'] });
      await a.click('cancel-btn'); const stopped = await a.checkpoint('native-abort-cancel', { 'stream-output': ['@aria-busy'], 'screen-input': ['className'] }, () => window.__productFinalLiveRequests);
      assert.equal(stopped.extra[0].aborted, true); assert.equal(stopped['stream-output']['@aria-busy'], 'false');
      await a.pause(150); await a.checkpoint('native-cancel-no-late-output', genFields);
    });
  }

  await run('generator-agency-exact-utf16-boundary', 'generator', async a => {
    await a.generatorSetup();
    await a.put('agency-name', '😀'.repeat(25), 'input');
    const allowed = await a.checkpoint('exactly-50-units', { 'agency-name': ['value', 'className'], 'submit-btn': ['disabled'] });
    assert.equal(allowed['agency-name'].value.length, 50); assert.equal(allowed['submit-btn'].disabled, false);
    await a.put('agency-name', '😀'.repeat(25) + '가', 'input'); await a.submit();
    const rejected = await a.checkpoint('exactly-51-units', { 'agency-name': ['value', 'className', 'focus'], 'submit-btn': ['disabled'] });
    assert.equal(rejected['agency-name'].value.length, 51); assert.ok(rejected['agency-name'].className.includes('has-error')); assert.equal(rejected.sinks.requests.length, 0);
  });

  for (const kind of ['lint', 'offline']) await run(kind + '-rulepack-exact-file-boundary', kind, async a => {
    const id = kind === 'lint' ? 'rulepackFile' : 'rulepack-file';
    await a.imported(id, RULEPACK, 102400); await a.pause(60);
    const allowed = await a.checkpoint('exactly-102400-bytes', kind === 'lint' ? { 'rulepackInput': ['value'], 'rulepackStatus': ['innerHTML'] } : { 'rulepack-input': ['value'], 'rulepack-status': ['innerHTML'] });
    assert.equal(allowed.sinks.fileReads, 1);
    await a.imported(id, RULEPACK, 102401);
    const rejected = await a.checkpoint('exactly-102401-bytes', kind === 'lint' ? { 'rulepackStatus': ['innerHTML'] } : { 'rulepack-status': ['innerHTML'] });
    assert.equal(rejected.sinks.fileReads, 1);
  });

  for (const kind of ['lint', 'offline']) await run(kind + '-rulepack-real-byte-boundary', kind, async a => {
    const id = kind === 'lint' ? 'rulepackFile' : 'rulepack-file';
    const bytes = Buffer.byteLength(RULEPACK, 'utf8');
    const permitted = RULEPACK + ' '.repeat(102400 - bytes), oversized = permitted + ' ';
    assert.equal(Buffer.byteLength(permitted, 'utf8'), 102400);
    await a.imported(id, permitted); await a.pause(100);
    const allowed = await a.checkpoint('real-102400-byte-file', kind === 'lint' ? { 'rulepackInput': ['value'], 'rulepackStatus': ['innerHTML'] } : { 'rulepack-input': ['value'], 'rulepack-status': ['innerHTML'] });
    assert.equal(allowed.sinks.fileReads, 1);
    await a.imported(id, oversized);
    const rejected = await a.checkpoint('real-102401-byte-file', kind === 'lint' ? { 'rulepackStatus': ['innerHTML'] } : { 'rulepack-status': ['innerHTML'] });
    assert.equal(rejected.sinks.fileReads, 1);
  });

  for (const kind of ['generator', 'lint']) await run(kind + '-sse-value-coercion', kind, async a => {
    if (kind === 'generator') await a.generatorSetup(); else await a.lintSetup();
    const values = [undefined, null, false, 0, 42, ['😀', '귀하'], { korean: '한글', emoji: '😀' }, { toString: 42 }];
    for (let i = 0; i < values.length; i++) {
      const event = { type: 'chunk' }; if (values[i] !== undefined) event.text = values[i];
      await a.queue({ raw: 'data:' + JSON.stringify(event) + '\ndata:{"type":"done"}\n', byteChunkSize: 1 });
      if (kind === 'generator') await a.submit(); else await a.click('aiSuggestBtn');
      await a.pause(100); await a.checkpoint('json-value-' + i, kind === 'generator' ? genFields : aiFields);
      if (kind === 'generator') await a.click('restart-btn');
    }
    await a.queue({ raw: 'data:{"type":"chunk","text":9007199254740993}\ndata:{"type":"done"}\n' });
    if (kind === 'generator') await a.submit(); else await a.click('aiSuggestBtn');
    await a.pause(100); await a.checkpoint('json-number-rounding', kind === 'generator' ? genFields : aiFields);
  });

  await run('lint-ai-sse-final-buffer', 'lint', async a => {
    await a.lintSetup(); await a.queue({ raw: 'data:{"type":"chunk","text":"마지막😀 줄"}', byteChunkSize: 1 });
    await a.click('aiSuggestBtn'); await a.pause(100); await a.checkpoint('bare-eof-buffer', aiFields);
  });

  for (const kind of ['generator', 'lint']) await run(kind + '-sse-line-coercion-boundaries', kind, async a => {
    if (kind === 'generator') await a.generatorSetup(); else await a.lintSetup();
    for (const [label, failing] of [
      ['own-noncallable-method', { toString: 42 }],
      ['nested-array-error', ['앞😀', ['한글', { toString: null }], '뒤']],
      ['ordinary-nested-object', { nested: { toString: 42 } }],
    ]) {
      const events = [{ type: 'chunk', text: '앞😀|' }, { type: 'chunk', text: failing }, { type: 'chunk', text: '|뒤 한글' }, { type: 'done' }];
      await a.queue({ raw: events.map(event => 'data:' + JSON.stringify(event) + '\n').join(''), byteChunkSize: 1 });
      if (kind === 'generator') await a.submit(); else await a.click('aiSuggestBtn');
      await a.pause(100); const value = await a.checkpoint(label, kind === 'generator' ? genFields : aiFields);
      const expected = label === 'ordinary-nested-object' ? '앞😀|[object Object]|뒤 한글' : '앞😀||뒤 한글';
      if (kind === 'generator') {
        await a.click('copy-md-btn'); await a.pause(20);
        const copied = await a.checkpoint(label + '-copied', { 'copy-md-btn': ['textContent'] });
        assert.equal(copied.sinks.copies.at(-1), expected);
        await a.click('restart-btn');
      } else assert.equal(value['aiSuggestText'].textContent, expected);
    }
  });

  await run('generator-sse-error-message-coercion-boundary', 'generator', async a => {
    await a.generatorSetup();
    const events = [{ type: 'chunk', text: '앞😀|' }, { type: 'error', message: { toString: 42 } }, { type: 'chunk', text: '|뒤 한글' }, { type: 'done' }];
    await a.queue({ raw: events.map(event => 'data:' + JSON.stringify(event) + '\n').join(''), byteChunkSize: 1 });
    await a.submit(); await a.pause(100); await a.checkpoint('error-line-catch-continues-to-done', genFields);
    await a.click('copy-md-btn'); await a.pause(20);
    const copied = await a.checkpoint('error-line-retains-valid-chunks', { 'copy-md-btn': ['textContent'] });
    assert.equal(copied.sinks.copies.at(-1), '앞😀||뒤 한글');
  });

  for (const status of [400, 429, 500]) await run('generator-http-error-coercion-' + status, 'generator', async a => {
    await a.generatorSetup(); await a.queue({ status, raw: JSON.stringify({ error: ['앞😀', { toString: 42 }] }) });
    await a.submit(); await a.pause(100); const value = await a.checkpoint('outer-fetch-catch-' + status, genFields);
    assert.equal(value['generating-error'].textContent, status === 429
      ? '요청이 너무 많습니다. 1시간 후 다시 시도해 주세요.'
      : '네트워크 오류가 발생했습니다. 인터넷 연결을 확인하고 다시 시도해 주세요.');
  });
} finally {
  await browser.close();
  const summary = { schema: 'krds/product-final-browser-pairs@1', origin, driverSha256: sha(await readFile(import.meta.filename)), scenarios: results.length, passingScenarios: results.filter(r => r.passed).length, originalCheckpoints: results.reduce((n,r) => n+r.checkpoints,0), rustCheckpoints: results.reduce((n,r) => n+r.rustCheckpoints,0), results, differences };
  await writeFile(join(evidence, filter ? 'summary-' + filter + '.json' : 'summary.json'), JSON.stringify(summary, null, 2) + '\n');
  console.log(JSON.stringify({ scenarios: summary.scenarios, passingScenarios: summary.passingScenarios, originalCheckpoints: summary.originalCheckpoints, rustCheckpoints: summary.rustCheckpoints }));
}
