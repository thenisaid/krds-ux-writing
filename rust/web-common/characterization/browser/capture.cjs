// Verification only: isolated gstack screenshots and real pointer interactions.
const fs=require('node:fs'),path=require('node:path'),cp=require('node:child_process');
const mode=process.argv[2]||'original',only=process.argv.slice(3),dir=__dirname;
const env={...process.env,BROWSE_PORT:'54321',BROWSE_STATE_FILE:path.join(dir,'browse.json')};
const cli='/Users/7457948/.claude/skills/gstack/browse/dist/browse',out=path.join(dir,'screenshots');
fs.mkdirSync(out,{recursive:true});
function browser(...args){const p=cp.spawnSync(cli,args,{env,encoding:'utf8',timeout:45000,maxBuffer:10*1024*1024});if(p.status!==0)throw new Error(p.stderr||p.stdout||String(p.error));return p.stdout;}
const flows=[
 {name:'graph-source',file:'term-graph.html',config:{graphSource:true},network:true},
 {name:'graph-pointer',file:'term-graph.html',config:{graphSource:true},network:true,pointer:true},
 {name:'graph-behavior',file:'term-graph.html',config:{graphSource:true},network:true,action:'document.querySelectorAll(".vtab")[2].click()'},
 {name:'home',file:'index.html'},
 {name:'dictionary-full',file:'dictionary/full.html'},
 {name:'drawer-mobile',file:'principles/core-info/index.html',viewport:'600x800',action:'document.getElementById("gnbHamburger").click()'},
 {name:'demo',file:'demo-slides.html'},
 {name:'guide-intro',file:'krds-guide-intro.html'},
 {name:'sema-p4',file:'sema_p4.html'},
 {name:'before-after',file:'before-after.html'}
];
(async()=>{
 for(const flow of flows.filter(f=>!only.length||only.includes(f.name))){
  const target=path.join(out,mode+'-'+flow.name+'.json');
  if(mode==='original'&&fs.existsSync(target)){console.log('REUSED='+target);continue;}
  await fetch('http://127.0.0.1:8437/_fixture/config',{method:'POST',headers:{connection:'close'},body:JSON.stringify({...flow.config,mode})});
  browser('viewport',flow.viewport||'1280x800');browser('goto','http://127.0.0.1:8437/fixture/'+flow.file);
  const script=path.join(dir,'capture-current.js');
  fs.writeFileSync(script,`(async()=>{for(let i=0;${mode==='rust'?'!window.__fixtureRustReady':'false'}&&i<100;i++)await new Promise(r=>setTimeout(r,30));await new Promise(r=>setTimeout(r,${flow.network?1800:700}));${flow.action||''};${flow.pointer?'network.setOptions({physics:{enabled:false}});network.focus("term:113:가산세",{scale:2,animation:false});':''}await new Promise(r=>setTimeout(r,300));return true;})()`);
  browser('eval',script);
  if(flow.pointer)browser('click','#graph canvas');
  fs.writeFileSync(script,`(async()=>{await new Promise(r=>setTimeout(r,300));const n=typeof network==='undefined'?window.network:network;return {url:location.href,errors:window.__errors,focus:document.activeElement?.id||document.activeElement?.className||document.activeElement?.tagName,selected:n?.getSelectedNodes(),scale:n?.getScale(),position:n?.getViewPosition(),detail:document.getElementById('detail')?.getAttribute('style'),banned:document.getElementById('dBanned')?.textContent,neighbors:document.getElementById('dNeighbors')?.innerHTML,bars:document.getElementById('dAgencyBar')?.innerHTML,canvases:[...document.querySelectorAll('canvas')].map(c=>({id:c.id,attrs:Object.fromEntries([...c.attributes].map(a=>[a.name,a.value])),bounds:{width:c.getBoundingClientRect().width,height:c.getBoundingClientRect().height}}))};})()`);
  browser('eval',script,'--out',target,'--raw');
  const screenshot=path.join(out,mode+'-'+flow.name+'.png');browser('screenshot','--viewport',screenshot);
  console.log('URL=http://127.0.0.1:8437/fixture/'+flow.file);console.log('CONSOLE_ERRORS='+JSON.stringify(JSON.parse(fs.readFileSync(target)).errors));console.log('SAVED='+screenshot);
 }
 console.log('GSTACK_STEP_OK');
})().catch(error=>{console.error(error);process.exitCode=1;});
