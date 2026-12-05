// Verification only: exact radar legend/hover pixels, using immutable original coordinates.
const fs=require('node:fs'),path=require('node:path'),cp=require('node:child_process');
const {compare}=require('./pixel-diff.cjs');
const directory=__dirname,mode=process.argv[2]||'original';
const cli='/Users/7457948/.claude/skills/gstack/browse/dist/browse';
const env={...process.env,BROWSE_PORT:'54321',BROWSE_STATE_FILE:path.join(directory,'browse.json')};
const script=path.join(directory,'radar-interaction-current.js');
function browser(...args){const result=cp.spawnSync(cli,args,{env,encoding:'utf8',timeout:45000,maxBuffer:4*1024*1024});if(result.status!==0)throw Error(result.stderr||result.stdout);return result.stdout;}
function evaluate(code){fs.writeFileSync(script,code);return browser('eval',script);}
const originalLayout=JSON.parse(fs.readFileSync(path.join(directory,'original/radar-layout.json')));
const screenshotDirectory=path.join(directory,'screenshots');
const destination=path.join(directory,mode,'radar-interactions.json');
(async()=>{
 if(mode==='original'&&fs.existsSync(destination)){console.log('REUSED='+destination);return;}
 await fetch('http://127.0.0.1:8437/_fixture/config',{method:'POST',body:JSON.stringify({mode,graphSource:true,graphLayoutSeed:true})});
 browser('viewport','1280x800');browser('goto','about:blank');browser('goto','http://127.0.0.1:8437/fixture/term-graph.html');
 evaluate(`(async()=>{for(let i=0;${mode==='rust'?'!window.__fixtureRustReady':'false'}&&i<100;i++)await new Promise(r=>setTimeout(r,30));await new Promise(r=>setTimeout(r,1800));document.querySelectorAll('.vtab')[2].click();await new Promise(r=>setTimeout(r,1200));return true})()`);
 const result=[];
 function state(name){
  const file=path.join(screenshotDirectory,mode+'-radar-'+name+'.png');browser('screenshot','--selector','#radarChart',file);
  const snapshot=JSON.parse(evaluate(`(()=>({errors:window.__errors,canvas:Object.fromEntries([...document.getElementById('radarChart').attributes].map(a=>[a.name,a.value])),focus:document.activeElement?.id||document.activeElement?.tagName}))()`));
  result.push({name,...snapshot});console.log('SAVED='+file);console.log('CONSOLE_ERRORS='+JSON.stringify(snapshot.errors));
 }
 const legend=originalLayout.legend.hitBoxes[0],point=originalLayout.points[0][0];
 function pointer(type,x,y){evaluate(`(async()=>{const c=document.getElementById('radarChart'),r=c.getBoundingClientRect();c.dispatchEvent(new MouseEvent(${JSON.stringify(type)},{clientX:r.left+${x},clientY:r.top+${y},bubbles:true}));await new Promise(r=>setTimeout(r,850));return true})()`);}
 state('initial');pointer('click',legend.left+5,legend.top+5);state('legend-hidden');pointer('click',legend.left+5,legend.top+5);state('legend-restored');pointer('mousemove',point.x,point.y);state('point-hover');pointer('mouseout',0,0);state('point-out');
 fs.writeFileSync(destination,JSON.stringify(result,null,2)+'\n');console.log('GSTACK_STEP_OK');
 if(mode==='rust'){
  const old=JSON.parse(fs.readFileSync(path.join(directory,'original/radar-interactions.json')));const report=[];
  for(let i=0;i<result.length;i++){const name=result[i].name;report.push({name,statePassed:JSON.stringify(old[i])===JSON.stringify(result[i]),pixels:compare(path.join(screenshotDirectory,'original-radar-'+name+'.png'),path.join(screenshotDirectory,'rust-radar-'+name+'.png'))});}
  fs.writeFileSync(path.join(directory,'radar-interactions-diff.json'),JSON.stringify(report,null,2)+'\n');console.log(JSON.stringify(report));if(report.some(item=>!item.statePassed||!item.pixels.passed))process.exitCode=1;
 }
})().catch(error=>{console.error(error);process.exitCode=1});
