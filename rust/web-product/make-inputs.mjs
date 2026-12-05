// Additional real inputs for reference-only bridge records.
import fs from 'node:fs';
const save=(unit,cases,root='web-product')=>fs.writeFileSync(`rust/${root}/characterization/${unit}/inputs.jsonl`,cases.map(v=>JSON.stringify({fn:'characterize',args:[JSON.stringify(v)]})).join('\n')+'\n');
const modes=['guide-draft','rewrite','message-pack','tone-adjust','derivative-guide','unknown',''];
const generator=[];
for(const mode of modes) for(const name of ['서울시😀','<기관>&"\'','']) {
  generator.push({fn:'getOutputHeading',args:[name,mode]},{fn:'getFallbackMarkdown',args:[name,mode]});
}
for(const mode of modes) for(const type of ['지방자치단체','교육기관','😀없는유형'])generator.push({fn:'getModeSamples',args:[mode,type]});
for(const source of ['', '한글😀<>&"\'', '# 제목\n🚫 귀하\n✅ 개선: 확인해 주세요\n- 원문: 상기\n```js\n귀하\n```\n| 원문 | 신청자 | 무번역 |', '| Before | after |\n|---|---|\n| 원문 |\n||\n| 항목 | 좋은 문장 | 설명 |', '샘플 텍스트 10: 귀하\n원문 텍스트 2: 상기\n**구조:** 상황\n추천 문안: 다시 확인해 주세요', '```미완성\n새 내용', '\u0085한글\u0085\n\uFEFF좋은 문장\uFEFF'])generator.push({fn:'extractReviewText',args:[source]},{fn:'escapeHtml',args:[source]});
for(const source of ['', '가'.repeat(72),'가'.repeat(73),'😀'.repeat(37)+'! 한 문장','가'.repeat(74)+'.'+ '한'.repeat(75),'a\u0085b'.repeat(30)])generator.push({fn:'countLongSentences',args:[source]});
for(const source of ['확인해 주세요','아무 말도 없음','😀 환영합니다!','상황\n이유\n다음 행동','다시\n확인해 주세요'])for(const mode of ['guide-draft','rewrite'])for(const types of [[],['admin-jargon'],['noun-chain','double-passive','subjective-adverb'],['excessive-honorific'],['standalone-error-retry']])generator.push({fn:'evaluateQualityGates',args:[{issues:types.map(type=>({type}))},source,mode]});
for(const line of ['',': keepalive','data:{"type":"done"}','  data: {"text":"한글😀"}\r','data:  null','event: chunk','\u0085data:{}','data: [DONE]'])generator.push({fn:'getSseDataPayload',args:[line]});
save('generator',generator);
const lint=[];
for(const s of ['', '→ 신청자 / 사용자','→ 신청자(민원, 신청) / 담당자','기록{이름/번호}, 항목','→ 서울 [시, 군]','한글😀<>&"\''])lint.push({fn:'pickPrimarySuggestion',args:[s]},{fn:'escapeHtml',args:[s]},{fn:'escapeAttr',args:[s]});
for(const s of ['서울','기록','시민','신청자','😀abc','한글 😀'])for(const p of ['으로','로','가','이','은','는','과','와','를','을',''])lint.push({fn:'correctParticleForReplacement',args:[s,p]});
for(const source of ['😀귀하가 신청합니다.','귀하가\n귀하를 확인합니다.','귀하귀하로','귀하와 본인이 신청합니다.','<script> 귀하 & 상기']) {
  const at=source.indexOf('귀하');const prefix=source.slice(0,at);const line=prefix.split('\n').length;const col=prefix.split('\n').at(-1).length+1;
  const issue={type:'admin-jargon',line,col,match:'귀하',suggestion:'→ 신청자 / 사용자',severity:'warning',message:'"귀하"는 시민 언어로',category:'행정어'};
  lint.push({fn:'renderImproved',args:[source,[issue]]},{fn:'renderHighlight',args:[source,[issue, {...issue,col:col+1}]]},{fn:'readTrailingParticle',args:[source,at+2]});
}
lint.push({fn:'renderImproved',args:['변경된 문구',[{type:'admin-jargon',line:1,col:1,match:'귀하',suggestion:'→ 신청자'}]]},{fn:'renderImproved',args:['한글😀',[]]},{fn:'renderHighlight',args:['한글😀',[]]});
for(const result of [null,{}, {score:100,summary:{errors:0,warnings:0,infos:0},issues:[]}, {score:42,summary:{errors:1,warnings:2,infos:3},issues:[{severity:'warning',line:2,col:4,category:'행정어😀',message:'"귀하"입니다.',match:'귀하',suggestion:'신청자'}]}])lint.push({fn:'buildCliFallback',args:[result]});
for(const list of [[],[null,{},'문자'],[{fullText:'한글😀',score:88,issueCount:2}],[{fullText:'기한',savedAt:10,score:'88',issueCount:'2'},{fullText:'삭제',savedAt:9}],[{fullText:'미래😀',savedAt:99999999999,text:'미리 보기'}],[{fullText:'빈 값',savedAt:null}]])lint.push({fn:'readHistory',args:[list,2592000010]});
save('lint',lint);
const popup=[];
for(const source of ['한글😀<>&"\'','CTA cta Cta','ſs Kk İi','[상황] + . * ?','', '신청하기 버튼'])for(const q of ['','한글','cta','s','k','[상황]','.','😀'])popup.push({fn:'highlight',args:[source,q]});
for(const q of ['버튼','CTA','네트워크','필수','i18n','😀없음','  안내  ',''])popup.push({fn:'search',args:[q]});
popup.push({fn:'routes',args:[]});save('popup',popup,'extension');
const offline=[];
const issue={severity:'warning',line:2,col:4,category:'행정어😀',message:'"귀하"를 바꾸세요 <&>',match:'귀하',suggestion:'→ 신청자'};
const exemption={term:'귀하',agencyName:'서울시😀',rationale:'법정 서식 승인 <&>',approver:'홍길동',reviewDate:'2026-12-31'};
for(const all of [[],[issue],[issue,{...issue,severity:'error',suggestion:''},{...issue,severity:'info',match:'__proto__'}]])for(const exceptions of [[],[exemption]])offline.push({fn:'renderResult',args:[{score:62,issues:all,summary:{total:all.length}}],exceptions});
for(const message of ['검사할 문구를 입력하세요.','한글😀 <script> & "'])offline.push({fn:'renderEmpty',args:[message]});
for(const result of [{valid:true,data:{agencyName:'서울시😀',version:'1.0',entries:[exemption]}},{valid:false,errors:['유효한 JSON 형식이 아닙니다.','검증 실패 <&>😀']}])offline.push({fn:'renderRulePackStatus',args:[result]});
save('offline',offline);
console.log(`Reference cases: generator=${generator.length}, lint=${lint.length}, popup=${popup.length}`);
