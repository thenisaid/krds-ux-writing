// Reference characterization only. All upstream effects use the original's local mocks.
import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';
const root = path.resolve(import.meta.dirname, '../..');
const here = import.meta.dirname;
const agencyType = JSON.parse(fs.readFileSync(path.join(here, 'generation-data.json'))).agencyTypes[0];
const baseline = {agencyName:'서울😀시', agencyType, samples:['귀하께 알려드립니다.']};
const cases = [];
function codec(value) {
  if (typeof value==='string') {
    if (!value.isWellFormed()) return {$utf16:Array.from({length:value.length},(_,i)=>value.charCodeAt(i))};
    return value;
  }
  if (Array.isArray(value)) return value.map(codec);
  if (value && typeof value==='object') return Object.fromEntries(Object.entries(value).map(([k,v])=>[k,codec(v)]));
  return value;
}
function add(name, body, upstream) {
  cases.push({name, input:{request:{body:typeof body==='string'?body:JSON.stringify(body)}, ...(upstream?{upstream}:{})}});
}
for (const text of ['\ud800','\udfff','가\ud800나','\udfff😀\ud800','\ue000\ud800\ue001','\ud800\udc00']) {
  for (const key of ['agencyName','samples','screenType','toneTarget','taskBrief']) {
    add(`surrogate-${key}-${cases.length}`, {...baseline,[key]:key==='samples'?[text]:text});
  }
}
for (const [key,limit] of [['agencyName',50],['screenType',40],['toneTarget',40],['taskBrief',300],['samples',500]]) {
  for (const size of [limit-1,limit,limit+1]) {
    const text='\ud800'.repeat(size);
    add(`utf16-limit-${key}-${size}`, {...baseline,[key]:key==='samples'?[text]:text});
  }
}
for (const key of ['agencyName','agencyType','mode','samples','screenType','toneTarget','taskBrief']) {
  for (const value of [{$utf16:[65]}, {$num:'Infinity'}, {$undefined:true}, {$object16:[]}, {toString:0}]) {
    add(`literal-object-${key}-${cases.length}`, {...baseline,[key]:value});
  }
}
for (const raw of ['-0','1e999','-1e999','9007199254740993','1e-999','true','null','[]','{"$utf16":[65]}','{"$num":"Infinity"}']) add(`root-${raw}`,raw);
for (const raw of ['-0','1e999','-1e999','9007199254740993','1e-999']) {
  for (const key of ['agencyName','agencyType','mode','screenType','samples','unused']) {
    add(`number-${key}-${raw}`,JSON.stringify(baseline).slice(0,-1)+`,"${key}":${raw}}`);
  }
}
for (const raw of ['{','[1,]','{"a":1,}','01','1e','{"agencyName":"x\n"}','{"a":"\\u000g"}']) add(`invalid-${cases.length}`,raw);
add('bom', '\ufeff'+JSON.stringify(baseline));
add('double-bom','\ufeff\ufeff'+JSON.stringify(baseline));
add('lone-key',JSON.stringify({...baseline,['\ud800']:'ignored'}));
add('lone-extra-value',JSON.stringify({...baseline,unused:'\ud800'}));
add('duplicate-name',JSON.stringify(baseline).slice(0,-1)+',"agencyName":"\ud800"}');
add('duplicate-name-invalid',JSON.stringify(baseline).slice(0,-1)+',"agencyName":0}');
for (const depth of [127,128,129,256,512]) {
  add(`unused-array-depth-${depth}`,JSON.stringify(baseline).slice(0,-1)+',"unused":'+'['.repeat(depth)+'0'+']'.repeat(depth)+'}');
  add(`unused-object-depth-${depth}`,JSON.stringify(baseline).slice(0,-1)+',"unused":'+'{"a":'.repeat(depth)+'0'+'}'.repeat(depth)+'}');
}
for (const raw of ['"\\ud800"','"가\\udfff😀"','-0','1e999','9007199254740993','{"2":"이","1":"일","x":"\\ud800"}','{"$utf16":[65]}','{"$num":"Infinity"}','{"\\ud800":"값"}','false','null']) {
  add(`sse-${raw}`,baseline,{chunks:[`data: {"type":"content_block_delta","delta":{"type":"text_delta","text":${raw}}}\n\ndata: {"type":"message_stop"}\n`]});
}
add('sse-lone-event-key',baseline,{chunks:['data: {"type":"content_block_delta","delta":{"type":"text_delta","text":"귀하"},"\\ud800":0}\ndata: {"type":"message_stop"}\n']});
for (const [key,value] of [['X-Test','한'],['X-Test','a😀'],['X-Test','\ud800'],['X-한','value'],['X-😀','value'],['bad name','value'],['bad:name','value'],['','value'],['X-Test','a\nb'],['X-Test','a\rb'],['X-Test','\0'],['X-Test',null],['X-Test',[1,null,2]],['X-Test',{toString:0}]]) {
  cases.push({name:`headers-${cases.length}`,input:{request:{headers:{Origin:'http://localhost:8300',[key]:value},body:JSON.stringify(baseline)}}});
}
for (const value of ['\r\nvalue\r\n','\t value \t','\vvalue','\u00a0value','a\tb','\nhttp://localhost:8300\r\n']) {
  const key=value.includes('localhost')?'Origin':'X-Test';
  cases.push({name:`header-whitespace-${cases.length}`,input:{request:{headers:{Origin:'http://localhost:8300',[key]:value},body:JSON.stringify(baseline)}}});
}
fs.writeFileSync(path.join(here,'json-boundaries.json'),JSON.stringify(cases,null,2)+'\n');
for (const [stem,fn] of [['native','nativeScenario'],['edge','scenario']]) {
  const original = fs.readFileSync(path.join(here,`${stem}-inputs.jsonl`),'utf8').trim();
  const extra=cases.map(({input})=>JSON.stringify({fn,args:[codec(stem==='native'?{kind:'http',...input}:input)]})).join('\n');
  fs.writeFileSync(path.join(here,`${stem}-json-inputs.jsonl`),original+'\n'+extra+'\n');
}
for (const [directory,stem] of [['server-rs','native'],['api-rs','api'],['functions-rs','functions']]) {
  const casesFile=path.join(root,'rust',directory,'cases.jsonl');
  const saved=path.join(here,`${stem}-cases-before-json.jsonl`);
  if (!fs.existsSync(saved)) fs.copyFileSync(casesFile,saved);
}
assert.ok(cases.length>100);
console.log(JSON.stringify({supplementary:cases.length, output:'native-json-inputs.jsonl, edge-json-inputs.jsonl'}));
