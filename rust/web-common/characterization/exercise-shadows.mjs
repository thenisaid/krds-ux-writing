// Verification only: actually exercise generated shadows and check every immutable recording.
import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';
import {createRequire} from 'node:module';
import {fileURLToPath,pathToFileURL} from 'node:url';
const directory=path.dirname(fileURLToPath(import.meta.url));
const require=createRequire(import.meta.url);
process.env.RUST_ANYTHING_MODE='shadow';
const decode=value=>{
 if(Array.isArray(value))return value.map(decode);
 if(!value||typeof value!=='object')return value;
 if(Object.keys(value).length===1){
  if('$undefined' in value)return undefined;
  if('$num' in value)return Number(value.$num);
  if('$bigint' in value)return BigInt(value.$bigint);
  if('$utf16' in value)return String.fromCharCode(...value.$utf16);
  if('$object' in value)return Object.fromEntries(Object.entries(value.$object).map(([key,item])=>[key,decode(item)]));
 }
 return Object.fromEntries(Object.entries(value).map(([key,item])=>[key,decode(item)]));
};
const report=[];
for(const [name,file]of [['functional-rs','functional-shadow.ts'],['utf16-rs','utf16-shadow.ts'],['native-rs','native-shadow.ts'],['graph-boundary-rs','graph-boundary-shadow.ts']]){
 const shadow=await import(pathToFileURL(path.join(directory,file)));
 const native=require(path.join(directory,'../tooling',name,'index.cjs'));
 const cases=fs.readFileSync(path.join(directory,'../tooling',name,'cases.jsonl'),'utf8').trim().split('\n').map(JSON.parse);
 const mismatches=[];shadow.onMismatch(value=>mismatches.push(value));
 let returns=0,throws=0;
 for(const item of cases){
  const args=item.args.map(decode);
  if('error' in item){
   // Generated shadows stop when the original throws; compare the Rust error directly too.
   let oldError,newError;
   try{await shadow[item.fn](...args)}catch(error){oldError=error.message}
   try{await native[item.fn](...args)}catch(error){newError=error.message}
   assert.equal(oldError,item.error);assert.equal(newError,item.error);throws++;
  }else{
   const actual=await shadow[item.fn](...args);
   assert.deepEqual(actual,decode(item.ok));returns++;
  }
 }
 await new Promise(resolve=>setTimeout(resolve,0));
 assert.deepEqual(mismatches,[]);
 assert.equal(shadow.shadowStats.mismatches,0);
 assert.equal(shadow.shadowStats.calls,returns);
 report.push({unit:name,cases:cases.length,shadowCalls:shadow.shadowStats.calls,throwingCasesComparedDirectly:throws,mismatches:0,passed:true});
}
const target=path.join(directory,'shadow-replay-completion.json');
fs.writeFileSync(target,JSON.stringify(report,null,2)+'\n');
console.log(JSON.stringify(report));
