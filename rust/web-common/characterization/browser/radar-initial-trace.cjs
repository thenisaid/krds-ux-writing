// Verification only: trace real DOM mutations before the first radar render.
const fs=require('node:fs'),path=require('node:path'),cp=require('node:child_process');
const directory=__dirname,mode=process.argv[2]||'rust';
const cli='/Users/7457948/.claude/skills/gstack/browse/dist/browse';
const env={...process.env,BROWSE_PORT:'54321',BROWSE_STATE_FILE:path.join(directory,'browse.json')};
function browser(...args){const p=cp.spawnSync(cli,args,{env,encoding:'utf8',timeout:45000,maxBuffer:4*1024*1024});if(p.status!==0)throw Error(p.stderr||p.stdout);return p.stdout;}
(async()=>{
 const target=path.join(directory,mode,'radar-initial-trace.json');if(mode==='original'&&fs.existsSync(target)){console.log('REUSED='+target);return;}
 await fetch('http://127.0.0.1:8437/_fixture/config',{method:'POST',body:JSON.stringify({mode,graphSource:true,graphLayoutSeed:true,radarTrace:true})});
 browser('viewport','1280x800');browser('goto','about:blank');browser('goto','http://127.0.0.1:8437/fixture/term-graph.html');
 const script=path.join(directory,'radar-trace-current.js');fs.writeFileSync(script,`(async()=>{for(let i=0;${mode==='rust'?'!window.__fixtureRustReady':'false'}&&i<100;i++)await new Promise(r=>setTimeout(r,30));await new Promise(r=>setTimeout(r,1800));const canvas=document.getElementById('radarChart');const before={trace:window.__radarTrace.slice(),canvas:Object.fromEntries([...canvas.attributes].map(a=>[a.name,a.value]))};document.querySelectorAll('.vtab')[2].click();await new Promise(r=>setTimeout(r,1100));return {before,trace:window.__radarTrace,canvas:Object.fromEntries([...canvas.attributes].map(a=>[a.name,a.value])),errors:window.__errors}})()`);
 browser('eval',script,'--out',target,'--raw');console.log('SAVED='+target);console.log('GSTACK_STEP_OK');
})().catch(error=>{console.error(error);process.exitCode=1});
