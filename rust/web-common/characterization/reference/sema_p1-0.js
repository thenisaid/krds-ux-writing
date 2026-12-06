
(function(){
const root=typeof window!=='undefined'?window:globalThis;
root.go=function(){};
root.goTo=function(){};
const wrapper=document.getElementById('wrapper');
const slides=document.querySelectorAll('.slide');
const counter=document.getElementById('counter');
const btnPrev=document.getElementById('btn-prev');
const btnNext=document.getElementById('btn-next');
const dotsEl=document.getElementById('dots');
if(!wrapper||!counter||!btnPrev||!btnNext||!dotsEl||!slides.length)return;
let cur=0;
slides.forEach((_,i)=>{
  const d=document.createElement('button');
  d.type='button';
  d.className='dot'+(i===0?' active':'');
  d.setAttribute('aria-label',(i+1)+'번 슬라이드로 이동');
  d.setAttribute('aria-current',i===0?'true':'false');
  d.onclick=()=>goTo(i);
  dotsEl.appendChild(d);
});
function scale(){
  const s=Math.min(window.innerWidth/960,window.innerHeight/596);
  const left=(window.innerWidth-960*s)/2;
  const top=(window.innerHeight-596*s)/2;
  wrapper.style.transform='scale('+s+')';
  wrapper.style.left=left+'px';
  wrapper.style.top=top+'px';
}
window.addEventListener('resize',scale);
scale();
function update(){
  counter.textContent=String(cur+1).padStart(2,'0')+' / '+String(slides.length).padStart(2,'0');
  btnPrev.disabled=cur===0;
  btnNext.disabled=cur===slides.length-1;
  dotsEl.querySelectorAll('.dot').forEach((d,i)=>{
    d.classList.toggle('active',i===cur);
    d.setAttribute('aria-current',i===cur?'true':'false');
  });
}
update();
function go(dir){goTo(cur+dir);}
function goTo(idx){
  if(idx<0||idx>=slides.length)return;
  slides[cur].classList.remove('active');
  cur=idx;
  slides[cur].classList.add('active');
  update();
}
function isInteractiveTarget(target){
  if(!target||!target.tagName)return false;
  const tag=target.tagName.toUpperCase();
  return tag==='BUTTON'||tag==='A'||tag==='INPUT'||tag==='SELECT'||tag==='TEXTAREA'||tag==='SUMMARY'||target.isContentEditable===true;
}
root.go=go;
root.goTo=goTo;
document.addEventListener('keydown',e=>{
  if(isInteractiveTarget(e.target))return;
  if(e.key==='ArrowRight'||e.key===' '){e.preventDefault();go(1);}
  if(e.key==='ArrowLeft'){e.preventDefault();go(-1);}
});
})();
