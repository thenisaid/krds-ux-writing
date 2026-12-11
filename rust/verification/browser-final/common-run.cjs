// Verification only: gstack uses a private state file/port, never the coordinator's browser.
const fs=require('node:fs'),path=require('node:path'),cp=require('node:child_process');
const dir=path.resolve(process.env.KRDS_FINAL_BROWSER_OUT||path.join(__dirname,"common")),cli='/Users/7457948/.claude/skills/gstack/browse/dist/browse';
const env={...process.env,BROWSE_STATE_FILE:process.env.COMMON_BROWSE_STATE_FILE||path.join(dir,'browse.json'),BROWSE_PORT:process.env.COMMON_BROWSE_PORT||'54321'};
const fixture=process.env.COMMON_FIXTURE_URL||'http://127.0.0.1:8437';
const scenarios=require('../../web-common/characterization/browser/scenarios.cjs');
const mode=process.argv[2]||'original',only=process.argv.slice(3);
if(only.some(name=>!scenarios.some(s=>s.name===name)))throw new Error("Unknown frozen scenario");
const browser=(...args)=>{const p=cp.spawnSync(cli,args,{env,encoding:'utf8',timeout:45000,maxBuffer:10*1024*1024});if(p.status!==0)throw new Error(p.stderr||p.stdout||String(p.error));return p.stdout;};
function expression(s){return `(async()=>{
 const mode=${JSON.stringify(mode)},spec=${JSON.stringify(s)};
 const directActions=[${s.steps.map(step=>step.action==='js'?`()=>{${step.code}\n}`:'null').join(',')}];
 for(let i=0;mode==='rust'&&!window.__fixtureRustReady&&i<100;i++)await new Promise(r=>setTimeout(r,30));
 if(mode==='rust'&&!window.__fixtureRustReady)throw new Error('WASM initialization did not finish');
 const sleep=ms=>new Promise(r=>setTimeout(r,ms));
 const sel=(selector,index=0)=>document.querySelectorAll(selector)[index];
 const states=[],events=[];
 function state(label){let result={label,theme:document.documentElement.getAttribute('data-theme'),themeStorage:localStorage.getItem('krds-theme'),lnbStorage:sessionStorage.getItem('krds-lnb-open'),hash:location.hash,focus:document.activeElement?.id||document.activeElement?.tagName,bodyStyle:document.body.getAttribute('style'),errors:window.__errors.slice(),copy:window.__copyRequests.slice(),fallback:window.__fallbackRequests.slice(),events:events.slice(),api:window.__fixtureApiResults,elements:{}};
 for(const selector of spec.selectors){result.elements[selector]=[...document.querySelectorAll(selector)].map(el=>({attrs:Object.fromEntries([...el.attributes].map(a=>[a.name,a.value]).sort((a,b)=>a[0].localeCompare(b[0]))),text:el.textContent,html:['#dictBody tr','.arc-issue-grid','#seminarSlide','#lintResults','#dAgencyBar','#dNeighbors','#behaviorCards'].includes(selector)?el.innerHTML:undefined,value:'value'in el?el.value:undefined,disabled:'disabled'in el?el.disabled:undefined}));}
 if(spec.network){const n=typeof network==='undefined'?window.network:network;result.network=n?{selected:n.getSelectedNodes?.(),connected:n.getSelectedNodes?.().length?n.getConnectedNodes(n.getSelectedNodes()[0]):[]}:null;}
 states.push(result);}
 await sleep(spec.settle||320);state('initial');
 for(let i=0;i<spec.steps.length;i++){const step=spec.steps[i];try{const el=step.selector?sel(step.selector,step.index||0):null;if(step.selector&&!el){events.push({step:i,missing:step.selector});state(String(i));continue;}if(step.action==='click')el.click();else if(step.action==='input'){el.value=step.value;el.dispatchEvent(new Event('input',{bubbles:true}));}else if(step.action==='key'){el.focus?.();const e=new KeyboardEvent('keydown',{key:step.key,ctrlKey:!!step.ctrlKey,metaKey:!!step.metaKey,shiftKey:!!step.shiftKey,bubbles:true,cancelable:true});el.dispatchEvent(e);events.push({step:i,prevented:e.defaultPrevented});}else if(step.action==='js'){if(spec.directActions)directActions[i]();else{let fn=new Function(step.code);fn();}}}catch(error){events.push({step:i,error:{name:error.name,message:error.message}});}await sleep(step.delay??(spec.settle||30));state(String(i));}
 return states;
})()`;}
function diff(a,b,p='$',out=[]){if(out.length>100)return out;if(typeof a!==typeof b||a===null||b===null||typeof a!=='object'){if(!Object.is(a,b))out.push({path:p,original:typeof a==='string'&&a.length>220?a.slice(0,220)+'…':a,rust:typeof b==='string'&&b.length>220?b.slice(0,220)+'…':b});return out;}for(const k of new Set([...Object.keys(a),...Object.keys(b)]))diff(a[k],b[k],p+'.'+k,out);return out;}
(async()=>{fs.mkdirSync(path.join(dir,mode),{recursive:true});const report=[];for(const s of scenarios.filter(s=>!only.length||only.includes(s.name))){if(mode==='original'&&fs.existsSync(path.join(dir,mode,s.name+'.json'))){console.log(JSON.stringify({name:s.name,reused:true}));continue;}await fetch(fixture+'/_fixture/config',{method:'POST',headers:{connection:'close'},body:JSON.stringify({...s.config,mode})});browser('viewport',s.viewport||'1280x800');
// A fragment-only goto can retain the preceding page and its slide state.
// Start a new document for every original and Rust scenario without changing
// its actions, delays, observations, or expected values.
browser('goto','about:blank');browser('goto',fixture+'/fixture/'+s.file);const script=path.join(dir,'current.js');fs.writeFileSync(script,expression(s));const target=path.join(dir,mode,s.name+'.json');browser('eval',script,'--out',target,'--raw');const states=JSON.parse(fs.readFileSync(target,'utf8'));if(states.some(state=>state.events.some(event=>event.missing)))throw new Error('Action selector missing in '+s.name);if(mode==='rust'){const baseline=JSON.parse(fs.readFileSync(path.join(dir,'original',s.name+'.json'),'utf8'));const differences=diff(baseline,states);const item={name:s.name,states:states.length,passed:differences.length===0,differences};report.push(item);console.log(JSON.stringify({name:s.name,states:states.length,passed:item.passed,differences:differences.length}));}else console.log(JSON.stringify({name:s.name,states:states.length,recorded:true}));}
 if(mode==='rust'){const label=only.join('_')||'all',name=label.length>160?'batch-'+require('node:crypto').createHash('sha256').update(label).digest('hex').slice(0,16):label;const target=path.join(dir,'diff-'+name+'.json');fs.writeFileSync(target,JSON.stringify(report,null,2)+'\n');console.log('DIFF_REPORT='+target);if(report.some(x=>!x.passed))process.exitCode=1;}
})().catch(error=>{console.error(error);process.exitCode=1;});
