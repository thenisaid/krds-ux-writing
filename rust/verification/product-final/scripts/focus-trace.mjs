// Disjoint native-Web-API diagnostic requested by the primary; no parity file is changed.
import { chromium } from '/Users/7457948/.claude/skills/gstack/node_modules/playwright/index.mjs';
import { readFile, writeFile, mkdir } from 'node:fs/promises';
import { resolve, join } from 'node:path';
import { createHash } from 'node:crypto';
const owner=resolve(import.meta.dirname,'..'),origin=(await readFile(join(owner,'live/fixture-url.txt'),'utf8')).trim();
const host=await readFile(join(owner,'inputs/host-sinks.js'),'utf8');
const evidence=join(owner,'evidence/focus-trace');await mkdir(evidence,{recursive:true});
const browser=await chromium.launch({headless:true});const records=[];
try{
  for(const mode of ['passive','computed-each-operation','force-layout-after-clear'])for(const variant of ['original','rust']){
    const context=await browser.newContext({viewport:{width:1280,height:900},locale:'ko-KR',colorScheme:'light',timezoneId:'Asia/Seoul',extraHTTPHeaders:{'x-product-final-variant':variant}});
    const record={variant,mode,urls:[],errors:[],trace:null};
    await context.addInitScript({content:host});await context.route('**/*',route=>route.request().url().startsWith(origin+'/')?route.continue():route.abort('blockedbyclient'));
    const page=await context.newPage();page.on('request',r=>record.urls.push(r.url()));page.on('pageerror',e=>record.errors.push(String(e)));
    try{
      await page.goto(origin+'/lint.html',{waitUntil:'load'});await page.waitForTimeout(100);
      await page.evaluate(()=>{const input=document.getElementById('inputText');input.value='😀귀하의 신청이 반려되었습니다.\n다시 시도해 주세요.';input.dispatchEvent(new Event('input',{bubbles:true}));document.getElementById('lintBtn').click();});
      record.trace=await page.evaluate(async mode=>{
        const button=document.getElementById('aiSuggestBtn'),clear=document.getElementById('clearBtn');
        const ancestors=[];for(let node=button;node;node=node.parentElement)ancestors.push(node);
        const tracked=new Set([...ancestors,clear]),styleOwners=new WeakMap();for(const node of tracked)if(node.style)styleOwners.set(node.style,node);
        const events=[],nativeCalls=[],mutations=[],snapshots=[];const start=performance.now();let operation='install-observers';
        const identity=node=>node?{tag:node.tagName,id:node.id||'',className:typeof node.className==='string'?node.className:''}:null;
        const log=(target,entry)=>target.push({timeMs:performance.now()-start,operation,active:identity(document.activeElement),...entry});
        const visible=(node,computed)=>({node:identity(node),disabled:'disabled'in node?node.disabled:null,hidden:node.hidden,style:node.getAttribute('style'),
          computed:computed?(()=>{const s=getComputedStyle(node);return{display:s.display,visibility:s.visibility,contentVisibility:s.contentVisibility,opacity:s.opacity};})():null});
        const snapshot=(label,computed=false)=>{operation=label;snapshots.push({timeMs:performance.now()-start,label,active:identity(document.activeElement),buttonConnected:button.isConnected,ancestors:ancestors.map(node=>visible(node,computed))});};
        const wrapSetter=(proto,key)=>{const descriptor=Object.getOwnPropertyDescriptor(proto,key);if(!descriptor?.set)return;
          Object.defineProperty(proto,key,{...descriptor,set(value){if(tracked.has(this))log(nativeCalls,{api:key+'.set',target:identity(this),value,stack:new Error().stack});return descriptor.set.call(this,value);}});};
        wrapSetter(HTMLButtonElement.prototype,'disabled');wrapSetter(Element.prototype,'innerHTML');wrapSetter(Node.prototype,'textContent');
        for(const method of ['setAttribute','removeAttribute']){const native=Element.prototype[method];Element.prototype[method]=function(...args){if(tracked.has(this))log(nativeCalls,{api:'Element.'+method,target:identity(this),args,stack:new Error().stack});return native.apply(this,args);};}
        for(const method of ['focus','blur']){const native=HTMLElement.prototype[method];HTMLElement.prototype[method]=function(...args){if(tracked.has(this))log(nativeCalls,{api:'HTMLElement.'+method,target:identity(this),stack:new Error().stack});return native.apply(this,args);};}
        const nativeSetProperty=CSSStyleDeclaration.prototype.setProperty;
        CSSStyleDeclaration.prototype.setProperty=function(...args){const target=styleOwners.get(this);if(target)log(nativeCalls,{api:'CSSStyleDeclaration.setProperty',target:identity(target),args,stack:new Error().stack});return nativeSetProperty.apply(this,args);};
        const nativeComputed=window.getComputedStyle.bind(window);
        window.getComputedStyle=function(node,...args){if(tracked.has(node))log(nativeCalls,{api:'getComputedStyle',target:identity(node),stack:new Error().stack});return nativeComputed(node,...args);};
        for(const type of ['focus','blur','focusin','focusout'])document.addEventListener(type,event=>{
          if(tracked.has(event.target))log(events,{type,target:identity(event.target),relatedTarget:identity(event.relatedTarget)});
        },true);
        const observer=new MutationObserver(entries=>{for(const entry of entries)if(tracked.has(entry.target))log(mutations,{type:entry.type,target:identity(entry.target),attribute:entry.attributeName,oldValue:entry.oldValue,newValue:entry.attributeName?entry.target.getAttribute(entry.attributeName):null,removed:[...entry.removedNodes].map(identity),added:[...entry.addedNodes].map(identity)});});
        observer.observe(document.body,{subtree:true,attributes:true,attributeOldValue:true,childList:true});
        window.__productFinalHost.queueResponse({raw:'data:{"type":"chunk","text":"늦은😀 결과"}\ndata:{"type":"done"}\n',delay:400});
        snapshot('before-focus',true);operation='button.focus';button.focus();snapshot('after-focus',mode==='computed-each-operation');
        operation='button.click';button.click();snapshot('after-ai-click',mode==='computed-each-operation');
        operation='clear.click';clear.click();snapshot('after-clear-click',mode==='computed-each-operation');
        if(mode==='force-layout-after-clear'){operation='forced-layout-read';const rect=button.getBoundingClientRect();snapshots.push({label:'forced-button-rect',rect:{x:rect.x,y:rect.y,width:rect.width,height:rect.height}});snapshot('after-forced-layout',true);}
        await new Promise(resolve=>setTimeout(resolve,0));snapshot('timer-0ms');
        await new Promise(resolve=>setTimeout(resolve,16));snapshot('timer-16ms');
        await new Promise(resolve=>setTimeout(resolve,20));snapshot('timer-36ms');
        await new Promise(resolve=>setTimeout(resolve,45));snapshot('timer-81ms');
        snapshot('computed-visibility-after-passive-timers',true);
        await new Promise(resolve=>setTimeout(resolve,420));snapshot('late-response',true);observer.disconnect();
        return{mode,snapshots,events,nativeCalls,mutations,requestState:JSON.parse(window.__productFinalHost.stateJson()),actualStylesAtEnd:ancestors.map(node=>visible(node,true))};
      },mode);
    }catch(error){record.failure=String(error.stack||error);}finally{await context.close();}
    records.push(record);await writeFile(join(evidence,variant+'-'+mode+'.json'),JSON.stringify(record,null,2)+'\n');
    console.log(JSON.stringify({variant,mode,failure:record.failure,focus:record.trace?.snapshots.map(s=>({label:s.label,active:s.active?.id})),events:record.trace?.events.map(e=>({timeMs:e.timeMs,operation:e.operation,type:e.type,target:e.target?.id})),calls:record.trace?.nativeCalls.filter(c=>c.api!=='getComputedStyle').map(c=>({timeMs:c.timeMs,operation:c.operation,api:c.api,target:c.target?.id,args:c.args,value:c.value}))}));
  }
}finally{await browser.close();}
await writeFile(join(evidence,'summary.json'),JSON.stringify({schema:'krds/product-final-focus-trace@1',driverSha256:createHash('sha256').update(await readFile(import.meta.filename)).digest('hex'),records:records.map(r=>({variant:r.variant,mode:r.mode,failure:r.failure,events:r.trace?.events,snapshots:r.trace?.snapshots,nativeCalls:r.trace?.nativeCalls}))},null,2)+'\n');
