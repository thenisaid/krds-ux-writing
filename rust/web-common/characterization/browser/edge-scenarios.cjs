// Verification only. Explicit UTF16 units avoid doubly escaped source literals.
const base = require('./scenarios.cjs');
const high = String.fromCharCode(0xd800), low = String.fromCharCode(0xdc00);
const js = (code, delay = 40) => ({action:'js', code, delay});
const click = selector => ({action:'click',selector});
const input = (selector,value) => ({action:'input',selector,value});
function from(name, original, steps, config = {}, extra = {}) {
 const old = base.find(s => s.name === original);
 return {...old, name, steps, config:{...old.config,...config}, directActions:true,...extra};
}
module.exports = [
 from('prompt-surrogate-dom', 'prompt-library', [
  js('document.getElementById("prompt-01").textContent="한국"+String.fromCharCode(0xd800)+" � "+String.fromCharCode(0xdc00)+"😀"'),
  click('.pl-copy-btn'),
  js('Object.defineProperty(navigator,"clipboard",{configurable:true,value:undefined})'),
  click('.pl-copy-btn'), js('void 0',2100)
 ]),
 from('seminar-surrogate-dom', 'before-after', [
  js('const p=document.querySelector(".pair");p.dataset.context="한국"+String.fromCharCode(0xd800)+"😀";p.querySelector(".ba-card.before .ba-text").innerHTML="전"+String.fromCharCode(0xdc00)+"😀 <mark class=\\"diff\\">한국</mark>"'),
  click('#seminarBtn'), {action:'key',selector:'body',key:'ArrowRight'},
  {action:'key',selector:'body',key:'Escape'}
 ]),
 from('lint-surrogate-values', 'before-after', [input('#lintInput','한국'+high+'😀'+low),click('#lintRunBtn')],{
  lintMode:'custom',lintResult:{issues:[{severity:'error',category:'한국'+high,match:'😀'+low,message:'메시지'+high,suggestion:'<개선>'+low}],summary:{errors:1,warnings:0,infos:0},score:'90'}
 }),
 from('lint-surrogate-engine', 'before-after', [
  input('#lintInput','귀하'+high+'😀께서는'),click('#lintRunBtn'),
  input('#lintInput','${이름'+low+'} 신청 시 제출하여 주시기 바랍니다.'),click('#lintRunBtn')
 ]),
 from('base-surrogate-values', 'index', [
  js('const value="/krds-ux-writing/한국"+String.fromCharCode(0xd800)+"?q="+String.fromCharCode(0xdc00)+"#😀";window.__fixtureApiResults=["buildSitePath","toSiteRelativePath","stripDeploymentPrefix","normalizeSitePath"].map(name=>[name,KRDSBasePath[name](value)])')
 ]),
 from('ontology-surrogate-request', 'ontology', [
  js('const fetch0=window.fetch;window.fetch=function(...args){window.__fixtureApiResults={url:args[0],body:JSON.parse(args[1].body)};return fetch0.apply(this,args)}'),
  input('#question','한국'+high+'😀'+low+' 질문'),click('#askBtn'),js('void 0',450)
 ]),
 from('graph-wheel-geometry', 'graph-source', [
  js('network.setOptions({physics:{enabled:false}});network.focus("term:113:가산세",{scale:2,animation:false});window.__fixtureApiResults={scale:network.getScale(),view:network.getViewPosition()}'),
  js('const canvas=document.querySelector("#graph canvas"),r=canvas.getBoundingClientRect();canvas.dispatchEvent(new WheelEvent("wheel",{deltaY:-100,clientX:r.left+150,clientY:r.top+200,bubbles:true,cancelable:true}));window.__fixtureApiResults={scale:network.getScale(),view:network.getViewPosition()}'),
  js('const canvas=document.querySelector("#graph canvas"),r=canvas.getBoundingClientRect();canvas.dispatchEvent(new WheelEvent("wheel",{deltaY:100,clientX:r.left+150,clientY:r.top+200,bubbles:true,cancelable:true}));window.__fixtureApiResults={scale:network.getScale(),view:network.getViewPosition()}')
 ],{graphSource:true,graphLayoutSeed:true},{settle:1800}),
 from('guide-initial-clamp', 'guide-deep-link', [{action:'key',selector:'body',key:'Home'}], {}, {file:'krds-guide-intro.html?initial-clamp=1#slide-999'}),
 from('guide-hash-boundary-context', 'guide-intro', [
  js('location.hash="#slide-3"',750),js('location.hash="#slide-999"',750),
  {action:'key',selector:'body',key:'Home'}
 ], {}, {file:'krds-guide-intro.html?hash-context=1'}),
 ...[
  ['issue-null', '{issues:[null],summary:{errors:1,warnings:0,infos:0},score:80}'],
  ['issue-primitives', '{issues:[true,23,"한국😀"],summary:{errors:0,warnings:0,infos:3},score:79.999}'],
  ['summary-invalid', '{issues:[],summary:{errors:"1",warnings:0,infos:0},score:100}'],
  ['result-null', 'null'],
  ['score-missing', '{issues:[],summary:{errors:0,warnings:0,infos:0}}'],
  ['score-nan', '{issues:[],summary:{errors:NaN,warnings:Infinity,infos:-Infinity},score:NaN}'],
  ['score-object', '{issues:[],summary:{errors:0,warnings:0,infos:0},score:{valueOf(){return 80},toString(){return "한국😀"}}}'],
  ['severity-getter-error', '{issues:[{get severity(){throw new RangeError("한국😀 getter failed")}}],summary:{errors:1,warnings:0,infos:0},score:80}'],
  ['summary-getter-error', '{issues:[],get summary(){throw new TypeError("한국😀 summary failed")},score:80}'],
  ['sparse-issues', '{issues:new Array(2),summary:{errors:0,warnings:0,infos:0},score:100}'],
 ].map(([name,value])=>from('lint-boundary-'+name,'before-after',[
  js('window.__lintResult='+value),input('#lintInput','한국😀'),click('#lintRunBtn')
 ],{lintMode:'custom',lintResult:{issues:[],summary:{errors:0,warnings:0,infos:0},score:100}})),
 ...['demo','guide-intro'].map(name=>from(name+'-pointer-swipe',name,[
  js('const e=document.getElementById("'+(name==='demo'?'slide-container':'sc')+'");e.dispatchEvent(new PointerEvent("pointerdown",{clientX:600,bubbles:true}));e.dispatchEvent(new PointerEvent("pointerup",{clientX:200,bubbles:true}))',750),
  js('const e=document.getElementById("'+(name==='demo'?'slide-container':'sc')+'");e.dispatchEvent(new PointerEvent("pointerdown",{clientX:200,bubbles:true}));e.dispatchEvent(new PointerEvent("pointerup",{clientX:600,bubbles:true}))',750)
 ]))
];
