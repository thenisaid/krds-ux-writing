import fs from 'node:fs';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
import Extract from './api.js';
const here=path.dirname(fileURLToPath(import.meta.url));
const cases=[];
const add=(fn,...args)=>cases.push({fn,args});
const md=(rows,cat='행정 관습어')=>'### 2.1 행정어·전문용어 대체어 사전\n#### 카테고리 1. '+cat+'\n'+rows+'\n### 2.1 부록\n';
const realMd=fs.readFileSync(path.join(here,'source/principles.md'),'utf8');
const originalOutput=JSON.parse(fs.readFileSync(path.join(here,'source/jargon-dictionary.json'),'utf8'));
const originalBrowser=fs.readFileSync(path.join(here,'source/jargon-dictionary.js'),'utf8');
const e=(banned,alt='쉬운말',cat='행정 관습어',context)=>({banned,alt,cat,...(context===undefined?{}:{context})});

for(const text of [realMd,'','일반 문서',md('| 귀하 | 고객님 |'),'| 귀하 | 고객님 |\n'+md('| 행정어 | 쉬운말 |'),
  md('| 쓰지 마세요 | 대신 쓰세요 |\n| 금지어 | 대신 |\n| 쓰지마세요 | 대체 |\n|--:|:---|\n| |대체|\n|...|말|\n|**굵게**|말|\n|…|말|\n|**|말|\n|*귀하*|고객님|\n|귀하||'),
  md('|한 칸|\n|끝 구분 없음|대체\n|다음|쉬운말|맥락 😀|남는 열|'),
  md('|a\\|b|c|\n|테이블|쓰지 마세요|\n |들여쓰기|안 나옴|\n\t|들여쓰기|안 나옴|'),
  md('|정상|말|').replaceAll('\n','\r\n'),
  '\ufeff'+md('|BOM 앞|말|'),
  ' '+md('|첫 머리 공백|말|'),
  md('|첫째|말|')+'### 2.1 행정어\n#### 카테고리 2. 전문 용어\n|둘째|말|',
  '### 2.1 행정어\n####\n|원래 헤더 유지|말|',
  '### 2.1 행정어\n#### 카테고리 001.\n|빈 카테고리|말|',
  '### 2.1 행정어\n#### 카테고리 １. 알 수 없음\n|전각 숫자|말|',
  '### 2.1 행정어\n#### 카테고리 2. 모름\n|😀귀하|👨‍👩‍👧‍👦|\n###\t다음 절\n|다음|빠짐|'])add('parse',text);
for(const cat of ['행정 관습어','이중 부정','외래어 및 영문 용어','전문 용어','과도한 수식','명사 체인 남용','과도한 경어','알수없는특수범주','외래어 행정 관습어','#### 헤더','😀분류'])add('parse',md('|귀하|고객님|',cat));
for(const space of ['\t','\r','\u00a0','\u1680','\u2003','\u2028','\u2029','\u202f','\u205f','\u3000','\ufeff','\u0085']) {
  add('parse',md('|'+space+'귀하'+space+'|'+space+'고객님'+space+'|').replace('2.1 행정어','2.1'+space+'행정어'));
}

const groups=[[],[e('귀하')],[e('귀하'),e('귀하')],
 [e('~귀하','~고객'),e('귀하','고객님','전문 용어')],
 [e('a~b','AB'),e('ab','😀')],[e('ab','😀'),e('a~b','AB')],
 [e('공고문','AB','행정 관습어','X'),e('공고문','CD','전문 용어','더긴맥락')],
 [e('공고문','긴 설명'),e('공고문','A')],
 [e('공고문','AB','행정 관습어','CC'),e('공고문','XY','전문 용어','ZZ')],
 [e(' ~~귀하',' ~고객'),e('~귀하','고객님')],
 [e('가\u0000나','다'),e('가','나\u0000다')],
 [null,false,0,true,1,'귀하',[],{},e(''),e('~~~'),e('정상')],
 [e(1,2),e(true,false),e(['가','나'],['쉬운','말']),e({x:1},'객체')],
 [e('constructor'),e('__proto__'),e('toString')],
 [e('귀\t하','고객\n님'),e('귀 하','고객 님')],
 [e('순서1','짧다'),e('순서2'),e('순서1','아주 길고 자세한 설명'),e('순서3')],
 [e('😀','👨‍👩‍👧‍👦'),e('😀','abcdefg')],
 [e('a',{toString:1})],
 [e('한글',{nested:true},'카테고리',{context:true})]];
for(const entries of groups)add('mergeEntries',entries);
for(const space of ['\u00a0','\u0085','\ufeff','\u200b','\u2028'])add('mergeEntries',[e('귀'+space+'하','~고객'),e('귀 하','고객님')]);

for(const entries of groups.filter(g=>!g.some(x=>x?.alt?.toString===1))) {
 add('buildOutput',{entries,date:'2099-12-31'});
}
for(const existingOutput of [null,false,0,'',1,'문자',{},[],{version:7,source:null,note:false,generated:12},
 {version:'',source:'',note:'',generated:'원래 날짜',entries:[e('귀하')]},
 {version:'맞춤😀',source:'출처👨‍👩‍👧‍👦',note:'노트\r\n한글',generated:'2000-02-29',entries:[e('귀하')]},
 {generated:'보존 안 됨',entries:[{alt:'쉬운말',banned:'귀하',cat:'행정 관습어'}]},
 {generated:'보존 안 됨',entries:[e('귀하'),e('오래된 항목')]},
 {generated:null,entries:[e('귀하')]}])add('buildOutput',{entries:[e('귀하')],existingOutput,date:'2099-12-31'});
for(const date of [null,0,false,'',{'date':'문자 아님'},['2099-12-31']])add('buildOutput',{entries:[],date});
add('buildOutput',{entries:[]});
add('buildOutput',{entries:Extract.parse(realMd),existingOutput:originalOutput,date:'2099-12-31'});
for(const output of [null,false,0,'😀한글',[],{},originalOutput,{a:'\ud800',b:'\udfff'},{entries:[e('😀귀하','고객님')]}])add('buildBrowserBundle',output);

const opts={md:md('|귀하|고객님|맥락😀|'),date:'2099-12-31',outputPath:path.join(here,'effect/output.json'),browserOutputPath:path.join(here,'effect/output.js'),existingOutput:null,existingBrowserBundle:null};
const current=Extract.buildOutput({entries:Extract.parse(opts.md),date:opts.date});
const currentBundle=Extract.buildBrowserBundle(current);
for(const options of [opts,{...opts,dryRun:true},{...opts,dryRun:'false'},
 {...opts,existingOutput:current,existingBrowserBundle:currentBundle},
 {...opts,existingOutput:current,existingBrowserBundle:'옛 번들'},
 {...opts,existingBrowserBundle:currentBundle},
 {...opts,existingOutput:{...current,entries:[e('오래된 항목')]}},
 {...opts,writeErrorAt:1},{...opts,writeErrorAt:2},
 {...opts,md:''},{...opts,md:md('|빈대체||')},
 {...opts,md:realMd,existingOutput:originalOutput,existingBrowserBundle:originalBrowser},
 {...opts,md:realMd,dryRun:true,existingOutput:null},
 {...opts,outputPath:'경로😀.json',browserOutputPath:'경로한글.js'},
 {...opts,existingOutput:false}, {...opts,existingOutput:0},
 {...opts,existingOutput:{...current,version:'',generated:'옛날😀'}}])add('runExtractCase',options);

const files=[];
const fileAdd=(name,fileData,runs=[[]])=>{
 const input={root:path.join(here,'file-cases',name),files:fileData,runs};
 add('runExtractFileCase',input); files.push(input);
};
fileAdd('new',{ 'principles.md':{text:opts.md}},[[],[],['--dry-run'],['--unknown','--version']]);
fileAdd('dry-run',{'principles.md':{text:opts.md}},[['--dry-run'],['--dry-run','--dry-run']]);
fileAdd('real-current',{'principles.md':{text:realMd},'jargon-dictionary.json':{text:JSON.stringify(originalOutput,null,2)},'jargon-dictionary.js':{text:originalBrowser}},[[],[],['--dry-run']]);
fileAdd('real-new',{'principles.md':{text:realMd}},[[],[]]);
fileAdd('corrupt-json',{'principles.md':{text:opts.md},'jargon-dictionary.json':{text:'{유효하지 않음}'},'jargon-dictionary.js':{text:'옛번들'}},[[],[]]);
fileAdd('bom-json',{'principles.md':{text:opts.md},'jargon-dictionary.json':{text:'\ufeff'+JSON.stringify(current)},'jargon-dictionary.js':{text:currentBundle}},[[],[]]);
fileAdd('compact-json',{'principles.md':{text:opts.md},'jargon-dictionary.json':{text:JSON.stringify(current)+'\r\n'},'jargon-dictionary.js':{text:currentBundle}},[[],[]]);
fileAdd('stale',{'principles.md':{text:opts.md},'jargon-dictionary.json':{text:JSON.stringify({...current,version:'2.0.0',note:'보존😀',entries:[e('지난 항목')]})},'jargon-dictionary.js':{text:'old'}},[[],[]]);
fileAdd('no-md',{},[[],['--dry-run']]);
fileAdd('md-directory',{'principles.md':{kind:'directory'}});
fileAdd('json-directory',{'principles.md':{text:opts.md},'jargon-dictionary.json':{kind:'directory'}});
fileAdd('browser-directory',{'principles.md':{text:opts.md},'jargon-dictionary.js':{kind:'directory'}});
fileAdd('dry-directory',{'principles.md':{text:opts.md},'jargon-dictionary.json':{kind:'directory'},'jargon-dictionary.js':{kind:'directory'}},[['--dry-run']]);
fileAdd('json-dangling-link',{'principles.md':{text:opts.md},'jargon-dictionary.json':{kind:'symlink',target:'missing-parent/file.json'}});
fileAdd('browser-dangling-link',{'principles.md':{text:opts.md},'jargon-dictionary.js':{kind:'symlink',target:'missing-parent/file.js'}});
fileAdd('invalid-utf8-md',{'principles.md':{base64:Buffer.concat([Buffer.from('### 2.1 행정어\n#### 카테고리 1. 행정 관습어\n|'),Buffer.from([0xff,0xed,0xa0,0x80]),Buffer.from('|😀대체|\n')]).toString('base64')}},[[],[]]);
fileAdd('empty-section',{'principles.md':{text:'문서😀\n'}},[[],[]]);
fileAdd('empty-string-json',{'principles.md':{text:opts.md},'jargon-dictionary.json':{text:'""'}},[[],[]]);
fileAdd('literal-markers',{'principles.md':{text:opts.md},'jargon-dictionary.json':{text:JSON.stringify({...current,extra:[{$bigint:'3'},{$date:'2000-01-01'},{$undefined:true},{$utf16:[55296]},{$object16:[]}]})},'jargon-dictionary.js':{text:'옛 번들'}},[[],[]]);
fileAdd('lone-json-key',{'principles.md':{text:opts.md},'jargon-dictionary.json':{text:'{"\\ud800":"\\udfff","version":"한글😀","entries":[]}'}},[[],[]]);
fileAdd('overflow-order',{'principles.md':{text:opts.md},'jargon-dictionary.json':{text:'{"10":-0,"2":1e999,"version":1e999,"source":null,"entries":[]}'}},[[],[]]);
fileAdd('md-link-loop',{'principles.md':{kind:'symlink',target:'principles.md'}});
fileAdd('json-link-loop',{'principles.md':{text:opts.md},'jargon-dictionary.json':{kind:'symlink',target:'jargon-dictionary.json'}});
fileAdd('browser-link-loop',{'principles.md':{text:opts.md},'jargon-dictionary.js':{kind:'symlink',target:'jargon-dictionary.js'}});

const readRoot=path.join(here,'read-fixtures');
fs.mkdirSync(readRoot,{recursive:true});
fs.mkdirSync(path.join(readRoot,'directory'),{recursive:true});
fs.writeFileSync(path.join(readRoot,'invalid.json'),'{ not valid json }');
fs.writeFileSync(path.join(readRoot,'text.txt'),'한글😀\ufeff\r\n');
for(const [jsonName,browserName] of [['invalid.json','text.txt'],['directory','directory'],['missing.json','missing.txt']]) {
 add('runExtractCase',{md:opts.md,date:opts.date,outputPath:path.join(readRoot,jsonName),browserOutputPath:path.join(readRoot,browserName)});
}
function encode(value) {
 if(typeof value==='string' && !value.isWellFormed())return {$utf16:Array.from({length:value.length},(_,i)=>value.charCodeAt(i))};
 if(Array.isArray(value))return value.map(encode);
 if(value && typeof value==='object')return Object.fromEntries(Object.entries(value).map(([key,item])=>[key,encode(item)]));
 return value;
}
fs.writeFileSync(path.join(here,'inputs.jsonl'),cases.filter(c=>c.fn!=='runExtractFileCase').map(x=>JSON.stringify(encode(x))).join('\n')+'\n');
fs.writeFileSync(path.join(here,'file-inputs.jsonl'),cases.filter(c=>c.fn==='runExtractFileCase').map(x=>JSON.stringify(encode(x))).join('\n')+'\n');
fs.writeFileSync(path.join(here,'file-inputs.json'),JSON.stringify(files,null,2)+'\n');
console.log(`${cases.length} explicit cases, ${files.length} filesystem scenarios`);
