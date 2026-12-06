import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';
import {pathToFileURL} from 'node:url';

const crate=path.resolve(process.argv[2]);
const name=JSON.parse(fs.readFileSync(path.join(crate,'rust-anything.json'),'utf8')).crate_name;
const shadow=await import(pathToFileURL(path.join(crate,'shadow',name+'.shadow.ts')));
const mismatches=[];
shadow.onMismatch(m=>mismatches.push(m));
function decode(value) {
  if(Array.isArray(value))return value.map(decode);
  if(value===null || typeof value!=='object')return value;
  if(Object.keys(value).length===1) {
    if('$undefined' in value)return undefined;
    if('$num' in value)return Number(value.$num);
    if('$utf16' in value)return String.fromCharCode(...value.$utf16);
    if('$bigint' in value)return BigInt(value.$bigint);
    if('$object' in value)return Object.fromEntries(Object.entries(value.$object).map(([k,v])=>[k,decode(v)]));
    if('$date' in value)return new Date(value.$date);
    if('$map' in value)return new Map(value.$map.map(([k,v])=>[decode(k),decode(v)]));
    if('$set' in value)return new Set(value.$set.map(decode));
  }
  return Object.fromEntries(Object.entries(value).map(([k,v])=>[k,decode(v)]));
}
let succeeded=0,threw=0;
for(const line of fs.readFileSync(path.join(crate,'cases.jsonl'),'utf8').trim().split('\n')) {
  const item=JSON.parse(line);
  try {shadow[item.fn](...item.args.map(decode));succeeded++;}
  catch(error) {assert.equal(String(error.message),item.error);threw++;}
}
assert.equal(shadow.shadowStats.calls,succeeded,'shadow must load and execute Rust');
assert.equal(shadow.shadowStats.mismatches,0,JSON.stringify(mismatches.slice(0,5)));
console.log(JSON.stringify({total:succeeded+threw,compared:succeeded,originalThrows:threw,...shadow.shadowStats},null,2));
