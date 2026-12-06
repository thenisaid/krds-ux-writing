// Adapt the existing packaged.mjs verification infrastructure to private profiles/sinks.
// Extension manifests, packages, algorithms and assertions remain unchanged.
import assert from 'node:assert/strict';
import { chromium } from '/Users/7457948/.claude/skills/gstack/node_modules/playwright/index.mjs';
import { createHash } from 'node:crypto';
import { readFile, writeFile, mkdir } from 'node:fs/promises';
import { resolve, join } from 'node:path';

const owner = resolve(import.meta.dirname, '..'), root = resolve(owner, '../../..');
const origin = process.env.PRODUCT_FINAL_FIXTURE_URL || (await readFile(join(owner, 'live/fixture-url.txt'), 'utf8')).trim();
assert.match(origin, /^http:\/\/127\.0\.0\.1:[1-9][0-9]*$/);
const packageRoot = process.env.PRODUCT_FINAL_PACKAGE ? resolve(process.env.PRODUCT_FINAL_PACKAGE) : null;
const runName = process.env.PRODUCT_FINAL_RUN || 'mv3';
assert.match(runName, /^[a-z0-9-]+$/);
const evidence = join(owner, 'evidence', runName); await mkdir(evidence, { recursive: true });
const virtualOrigin = 'http://127.0.0.1:8300';
const sha = value => createHash('sha256').update(value).digest('hex');
const results = {};
const source = '\ud800😀귀하의 신청이 반려되었습니다.\n구비서류를 제출해 주세요.\udc00';

function diff(a, b, path = '') {
  if (Object.is(a,b)) return [];
  if (a === null || b === null || typeof a !== 'object' || typeof b !== 'object') return [{ path, original:a, rust:b }];
  return [...new Set([...Object.keys(a),...Object.keys(b)])].flatMap(k => diff(a[k],b[k],path+'/'+k));
}

for (const variant of ['original','rust']) {
  const extension = variant === 'original' ? join(root, 'krds-extension') : packageRoot ? join(packageRoot, 'extension') : join(root, 'rust/extension/dist');
  const id = [...sha(extension).slice(0,32)].map(d => String.fromCharCode(97+parseInt(d,16))).join('');
  const profile = join(owner, 'profiles', 'mv3-' + variant + '-' + Date.now());
  const record = { extension, id, headed:true, profileKind:'fresh owned profile', requests:[], mapped:[], errors:[], scripts:[], worlds:[], blocked:[], steps:[], checks:[] };
  let context;
  try {
    context = await chromium.launchPersistentContext(profile, {
      headless:false, args:['--disable-extensions-except='+extension,'--load-extension='+extension],
      viewport:{width:1280,height:900}, locale:'ko-KR',colorScheme:'light',timezoneId:'Asia/Seoul',
    });
    await context.route('**/*', async route => {
      const request = route.request(), url = request.url();
      if (url.startsWith(virtualOrigin+'/')) {
        const mapped = origin + url.slice(virtualOrigin.length);
        record.mapped.push({ from:url,to:mapped,method:request.method() });
        const response = await route.fetch({ url:mapped,headers:{...request.headers(),'x-product-final-variant':variant} });
        return route.fulfill({response});
      }
      if (url.startsWith('chrome-extension://'+id+'/') || url.startsWith('data:') || url.startsWith('blob:')) return route.continue();
      record.blocked.push({url,method:request.method()}); return route.abort('blockedbyclient');
    });
    context.on('request', request => record.requests.push({ url:request.url(),method:request.method(),type:request.resourceType() }));
    context.on('page', page => {
      page.on('pageerror', error => record.errors.push({type:'pageerror',text:String(error)}));
      page.on('console', message => {if(['error','warning'].includes(message.type()))record.errors.push({type:message.type(),text:message.text()});});
    });
    const page = await context.newPage();
    const session = await context.newCDPSession(page);
    session.on('Debugger.scriptParsed', e => { if(e.url)record.scripts.push({url:e.url,executionContextId:e.executionContextId}); });
    session.on('Runtime.executionContextCreated', e => record.worlds.push({id:e.context.id,origin:e.context.origin,name:e.context.name,default:e.context.auxData?.isDefault}));
    await session.send('Debugger.enable'); await session.send('Runtime.enable');
    await page.goto(virtualOrigin+'/lint.html',{waitUntil:'load',timeout:20000});
    await page.waitForSelector('.krds-inline-lint-backdrop',{timeout:15000});
    assert.equal(await page.evaluate(() => window.__krdsValueHookInstalled),true);
    assert.equal(await page.locator('.krds-inline-lint-backdrop').count(),1);
    if(variant==='rust')assert.equal(await page.evaluate(() => typeof window.KRDSLint),'undefined');
    record.checks.push('Actual MAIN-world setter hook and isolated packaged content initialize once');
    const checkpoint = async label => {
      record.steps.push({label,value:await page.evaluate(() => {
        const area=document.querySelector('#inputText'),overlay=document.querySelector('.krds-inline-lint-highlights'),pop=document.querySelector('.krds-inline-lint-popover');
        return {value:area.value,highlight:overlay.innerHTML,highlightText:overlay.textContent,status:document.querySelector('.krds-inline-lint-status').className,
          live:[...document.querySelectorAll('.sr-only[aria-live="polite"]')].map(e=>e.textContent),marks:[...overlay.querySelectorAll('mark')].map(e=>({text:e.textContent,role:e.getAttribute('role'),tabIndex:e.getAttribute('tabindex')})),
          popover:{hidden:pop.hidden,role:pop.getAttribute('role'),html:pop.innerHTML},selectionStart:area.selectionStart,selectionEnd:area.selectionEnd};
      })});
    };
    await page.evaluate(source => {const area=document.getElementById('inputText');area.value=source;area.dispatchEvent(new Event('input',{bubbles:true}));},source);
    assert.equal(await page.locator('#inputText').inputValue(),source);
    await page.waitForFunction(source => document.querySelector('.krds-inline-lint-highlights').textContent===source+'\n',source);
    assert.equal(await page.locator('#charCount').textContent(),String(source.length));
    await page.locator('#lintBtn').click(); assert.ok((await page.locator('#issuesList').textContent()).includes('4열'));
    await checkpoint('UTF16-overlay');
    const jargon=page.locator('mark.krds-inline-lint-mark').filter({hasText:'귀하'}).first();await jargon.click();
    assert.equal(await page.locator('.krds-inline-lint-popover').getAttribute('role'),'dialog');assert.equal(await page.locator('.krds-popover-apply').count(),0);
    await checkpoint('multiple-alternatives-no-apply');
    record.checks.push('Korean/emoji/lone-surrogate ranges retain UTF16 column4 and non-applyable alternatives');
    await page.locator('mark.krds-inline-lint-mark').filter({hasText:'구비서류'}).first().click();await page.locator('.krds-popover-apply').click();
    assert.equal(await page.locator('#inputText').inputValue(),source.replace('구비서류','준비할 서류'));await checkpoint('exact-application');
    assert.equal(await page.evaluate(() => document.execCommand('undo')),true);assert.equal(await page.locator('#inputText').inputValue(),source);
    await page.waitForTimeout(450);await checkpoint('native-undo');record.checks.push('Exact replacement retains both lone units and the native undo stack');
    await page.locator('mark.krds-inline-lint-mark').first().click();
    const changed='추가😀 '+source;await page.evaluate(source => document.getElementById('inputText').value=source,changed);assert.equal(await page.locator('#inputText').inputValue(),changed);
    assert.equal(await page.locator('.krds-inline-lint-popover').isVisible(),false);
    await page.waitForFunction(source=>document.querySelector('.krds-inline-lint-highlights').textContent===source+'\n',changed);await checkpoint('programmatic-value-stale-popover');
    record.checks.push('MAIN-world programmatic assignment closes stale popovers and crosses the 400ms isolated-world debounce');
    await page.locator('mark.krds-inline-lint-mark').first().click();await page.keyboard.press('Escape');assert.equal(await page.locator('.krds-inline-lint-popover').isVisible(),false);await checkpoint('escape');
    await page.locator('mark.krds-inline-lint-mark').first().click();await page.locator('h1').click();assert.equal(await page.locator('.krds-inline-lint-popover').isVisible(),false);await checkpoint('outside-click');
    await page.evaluate(() => {const area=document.getElementById('inputText');area.style.height='220px';area.value=('구비서류를 제출해 주세요.\n').repeat(25);});
    await page.waitForTimeout(450);
    const scrolled=await page.evaluate(() => {const area=document.getElementById('inputText');area.scrollTop=24;area.dispatchEvent(new Event('scroll'));window.dispatchEvent(new Event('resize'));const backdrop=document.querySelector('.krds-inline-lint-backdrop');return{top:area.scrollTop,transform:document.querySelector('.krds-inline-lint-highlights').style.transform,width:backdrop.style.width,height:backdrop.style.height,expectedWidth:area.offsetWidth+'px',expectedHeight:area.offsetHeight+'px'};});
    assert.ok(scrolled.top>0);assert.equal(scrolled.transform,'translate(0px, '+(-scrolled.top)+'px)');assert.equal(scrolled.width,scrolled.expectedWidth);assert.equal(scrolled.height,scrolled.expectedHeight);
    record.steps.push({label:'scroll-and-resize',value:scrolled});record.checks.push('Native scroll/resize and CSS overlay geometry remain aligned');
    await page.locator('.opt-chip[data-opt="checkAdminJargon"]').click();await page.waitForTimeout(450);
    assert.equal(await page.locator('.opt-chip[data-opt="checkAdminJargon"]').getAttribute('aria-checked'),'false');assert.equal(await page.locator('mark.krds-inline-lint-mark').filter({hasText:'구비서류'}).count(),0);await checkpoint('option-chip');
    await page.locator('#clearBtn').click();await page.waitForTimeout(450);assert.equal(await page.locator('mark.krds-inline-lint-mark').count(),0);await checkpoint('clear');
    await page.screenshot({path:join(evidence,variant+'-content.png'),fullPage:true});
    const popup=await context.newPage();await popup.goto('chrome-extension://'+id+'/popup.html');await popup.waitForFunction(()=>document.activeElement.id==='searchInput');
    await popup.evaluate(() => {window.__testTabs=[];chrome.tabs.create=options=>{window.__testTabs.push(options.url);return Promise.resolve(options);};});
    const popupCheckpoint=async label=>record.steps.push({label:'popup-'+label,value:await popup.evaluate(()=>({search:document.getElementById('searchInput').value,results:document.getElementById('resultsList').innerHTML,
      resultsDisplay:document.getElementById('resultsView').style.display,tipsDisplay:document.getElementById('tipsView').style.display,clearClass:document.getElementById('clearBtn').className,
      chips:[...document.querySelectorAll('.chip')].map(e=>({section:e.dataset.section,pressed:e.getAttribute('aria-pressed')})),focus:document.activeElement.id,section:document.activeElement.getAttribute('data-section'),tabs:window.__testTabs}))});
    for(const query of ['에러','&','e','<script>😀','K','ſ','İ','[','  ','\ud800']){
      await popup.evaluate(query=>{const input=document.getElementById('searchInput');input.value=query;input.dispatchEvent(new Event('input',{bubbles:true}));},query);
      assert.equal(await popup.locator('#searchInput').inputValue(),query);assert.equal(await popup.locator('#resultsList script').count(),0);await popupCheckpoint('query-'+JSON.stringify(query));
    }
    await popup.locator('#searchInput').fill('에러');assert.ok(await popup.locator('.result-item').count()>0);assert.ok(await popup.locator('.result-item mark').count()>0);
    await popup.locator('#searchInput').press('ArrowDown');assert.equal(await popup.locator('.result-item').first().evaluate(e=>document.activeElement===e),true);await popupCheckpoint('arrow-down-first');
    await popup.keyboard.press('Enter');assert.ok((await popup.evaluate(()=>window.__testTabs[0])).startsWith('https://thenisaid.github.io/krds-ux-writing/'));await popupCheckpoint('enter-link');
    await popup.keyboard.press('ArrowUp');await popupCheckpoint('arrow-up-search');await popup.locator('#searchInput').press('Escape');await popupCheckpoint('escape-clear');
    await popup.locator('#searchInput').fill('폼');assert.equal(await popup.locator('#searchInput').inputValue(),'폼');
    await popup.locator('#clearBtn').click();assert.equal(await popup.locator('#searchInput').inputValue(),'');assert.equal(await popup.evaluate(()=>document.activeElement.id),'searchInput');await popupCheckpoint('clear-focus');
    await popup.locator('.chip[data-section="button"]').click();assert.equal(await popup.locator('.chip[data-section="button"]').getAttribute('aria-pressed'),'true');await popupCheckpoint('category-button');
    await popup.locator('#fullGuideBtn').click();assert.equal(await popup.evaluate(()=>window.__testTabs.at(-1)),'https://thenisaid.github.io/krds-ux-writing/');await popupCheckpoint('full-guide');
    await popup.locator('#openFullBtn').click();await popupCheckpoint('open-full');record.checks.push('Actual packaged popup search, escaped Unicode queries, focus, category state and guide links use the original routes');
    await popup.screenshot({path:join(evidence,variant+'-popup.png'),fullPage:true});
    assert.ok(!record.requests.some(r=>/api\/generate/.test(r.url)));
    if(variant==='rust')assert.ok(!record.requests.some(r=>/krds-lint\.js|jargon-dictionary\.js|rulepack-validator\.js/.test(r.url)));
    record.passed=true;
  }catch(error){record.passed=false;record.failure=String(error.stack||error);}
  finally{if(context)await context.close();}
  results[variant]=record;await writeFile(join(evidence,variant+'.json'),JSON.stringify(record,null,2)+'\n');
  console.log(JSON.stringify({variant,passed:record.passed,checkpoints:record.steps.length,checks:record.checks,failure:record.failure}));
}
const differences=diff(results.original.steps,results.rust.steps);
const summary={schema:'krds/product-final-mv3@1',driverSha256:sha(await readFile(import.meta.filename)),virtualOrigin,fixtureOrigin:origin,
  routingBoundary:'Only Web platform network routing maps the manifest-authorized8300 URL to the private native fixture listener; no request reaches an existing8300 service and no manifest is changed.',
  originalPassed:results.original.passed,rustPassed:results.rust.passed,originalCheckpoints:results.original.steps.length,rustCheckpoints:results.rust.steps.length,differences,
  passed:results.original.passed&&results.rust.passed&&differences.length===0};
await writeFile(join(evidence,'summary.json'),JSON.stringify(summary,null,2)+'\n');console.log(JSON.stringify(summary));
