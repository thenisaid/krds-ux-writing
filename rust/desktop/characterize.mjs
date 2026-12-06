// Run the original Electron shell against inert local WebView/app stubs.
import fs from 'node:fs';
import path from 'node:path';
const dir='rust/desktop/characterization/main';fs.mkdirSync(dir,{recursive:true});
const source=fs.readFileSync('offline-app/electron/main.js','utf8');const entry=path.resolve('offline-app/index.html');
const reference=`const vm=require('node:vm'),path=require('node:path');
const source=${JSON.stringify(source)};
exports.characterize=function characterize(input) {
 const a=JSON.parse(input);let captured;const handlers=new Map();
 class BrowserWindow {constructor(options){captured=options;}loadFile(){}static getAllWindows(){return []}}
 const app={on(name,handler){handlers.set(name,handler)},whenReady(){return {then(fn){fn()}}},quit(){}};
 const electron={app,BrowserWindow,Menu:{setApplicationMenu(){}}};
 const ctx={__dirname:${JSON.stringify(path.resolve('offline-app/electron'))},URL,process:{platform:'darwin'},require(m){if(m==='electron')return electron;if(m==='node:path')return path;throw new Error(m)},globalThis:null};ctx.globalThis=ctx;
 vm.runInNewContext(source+'\\nglobalThis.__navigation=isAllowedNavigation;',ctx);
 if(a.fn==='navigation')return JSON.stringify(ctx.__navigation(a.url));
 const p=captured.webPreferences;
 return JSON.stringify({width:captured.width,height:captured.height,minWidth:captured.minWidth,minHeight:captured.minHeight,autoHideMenuBar:captured.autoHideMenuBar,contextIsolation:p.contextIsolation,nodeIntegration:p.nodeIntegration,sandbox:p.sandbox,ipc:false,newWindow:'deny'});
};
`;
fs.writeFileSync(dir+'/reference.cjs',reference);
fs.writeFileSync(dir+'/index.ts',"import original from './reference.cjs';\nexport function characterize(input: string): string { return original.characterize(input); }\n");
const cases=[{fn:'window'},...['file://'+entry,'file://'+entry+'?q=한글😀#top','file://localhost'+entry,'file://other'+entry,'file://'+entry+'/../index.html','https://example.test/index.html','file://'+entry+'/bad','javascript:alert(1)','', 'file:///한글😀/index.html','file://'+entry.replace('index.html','%69ndex.html')].map(url=>({fn:'navigation',entry,url}))];
fs.writeFileSync(dir+'/inputs.jsonl',cases.map(v=>JSON.stringify({fn:'characterize',args:[JSON.stringify(v)]})).join('\n')+'\n');
console.log('Captured Electron window and navigation contract with no runtime effects.');
