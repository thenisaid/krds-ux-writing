import fs from 'node:fs';
import {fileURLToPath} from 'node:url';
const numbers=[0,-0.1,-1.9,1.9,-86400000,86400000,1700000000000,
  Date.UTC(2000,1,29),Date.UTC(2001,2,1),Date.UTC(2026,11,31,23,59,59,999),
  Date.UTC(2027,0,1),Date.UTC(9999,11,31),Date.UTC(10000,0,1),Date.UTC(-1,0,1),
  8.64e15,-8.64e15,8.64e15+1,NaN,Infinity];
const cases=numbers.map(ms=>{
  const arg=Number.isFinite(ms)?ms:{$num:String(ms)};
  try{return {ms:arg,ok:new Date(ms).toISOString().slice(0,10)}}
  catch(error){return {ms:arg,error:String(error)}};
});
fs.writeFileSync(fileURLToPath(new URL('./date-fixtures.json',import.meta.url)),JSON.stringify(cases,null,2)+'\n');
