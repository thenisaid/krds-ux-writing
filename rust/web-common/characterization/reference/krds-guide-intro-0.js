
(function(){
  const sc=document.getElementById('sc');
  const stage=document.getElementById('stage');
  const slides=[...document.querySelectorAll('.slide')];
  const pbar=document.getElementById('pbar');
  const snum=document.getElementById('snum');
  const dotsEl=document.getElementById('dots');
  if(!sc||!stage||!pbar||!snum||!dotsEl||!slides.length)return;
  const total=slides.length;
  let cur=0,anim=false;

  /* dots */
  slides.forEach((_,i)=>{
    const d=document.createElement('button');
    d.type='button';
    d.className='dot'+(i===0?' active':'');
    d.setAttribute('aria-label',(i+1)+'번 슬라이드로 이동');
    d.setAttribute('aria-current',i===0?'true':'false');
    d.addEventListener('click',()=>goTo(i));
    dotsEl.appendChild(d);
  });

  /* scale */
  function scaleSlideStage(){
    const s=Math.min(window.innerWidth/1024,window.innerHeight/576);
    stage.style.transform=`scale(${s})`;
  }
  window.addEventListener('resize',scaleSlideStage);
  scaleSlideStage();

  /* dark slides (dots/num color) */
  const darkSlides=new Set([0,4,11]);
  function updateTheme(idx){
    [...dotsEl.children].forEach((d,i)=>{
      d.className='dot'+(darkSlides.has(idx)?'':' dark')+(i===idx?' active':'');
      d.setAttribute('aria-current',i===idx?'true':'false');
    });
    snum.className='slide-num'+(darkSlides.has(idx)?'':' dark');
  }

  function updateUI(){
    const pct=total>1?(cur/(total-1))*100:100;
    pbar.style.width=pct+'%';
    snum.textContent=String(cur+1).padStart(2,'0')+' / '+String(total).padStart(2,'0');
    updateTheme(cur);
  }

  /* build items per slide */
  function getBuilds(idx){return [...slides[idx].querySelectorAll('.b')];}
  function resetBuilds(idx){getBuilds(idx).forEach(el=>{el.classList.remove('shown');});}
  let buildIdx=-1;

  function showNextBuild(){
    const builds=getBuilds(cur);
    if(buildIdx<builds.length-1){
      buildIdx++;
      builds[buildIdx].classList.add('shown');
      return true;
    }
    return false;
  }
  function showAllBuilds(idx){getBuilds(idx).forEach(el=>el.classList.add('shown'));}

  function waitTr(ms=550){
    return new Promise(r=>{
      let done=false;
      let tid=null;
      function finish(){
        if(done)return;
        done=true;
        if(tid!==null)clearTimeout(tid);
        sc.removeEventListener('transitionend',h);
        r();
      }
      function h(e){
        if(e.target!==sc)return;
        finish();
      }
      sc.addEventListener('transitionend',h);
      tid=setTimeout(finish,ms+80);
    });
  }

  async function goTo(idx,showAll=false){
    if(idx<0||idx>=total)return;
    if(idx===cur){
      if(showAll)showAllBuilds(idx);
      return;
    }
    if(anim)return;
    anim=true;
    resetBuilds(cur);
    cur=idx;buildIdx=-1;
    await new Promise(r=>requestAnimationFrame(r));
    sc.style.transform=`translateX(-${idx*100}%)`;
    history.replaceState(null,'',`#slide-${idx+1}`);
    await waitTr();
    if(showAll)showAllBuilds(idx);
    updateUI();
    anim=false;
  }

  function next(){
    if(anim)return;
    if(showNextBuild())return;
    if(cur<total-1)goTo(cur+1);
  }
  function prev(){
    if(anim)return;
    if(cur>0)goTo(cur-1,true);
  }

  function isInteractiveTarget(target){
    if(!target||!target.tagName)return false;
    const tag=target.tagName.toUpperCase();
    return tag==='BUTTON'||tag==='A'||tag==='INPUT'||tag==='SELECT'||tag==='TEXTAREA'||tag==='SUMMARY'||target.isContentEditable===true;
  }

  document.addEventListener('keydown',e=>{
    if(isInteractiveTarget(e.target))return;
    switch(e.key){
      case 'ArrowRight':case 'ArrowDown':case ' ':e.preventDefault();next();break;
      case 'ArrowLeft':case 'ArrowUp':e.preventDefault();prev();break;
      case 'Home':e.preventDefault();goTo(0);break;
      case 'End':e.preventDefault();goTo(total-1,true);break;
    }
  });

  let sx=0;
  sc.addEventListener('pointerdown',e=>{sx=e.clientX;});
  sc.addEventListener('pointerup',e=>{const dx=e.clientX-sx;if(Math.abs(dx)>50)dx<0?next():prev();});

  window.addEventListener('hashchange',()=>{
    const m=location.hash.match(/slide-(\d+)/);
    if(m)goTo(+m[1]-1,true);
  });

  /* init */
  const initHash=location.hash.match(/slide-(\d+)/);
  if(initHash){cur=Math.max(0,Math.min(+initHash[1]-1,total-1));}
  sc.style.transition='none';
  sc.style.transform=`translateX(-${cur*100}%)`;
  requestAnimationFrame(()=>{ sc.style.transition=''; updateUI(); });

  /* show all builds on the initially selected slide */
  showAllBuilds(cur);
})();
