// Evidence index only. Raw observations and their original pass/fail states are never rewritten.
import { readFile, readdir, writeFile } from 'node:fs/promises';
import { resolve, join } from 'node:path';
import { isDeepStrictEqual } from 'node:util';
const owner=resolve(import.meta.dirname,'..'),evidence=join(owner,'evidence'),selected=new Map();
const groups=['browser-pairs','browser-pairs-offline-complete','browser-pairs-read-error-complete','browser-pairs-native-sse','browser-pairs-focus-qualified','browser-pairs-timeout-class','browser-pairs-native-cancel','browser-pairs-exact-boundaries'];
for(const group of groups){for(const file of(await readdir(join(evidence,group))).sort()){
  if(!file.endsWith('.json')||file.startsWith('summary'))continue;
  const path=join(evidence,group,file),record=JSON.parse(await readFile(path,'utf8'));
  if(record.name)selected.set(record.name,{record,path:group+'/'+file});
}}
const keyOrderDifferences=[],records=[];let checkpoints=0,matchingCheckpoints=0,readBackValues=0;
for(const[name,{record,path}]of selected){
  const original=record.original.steps,rust=record.rust.steps;
  checkpoints+=original.length;matchingCheckpoints+=original.filter((s,i)=>isDeepStrictEqual(s,rust[i])).length;
  readBackValues+=(record.original.observations.valuesReadBack?.length||0)+(record.rust.observations.valuesReadBack?.length||0);
  for(let i=0;i<Math.min(original.length,rust.length);i++){
    const a=original[i].value?.sinks?.requests||[],b=rust[i].value?.sinks?.requests||[];
    for(let j=0;j<Math.min(a.length,b.length);j++)if(!isDeepStrictEqual(Object.keys(a[j].body),Object.keys(b[j].body)))keyOrderDifferences.push({name,checkpoint:original[i].label,request:j,original:Object.keys(a[j].body),rust:Object.keys(b[j].body)});
  }
  records.push({name,path,kind:record.kind,passed:record.passed,checkpoints:original.length,differences:record.differences,failures:record.failures,
    rustPageErrors:record.rust.observations.pageErrors||[],unexpectedRustScripts:record.unexpectedRustScripts||[],
    rustRequestedScripts:(record.rust.observations.requests||[]).filter(r=>r.type==='script').map(r=>r.url),
    offlineRustNonFileRequests:record.kind==='offline'?(record.rust.observations.requests||[]).filter(r=>r.type!=='document'&&r.type!=='script'&&r.type!=='stylesheet'):[]});
}
const summary={schema:'krds/product-final-evidence-index@1',note:'Supplemental complete cases are selected alongside untouched initial cases; historical failures remain in their original files.',
  scenarios:records.length,strictlyPassingScenarios:records.filter(r=>r.passed).length,pairedCheckpoints:checkpoints,matchingCheckpoints,configuredValuesReadBack:readBackValues,
  keyOrderDifferences,rustPageErrors:records.flatMap(r=>r.rustPageErrors.map(error=>({name:r.name,error}))),unexpectedRustScripts:records.flatMap(r=>r.unexpectedRustScripts),records};
await writeFile(join(evidence,'aggregate.json'),JSON.stringify(summary,null,2)+'\n');
console.log(JSON.stringify({scenarios:summary.scenarios,strictlyPassingScenarios:summary.strictlyPassingScenarios,pairedCheckpoints:checkpoints,matchingCheckpoints,configuredValuesReadBack:readBackValues,keyOrderDifferences: keyOrderDifferences.length,rustPageErrors:summary.rustPageErrors.length,unexpectedRustScripts:summary.unexpectedRustScripts.length}));
