// Explicit source/artifact hashes after qualification; the initial audit is retained.
import { readFile, readdir, stat, writeFile } from 'node:fs/promises';
import { resolve, join } from 'node:path';
import { createHash } from 'node:crypto';
const owner=resolve(import.meta.dirname,'..'),root=resolve(owner,'../../..');
const initial=JSON.parse(await readFile(join(owner,'evidence/input-audit.json'),'utf8'));
const sha=b=>createHash('sha256').update(b).digest('hex');
async function inventory(base,prefix=''){
  const entries=[];for(const name of(await readdir(join(base,prefix))).sort()){
    const path=prefix+name;if((await stat(join(base,path))).isDirectory())entries.push(...await inventory(base,path+'/'));
    else{const bytes=await readFile(join(base,path));entries.push({path,bytes:bytes.length,sha256:sha(bytes)});}
  }return entries;
}
const sources=[];
for(const before of initial.sources){const bytes=await readFile(join(root,before.path));sources.push({path:before.path,bytes:bytes.length,sha256:sha(bytes),unchanged:sha(bytes)===before.sha256});}
for(const path of ['generator/app.js','generator/theme-toggle.js','lint-ui.js','offline-app/app.js','shared/base-path.js','shared/drawer.js','shared/drawer.css','shared/gnb-desktop.css','krds-extension/manifest.json','krds-extension/content.js','krds-extension/page-hook.js','krds-extension/popup.js']){
  const bytes=await readFile(join(root,path));sources.push({path,bytes:bytes.length,sha256:sha(bytes)});
}
const artifacts={},changes=[];
for(const path of Object.keys(initial.artifacts)){
  artifacts[path]=await inventory(join(root,path));const before=new Map(initial.artifacts[path].map(f=>[f.path,f]));
  for(const item of artifacts[path])if(item.sha256!==before.get(item.path)?.sha256)changes.push({root:path,before:before.get(item.path)||null,after:item});
}
const served=[];
for(const before of initial.served){const response=await fetch(before.url,{redirect:'manual'}),bytes=Buffer.from(await response.arrayBuffer());served.push({url:before.url,status:response.status,headers:Object.fromEntries(response.headers),bytes:bytes.length,sha256:sha(bytes),unchanged:sha(bytes)===before.sha256});}
const wasmImports=[];
for(const[path,items]of Object.entries(artifacts))for(const item of items.filter(f=>f.path.endsWith('.wasm'))){const bytes=await readFile(join(root,path,item.path));const module=new WebAssembly.Module(bytes);wasmImports.push({path: path+'/'+item.path,sha256:sha(bytes),imports:WebAssembly.Module.imports(module),exports:WebAssembly.Module.exports(module)});}
const runtimeJavaScript=[];
for(const[path,items]of Object.entries(artifacts).filter(([p])=>!p.endsWith('initial')))for(const item of items.filter(f=>/\.(?:js|mjs|cjs)$/.test(f.path))){
  const text=await readFile(join(root,path,item.path),'utf8');runtimeJavaScript.push({path:path+'/'+item.path,...item,executionNeedles:[...text.matchAll(/\beval\s*\(|new\s+Function\s*\(|\brequire\s*\(|\bprocess\./g)].map(m=>({index:m.index,match:m[0]}))});
}
const report={schema:'krds/product-final-post-inputs@1',sources,artifacts,changes,served,wasmImports,runtimeJavaScript};
await writeFile(join(owner,'evidence/post-audit.json'),JSON.stringify(report,null,2)+'\n');
console.log(JSON.stringify({sources:sources.length,artifactChanges:changes.length,servedUnchanged:served.filter(s=>s.unchanged).length,servedTotal:served.length,runtimeJavaScript:runtimeJavaScript.length,executionNeedles:runtimeJavaScript.reduce((n,f)=>n+f.executionNeedles.length,0)}));
