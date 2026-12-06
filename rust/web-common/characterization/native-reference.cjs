// Characterization facade only. This module invokes the real originals on owned fixtures.
const fs=require('node:fs'),path=require('node:path'),cp=require('node:child_process');
const root=path.resolve(__dirname,'../../..'),fixture=path.join(__dirname,'native-fixture');
const nav=require(path.join(root,'scripts/sync-site-nav.js'));
const prompts=require(path.join(root,'scripts/sync-prompts.js'));
function prepare(spec){fs.rmSync(fixture,{recursive:true,force:true});fs.mkdirSync(fixture,{recursive:true});for(const [file,text]of Object.entries(spec.files||{})){const target=path.join(fixture,file);fs.mkdirSync(path.dirname(target),{recursive:true});fs.writeFileSync(target,text,'utf8');}}
function files(spec){return Object.fromEntries(Object.keys(spec.files||{}).map(file=>[file,fs.existsSync(path.join(fixture,file))?fs.readFileSync(path.join(fixture,file),'utf8'):null]));}
function api(input,which){const spec=JSON.parse(input);prepare(spec);const original=process.cwd();process.chdir(fixture);let value,error;try{const args=spec.args||[];if(which==='nav'){
 if(spec.fn==='inspectPage')value=nav.inspectPage(args[0],args[1],fixture);
 else if(['checkAll','planSync'].includes(spec.fn))value=nav[spec.fn](fixture);
 else if(spec.fn==='writePlan')value=nav.writePlan(fixture,args[0]);
 else value=nav[spec.fn](...args);
 }else if(spec.fn==='syncPromptFiles'){const logs=[],warns=[];value=prompts.syncPromptFiles({...args[0],rootDir:fixture,log:text=>logs.push(text),warn:text=>warns.push(text)});value={updated:value,stdout:logs.join('\n')+'\n',stderr:warns.length?warns.join('\n')+'\n':''};}
 else value=prompts[spec.fn](...args);
 }catch(e){error={name:e.name,message:e.message};}finally{process.chdir(original);}
 return JSON.stringify(error?{error,files:files(spec)}:{value,files:files(spec)});}
function cli(input,which){const spec=JSON.parse(input);prepare(spec);const file=which==='nav'?'sync-site-nav.js':'sync-prompts.js';fs.mkdirSync(path.join(fixture,'scripts'),{recursive:true});fs.mkdirSync(path.join(fixture,'shared'),{recursive:true});fs.copyFileSync(path.join(root,'scripts',file),path.join(fixture,'scripts',file));fs.copyFileSync(path.join(root,'shared/nav-definition.js'),path.join(fixture,'shared/nav-definition.js'));const result=cp.spawnSync(process.execPath,[path.join(fixture,'scripts',file),...(spec.args||[])],{cwd:fixture,encoding:'utf8'});return JSON.stringify({stdout:result.stdout,stderr:result.stderr,code:result.status,files:files(spec)});}
exports.navApi=input=>api(input,'nav');
exports.promptApi=input=>api(input,'prompts');
exports.navCli=input=>cli(input,'nav');
exports.promptCli=input=>cli(input,'prompts');
