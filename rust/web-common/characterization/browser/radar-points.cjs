// Verification only: every native point, ties, legend item and touch event, with exact pixels.
const fs=require('node:fs'),path=require('node:path'),cp=require('node:child_process');
const {compare}=require('./pixel-diff.cjs');
const directory=__dirname,mode=process.argv[2]||'original';
const cli='/Users/7457948/.claude/skills/gstack/browse/dist/browse';
const env={...process.env,BROWSE_PORT:'54321',BROWSE_STATE_FILE:path.join(directory,'browse.json')};
const script=path.join(directory,'radar-points-current.js');
function browser(...args){const p=cp.spawnSync(cli,args,{env,encoding:'utf8',timeout:45000,maxBuffer:4*1024*1024});if(p.status!==0)throw Error(p.stderr||p.stdout);return p.stdout;}
function evaluate(code){fs.writeFileSync(script,code);return browser('eval',script);}
const originalLayout=JSON.parse(fs.readFileSync(path.join(directory,'original/radar-layout.json')));
const shots=path.join(directory,'screenshots'),target=path.join(directory,mode,'radar-points.json');
(async()=>{
 if(mode==='original'&&fs.existsSync(target)){console.log('REUSED='+target);return;}
 await fetch('http://127.0.0.1:8437/_fixture/config',{method:'POST',body:JSON.stringify({mode,graphSource:true,graphLayoutSeed:true})});browser('viewport','1280x800');browser('goto','about:blank');browser('goto','http://127.0.0.1:8437/fixture/term-graph.html');
 evaluate(`(async()=>{for(let i=0;${mode==='rust'?'!window.__fixtureRustReady':'false'}&&i<100;i++)await new Promise(r=>setTimeout(r,30));await new Promise(r=>setTimeout(r,1800));document.querySelectorAll('.vtab')[2].click();await new Promise(r=>setTimeout(r,1200));return true})()`);
 const result=[];
 function state(name){const image=path.join(shots,mode+'-radar-point-'+name+'.png');browser('screenshot','--selector','#radarChart',image);const data=JSON.parse(evaluate(`(()=>({errors:window.__errors,canvas:Object.fromEntries([...document.getElementById('radarChart').attributes].map(a=>[a.name,a.value])),focus:document.activeElement?.id||document.activeElement?.tagName}))()`));result.push({name,...data});console.log('SAVED='+image);}
 function pointer(type,x,y,touch=false){evaluate(`(async()=>{const c=document.getElementById('radarChart'),r=c.getBoundingClientRect();${touch?`const t=new Touch({identifier:1,target:c,clientX:r.left+${x},clientY:r.top+${y}});c.dispatchEvent(new TouchEvent(${JSON.stringify(type)},{touches:[t],targetTouches:[t],changedTouches:[t],bubbles:true}));`:`c.dispatchEvent(new MouseEvent(${JSON.stringify(type)},{clientX:r.left+${x},clientY:r.top+${y},bubbles:true}));`}await new Promise(r=>setTimeout(r,850));return true})()`);}
 for(let agency=0;agency<3;agency++)for(let axis=0;axis<5;axis++){const p=originalLayout.points[agency][axis];pointer('mousemove',p.x,p.y);state(agency+'-'+axis);}
 const first=originalLayout.points[0][0];pointer('mouseout',0,0);pointer('click',first.x,first.y);state('click');pointer('mouseout',0,0);pointer('touchstart',first.x,first.y,true);state('touchstart');const second=originalLayout.points[2][4];pointer('touchmove',second.x,second.y,true);state('touchmove');pointer('mouseout',0,0);state('out');
 for(let i=0;i<3;i++){const l=originalLayout.legend.hitBoxes[i];pointer('click',l.left+5,l.top+5);state('legend-hidden-'+i);pointer('click',l.left+5,l.top+5);state('legend-restored-'+i);}
 fs.writeFileSync(target,JSON.stringify(result,null,2)+'\n');console.log('GSTACK_STEP_OK');
 if(mode==='rust'){const old=JSON.parse(fs.readFileSync(path.join(directory,'original/radar-points.json')));const report=result.map((row,i)=>({name:row.name,statePassed:JSON.stringify(row)===JSON.stringify(old[i]),pixels:compare(path.join(shots,'original-radar-point-'+row.name+'.png'),path.join(shots,'rust-radar-point-'+row.name+'.png'))}));fs.writeFileSync(path.join(directory,'radar-points-diff.json'),JSON.stringify(report,null,2)+'\n');console.log(JSON.stringify(report));if(report.some(r=>!r.statePassed||!r.pixels.passed))process.exitCode=1;}
})().catch(error=>{console.error(error);process.exitCode=1});
