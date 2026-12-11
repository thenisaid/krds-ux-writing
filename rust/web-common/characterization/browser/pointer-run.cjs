// Verification only: real gstack pointer actions against a deterministically seeded graph.
const fs=require('node:fs'),path=require('node:path'),cp=require('node:child_process');
const dir=__dirname,mode=process.argv[2]||'original',name='graph-pointer-state';
const env={...process.env,BROWSE_PORT:'54321',BROWSE_STATE_FILE:path.join(dir,'browse.json')};
const cli='/Users/7457948/.claude/skills/gstack/browse/dist/browse';
function browser(...args){const r=cp.spawnSync(cli,args,{env,encoding:'utf8',timeout:45000,maxBuffer:8*1024*1024});if(r.status!==0)throw Error(r.stderr||r.stdout);return r.stdout;}
const script=path.join(dir,'pointer-current.js'),target=path.join(dir,mode,name+'.json');
function evaluate(code){fs.writeFileSync(script,code);return browser('eval',script);}
function state(){return JSON.parse(evaluate(`(()=>{const c=document.querySelector('#graph canvas');return {errors:window.__errors,focus:document.activeElement?.id||document.activeElement?.className||document.activeElement?.tagName,selected:network.getSelectedNodes(),position:network.getPositions(['term:113:가산세']),view:network.getViewPosition(),scale:network.getScale(),canvas:{attrs:Object.fromEntries([...c.attributes].map(a=>[a.name,a.value]))},radar:{attrs:Object.fromEntries([...document.getElementById('radarChart').attributes].map(a=>[a.name,a.value]))},tooltip:[...document.querySelectorAll('.vis-tooltip')].map(e=>({attrs:Object.fromEntries([...e.attributes].map(a=>[a.name,a.value])),text:e.textContent,html:e.innerHTML})),banned:document.getElementById('dBanned').textContent,neighbors:document.getElementById('dNeighbors').innerHTML}})()`));}
function compare(a,b,p='$',out=[]){if(a===null||b===null||typeof a!=='object'||typeof b!=='object'){if(!Object.is(a,b))out.push({path:p,original:a,rust:b});return out;}for(const k of new Set([...Object.keys(a),...Object.keys(b)]))compare(a[k],b[k],p+'.'+k,out);return out;}
(async()=>{
 if(mode==='original'&&fs.existsSync(target)){console.log('REUSED='+target);return;}
 await fetch('http://127.0.0.1:8437/_fixture/config',{method:'POST',body:JSON.stringify({mode,graphSource:true,graphLayoutSeed:true})});
 browser('viewport','1280x800');browser('goto','about:blank');browser('goto','http://127.0.0.1:8437/fixture/term-graph.html');
 evaluate(`(async()=>{for(let i=0;${mode==='rust'?'!window.__fixtureRustReady':'false'}&&i<100;i++)await new Promise(r=>setTimeout(r,30));await new Promise(r=>setTimeout(r,1800));return true})()`);
 browser('hover','#search');
 evaluate('(async()=>{const input=document.getElementById("search");input.focus();input.blur();network.setOptions({physics:{enabled:false}});network.focus("term:113:가산세",{scale:2,animation:false});await new Promise(r=>setTimeout(r,150));return true})()');
 const states=[state()];
 browser('hover','#graph canvas');evaluate('(async()=>{await new Promise(r=>setTimeout(r,120));return true})()');states.push(state());
 browser('click','#graph canvas');evaluate('(async()=>{await new Promise(r=>setTimeout(r,120));return true})()');states.push(state());
 browser('screenshot','--viewport',path.join(dir,'screenshots',mode+'-graph-pointer-state.png'));
 browser('hover','#search');evaluate('(async()=>{await new Promise(r=>setTimeout(r,120));return true})()');states.push(state());
 evaluate('(async()=>{const c=document.querySelector("#graph canvas"),r=c.getBoundingClientRect(),x=r.left+r.width/2+5,y=r.top+r.height/2+3;for(const [type,dx,dy,buttons]of [["pointerdown",0,0,1],["pointermove",12,8,1],["pointermove",30,20,1],["pointerup",30,20,0]])c.dispatchEvent(new PointerEvent(type,{clientX:x+dx,clientY:y+dy,button:0,buttons,pointerId:1,pointerType:"mouse",isPrimary:true,bubbles:true}));await new Promise(r=>setTimeout(r,120));return true})()');states.push(state());
 fs.writeFileSync(target,JSON.stringify(states,null,2)+'\n');console.log('CONSOLE_ERRORS='+JSON.stringify(states.map(s=>s.errors)));console.log('SAVED='+target);console.log('GSTACK_STEP_OK');
 if(mode==='rust'){const diffs=compare(JSON.parse(fs.readFileSync(path.join(dir,'original',name+'.json'))),states);fs.writeFileSync(path.join(dir,'diff-'+name+'.json'),JSON.stringify({states:states.length,passed:diffs.length===0,differences:diffs},null,2)+'\n');console.log('DIFFERENCES='+diffs.length);if(diffs.length)process.exitCode=1;}
})().catch(e=>{console.error(e);process.exitCode=1});
