import fs from 'node:fs';
const inputs=[];
const add = input => inputs.push({fn:'scenario',args:[input]});
const call=(tool,fn,...args)=>add({tool,fn,args});
const issue=(cat,match,line=1,col=1)=>({severity:'error',category:cat,match,line,col,suggestion:'→ 대체 😀'});
const lint=issues=>JSON.stringify({issues,summary:{errors:issues.filter(i=>i.severity==='error').length,warnings:0},score:80});
for(const text of ['',null,'undefined','{','[1,]','not-json','{"issues":[]}','null','1','{}','{"summary":{"errors":0,"warnings":0},"issues":[]}','{"summary":{"errors":1,"warnings":0},"issues":[]}']) {
  for(const exit of [null,0,1,2]) call('lint-delta','parseLintResult',text,exit);
}
for(const [base,pr] of [[[],[]],[[],[issue('A','귀하')]],[[issue('A','귀하')],[issue('A','귀하',5)]],[[issue('A','귀하'),issue('A','귀하')],[issue('A','귀하'),issue('B','금일')]],[[issue('A','귀하')],[]],[[issue('A','귀하')],[issue('A','귀하'),issue('A','귀하',7,2)]]]) {
  call('lint-delta','diffErrors',base,pr);
  call('lint-delta','evaluate',{baseText:lint(base),prText:lint(pr),baseExit:base.length?1:0,prExit:pr.length?1:0});
}
for(const text of ['귀하` |\n😀','a\rb','',null]) {
  call('lint-delta','formatDetail',text,{status:'FAIL',reason:'JSON|오류\n내용'});
  call('lint-delta','formatDetail',text,{status:'OK',newErrors:17,existingErrors:2,newIssues:Array.from({length:17},(_,i)=>issue('행정|관습어','귀하`😀',i+1))});
}
for(const argv of [[],['--bad'],['--pr'],['--pr','pr.json','--new-file'],['--pr','pr.json','--base','base.json','--pr-exit','1','--base-exit','0','--md-out','report.md','--file','한글|😀.md']]) add({tool:'lint-delta',argv,files:{'pr.json':lint([issue('행정 관습어','귀하')]),'base.json':lint([])}});
for(const line of ['',',','a,b,c','"a,b","c"','"a""b",😀,한글','"unterminated,quoted',' a , b ','"",']) call('fetch-mcst-terms','parseCsvLine',line);
for(const text of ['','a,b\n1,2\n',' a , b\r\n 1 , 2 \r\n3\n','a,a,__proto__\n1,2,ignore\n']) call('fetch-mcst-terms','parseCsv',text);
const csv='단어_용어,이표기_오표기,대안어(안)\n귀하,,당신\n금일,,오늘\n금일,,오늘\n세무신고,신고,세금 신고\n소비자,,사용자\n비자,,체류허가\n';
const dict=JSON.stringify({entries:[{banned:'귀하'},{banned:'신고'},{banned:''}]});
add({tool:'fetch-mcst-terms',files:{'research/raw/mcst-easy-terms.csv':csv,'jargon-dictionary.json':dict}});
for(const download of [{body:csv},{status:503},{error:'mock connection failed'},{streamError:'mock stream failed'},{status:302,location:'https://example.invalid/redirect'}]) add({tool:'fetch-mcst-terms',argv:['--refresh'],download,files:{'jargon-dictionary.json':dict}});
const candidates={sourceUrl:'https://example.invalid/원본',fetchedAt:'2026-12-04',candidates:[{banned:'소비자',alt:'사용자'},{banned:'비자',alt:'체류 허가'},{banned:'신고전주의',alt:'고전 양식'},{banned:'신고',alt:'신청\n 등록'},{banned:'정부24 납부',alt:'세금 납부'},{banned:'😀',alt:'이모지'}]};
add({tool:'score-mcst-candidates',files:{'research/mcst-terms-candidates.json':JSON.stringify(candidates)}});
add({tool:'score-mcst-candidates',files:{}});
const review='- [x] 비자 → 체류 허가 | 공통  <!-- 근거: 비자 -->\n- [X] 귀하 → 당신 | 정부24\n- [x] 비자 → 중복 | 공통\n- [ ] 금일 → 오늘 | 공통\n- [x] 금일 → 오늘 | 공통  ✅ 반영됨 2026-01-01\n';
for(const text of ['',review,'- [x] 😀 → 이모지 | 화면\n- [x] 잘못된 항목\n']) call('apply-mcst-approved','parseReview',text);
for(const lines of [[],['#### 카테고리 3. 외래어·전문 용어'],['#### 카테고리 3. 외래어·전문 용어','| 쓰지 마세요 | 대신 쓰세요 | 맥락 |','|---|---|---|','| 귀하 | 당신 | 공통 |','','다음 절']]) call('apply-mcst-approved','findCategory3TableRange',lines);
add({tool:'apply-mcst-approved',files:{}});
add({tool:'apply-mcst-approved',files:{'research/mcst-terms-review.md':''}});
add({tool:'apply-mcst-approved',files:{'research/mcst-terms-review.md':review,'jargon-dictionary.json':dict,'principles.md':'#### 카테고리 3. 외래어·전문 용어\n| 쓰지 마세요 | 대신 쓰세요 | 맥락 |\n|---|---|---|\n| 귀하 | 당신 | 공통 |\n\n다음 절\n'}});
fs.writeFileSync(new URL('./inputs.jsonl',import.meta.url),inputs.map(JSON.stringify).join('\n')+'\n');
