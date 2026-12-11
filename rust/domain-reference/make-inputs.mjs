import fs from 'node:fs';
import {createOriginalLint} from './original-factories.js';
const dictionary=JSON.parse(fs.readFileSync(new URL('./assets/jargon-dictionary.json',import.meta.url),'utf8'));
const engine=createOriginalLint(dictionary);
const inputs=[];
const add=(fn,...args)=>inputs.push({fn,args});
const texts=[
  '',null,404,false,[],{},'😀귀하\r\n🙂명일까지 제출해 주세요.',
  '처리가 되어지다. ERROR 404 ※ 다시 시도해 주세요.',
  '육아휴직 급여 신청하기. 급여. 이슈 아카이브 아카이브',
  '추가 세금(가산세) 가산세. 근로소득 확인서(원천징수영수증) 원천징수',
  '<script>😀귀하\n※</script >귀하 <!--귀하--> <style>귀하</style > 귀하',
  '<!-->귀하 <!--->귀하 <!--닫히지 않음 귀하',
  '<DIV DATA-LINT-IGNORE="이유">귀하<div>귀하</div></DIV> 귀하',
  '<div data-lint-ignore>귀하<div>귀하</div>귀하</div>귀하',
  '<div data-lint-ignore>귀하 <br data-lint-ignore>귀하',
  '```js\r\n귀하\r\n````\r\n귀하',
  '> ```\n> 귀하\n> ````\n귀하',
  '- ~~~\n귀하\n~~~~\n귀하',
  '``귀하 ` 명일까지`` 귀하',
  '``TODO``` 귀하\n귀하',
  '파일 업로드에 실패했습니다. 인증 연결이 끊겼습니다. [간편인증으로 다시 시도하기]',
  '| 실패했습니다. | 다시 시도해 주세요. |',
  '<td>실패했습니다.</td><td>다시 시도해 주세요.</td>',
  '빠르게 처리하려면 신청해 주세요. 빠르게. 빠른 처리',
  'CASE 12 CASE 묶음 CASE 번호 CASE 시작점 CASE입니다 SHOWCASE JSON JSONL COMING SOON',
  'ſYSTEM KOREA İSTANBUL ١ ERROR\u00a0503\u2028ERROR 123\uFEFF다시 시도해 주세요.',
  '공공기관정보시스템사용자등록절차에 대한 안내를 제공합니다. 신청/이수 바로가기> 입력하세요!!',
];
for(const text of texts)for(const options of [null,{}, {checkAdminJargon:false},{checkPatterns:false},{minSeverity:'error'},{minSeverity:'warning'},{minSeverity:'info'},{minSeverity:'unknown'}])add('lint',text,options);
for(const entry of dictionary.entries) {
  let text=entry.banned.replaceAll('~','').replace(/\[[^\]]+\]/g,label=> /금액|요금|세액|가격|금전/.test(label)?'50,000원':/기간|기한|일정|시점|날짜/.test(label)?'30일':/이름|명칭|기관|대상/.test(label)?'홍길동':'404');
  add('lint','😀'+text+'\n'+text,{});
  add('isSimpleReplacement',entry.alt);
}
for(const agency of ['hometax','efamily','jeongbu24','unknown','toString','__proto__',null])add('lint','😀가산세 원천징수는 세액공제 가족관계등록예규 등록 선례 친족관계증명 연계 서비스',{agency});
for(const value of [null,false,0,1,'','고객님','😀'.repeat(10),'😀'.repeat(11),'이용, 안내','a/b','a+b','a—b','a(b)','줄\n바꿈','\r','[대안]',[],{}])add('isSimpleReplacement',value);
for(const dict of [null,{}, {entries:[]},{entries:[null,1,{}, {banned:'',alt:'대안',cat:'분류'},{banned:'~귀하~',alt:'~고객님~',cat:' 사용자 '},{banned:'귀하',alt:'두 번째',cat:'중복'}]},
 {entries:[{banned:'죄송합니다',alt:'커스텀',cat:'커스텀'},{banned:'처리 기간: [기간]',alt:'확인',cat:'기간'},{banned:'납부 금액: [금액]',alt:'확인',cat:'금액'},{banned:'신청인: [이름]',alt:'확인',cat:'이름'},{banned:'오류 코드: [코드]',alt:'확인',cat:'코드'}]},
 {entries:1},{entries:'x'},{entries:{}}])add('lintWithDictionary','😀귀하 죄송합니다 처리 기간: 2026.01~2027.02 납부 금액: 50,000원 신청인: 홍길동 오류 코드: 404',{},dict);
const entry={term:'귀하',agencyName:'테스트기관',rationale:'법령 승인 😀',approver:'홍길동',approvedDate:'2026-01-01',reviewDate:'2026-06-01'};
const pack={agencyName:'기관',version:'1.0',entries:[entry]};
const validate=data=>add('validateRulePack',JSON.stringify(data));
for(const value of [null,[],{},true,1,'', 'not JSON','{"agencyName":',JSON.stringify(pack)])add('validateRulePack',value);
for(const field of ['term','agencyName','rationale','approver'])for(const value of ['',null,1,'😀'.repeat(field==='rationale'?250:25),'😀'.repeat(field==='rationale'?251:26)])validate({...pack,entries:[{...entry,[field]:value}]});
for(const date of ['0000-01-01','0001-01-01','0099-01-01','0100-01-01','1900-02-29','2000-02-29','2024-02-29','2026-02-29','2026-13-01','2026-00-01','2026-01-00','9999-12-31','２０２６-０１-０１'])validate({...pack,entries:[{...entry,approvedDate:date,reviewDate:date}]});
validate({...pack,entries:[{},null,[],{...entry,term:'__proto__'},{...entry,term:'__proto__'},{...entry,term:'귀하'},entry]});
validate({...pack,entries:Array.from({length:500},(_,i)=>({...entry,term:'항목'+i}))});
validate({...pack,entries:Array.from({length:501},(_,i)=>({...entry,term:'항목'+i}))});
for(const size of [102399,102400,102401])add('validateRulePack',JSON.stringify(pack).padEnd(size,' '));
for(const value of [null,[],{},1,false,'문자',{$undefined:true}])add('isPlainObject',value);
for(const minSeverity of [['error'],['warning'],['info'],{}, {toString:1},0,false])add('lint','귀하 ※ 공공기관정보시스템사용자등록처리규정이',{minSeverity});
for(const severity of [['warning'],['error'],'constructor','toString','__proto__',{toString:1}])add('formatCLI',{issues:[{severity,line:1,col:1,category:'예시',message:'😀',suggestion:'대안'}],summary:{total:1,errors:0,warnings:1,infos:0},score:50});
add('lintWithDictionary','코드: 😀', {checkPatterns:false}, {entries:[{banned:'코드: [코드]',alt:'확인',cat:'예시'}]});
add('lint','<div data-lint-ignore><span data-lint-ignore>귀하</div>귀하</span>😀귀하',{});
add('getJargonDictionary');
for(const text of ['귀하','정보시스템사용자등록처리규정이','귀하 ※ 간편한',''])add('formatCLI',engine.lint(text));
add('formatCLI',{issues:[{severity:'other',line:1,col:3,category:'테스트',message:'😀',suggestion:'→ 대안'}],summary:{total:1,errors:0,warnings:0,infos:0},score:90});
let seed=71239;const random=()=>{seed=(Math.imul(seed,1664525)+1013904223)>>>0;return seed/2**32;};
const segments=['귀하','원천징수영수증','가산세','ERROR 404','CASE','😀','\u2028','\uFEFF','다시 시도해 주세요.','실패했습니다.','|','<td>','</td>','\n','빠르게','처리하려면','```','~','!', ' '];
for(let i=0;i<250;i++){let text='';for(let j=0,n=1+Math.floor(random()*12);j<n;j++)text+=segments[Math.floor(random()*segments.length)];add('lint',text,{agency:['hometax','efamily','jeongbu24',null][i%4]});}
fs.writeFileSync(new URL('./inputs.jsonl',import.meta.url),inputs.map(x=>JSON.stringify(x)).join('\n')+'\n');
console.log(inputs.length+' real/boundary inputs');
