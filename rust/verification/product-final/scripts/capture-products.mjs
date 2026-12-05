// Visual qualification of full documents; Web API sinks only, never a substituted initializer.
import assert from 'node:assert/strict';
import { chromium } from '/Users/7457948/.claude/skills/gstack/node_modules/playwright/index.mjs';
import { readFile, writeFile, mkdir } from 'node:fs/promises';
import { resolve, join } from 'node:path';
import { pathToFileURL } from 'node:url';
const owner=resolve(import.meta.dirname,'..'),root=resolve(owner,'../../..'),origin=(await readFile(join(owner,'live/fixture-url.txt'),'utf8')).trim();
const host=await readFile(join(owner,'inputs/host-sinks.js'),'utf8'),reference=JSON.parse(await readFile(join(owner,'inputs/reference-sources.json'),'utf8'));
const evidence=join(owner,'evidence/screens');await mkdir(evidence,{recursive:true});const records=[],browser=await chromium.launch({headless:true});
try{for(const kind of ['generator','lint','offline'])for(const variant of ['original','rust']){
  const context=await browser.newContext({viewport:{width:1280,height:900},colorScheme:'light',locale:'ko-KR',timezoneId:'Asia/Seoul',extraHTTPHeaders:{'x-product-final-variant':variant}});
  const record={kind,variant,requests:[],errors:[],configured:[],scripts:[],screenshot:variant+'-'+kind+'.png'};
  await context.addInitScript({content:host});
  await context.route('**/*',route=>{const url=route.request().url();if(url.startsWith(origin+'/')||url.startsWith('file:'))return route.continue();
    if(variant==='original'&&url==='https://cdn.jsdelivr.net/npm/markdown-it@14.1.0/dist/markdown-it.min.js')return route.fulfill({status:200,contentType:'text/javascript',headers:{'access-control-allow-origin':'*'},body:reference.markdown});
    if(variant==='original'&&url==='https://cdn.jsdelivr.net/npm/dompurify@3.1.6/dist/purify.min.js')return route.fulfill({status:200,contentType:'text/javascript',headers:{'access-control-allow-origin':'*'},body:reference.purify});return route.abort('blockedbyclient');});
  const page=await context.newPage();page.on('request',r=>record.requests.push(r.url()));page.on('pageerror',e=>record.errors.push(String(e)));
  try{
    await page.goto(kind==='offline'?pathToFileURL(join(root,variant==='original'?'offline-app/index.html':'rust/web-product/offline-dist/index.html')).href:origin+(kind==='generator'?'/generator/':'/lint.html'),{waitUntil:'load'});await page.waitForTimeout(100);
    record.configured=await page.evaluate(kind=>{
      const values=kind==='generator'?[['agency-name','서울😀시','input'],['agency-type','지방자치단체','change'],['sample-1','귀하의 신청이 반려되었습니다.','input']]:[[kind==='lint'?'inputText':'input-text','😀귀하의 신청이 반려되었습니다.\n구비서류를 제출해 주세요.','input']];
      return values.map(([id,configured,event])=>{const node=document.getElementById(id);node.value=configured;node.dispatchEvent(new Event(event,{bubbles:true}));return{id,configured,actual:node.value};});
    },kind);for(const value of record.configured)assert.equal(value.actual,value.configured);
    if(kind==='generator'){
      await page.evaluate(()=>{window.__productFinalHost.queueResponse({raw:'data:{"type":"chunk","text":"# 서울😀시\\n\\n귀하의 신청입니다.\\n다시 시도해 주세요."}\ndata:{"type":"done"}\n',byteChunkSize:1});document.getElementById('generator-form').dispatchEvent(new Event('submit',{bubbles:true,cancelable:true}));});
      await page.waitForTimeout(150);
    }else await page.evaluate(kind=>document.getElementById(kind==='lint'?'lintBtn':'lint-btn').click(),kind);
    record.scripts=await page.evaluate(()=>[...document.scripts].map(s=>({src:s.src,type:s.type})));record.legacy=await page.evaluate(()=>({linter:typeof window.KRDSLint,markdown:typeof window.markdownit,sanitizer:typeof window.DOMPurify,node:typeof window.process,require:typeof window.require,ipc:typeof window.electronAPI}));
    await page.screenshot({path:join(evidence,record.screenshot),fullPage:true});
  }catch(error){record.failure=String(error.stack||error);}finally{await context.close();}
  records.push(record);console.log(JSON.stringify({kind,variant,screenshot:record.screenshot,failure:record.failure}));
}}finally{await browser.close();}
await writeFile(join(evidence,'observations.json'),JSON.stringify({schema:'krds/product-final-visuals@1',records},null,2)+'\n');
