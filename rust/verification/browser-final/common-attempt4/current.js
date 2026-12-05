(async()=>{
 const mode="rust",spec={"name":"sema-p1-direct","file":"sema_p1.html","selectors":[".slide-stage","#slide-container",".slide",".build-item","#help-overlay","#help-box","#stage","#sc",".b","#pbar","#snum",".dot","#wrapper","#counter","#btn-prev","#btn-next"],"steps":[{"action":"key","selector":"body","key":"ArrowRight"},{"action":"click","selector":".dot","index":3},{"action":"click","selector":"#btn-prev","index":0},{"action":"key","selector":"#btn-next","key":"ArrowRight"},{"action":"js","code":"window.goTo(-1)","delay":0},{"action":"js","code":"window.goTo(100000)","delay":0},{"action":"js","code":"window.goTo('1')","delay":0},{"action":"js","code":"window.go(1)","delay":0},{"action":"js","code":"window.goTo(0)","delay":0}],"config":{},"directActions":true};
 const directActions=[null,null,null,null,()=>{window.goTo(-1)
},()=>{window.goTo(100000)
},()=>{window.goTo('1')
},()=>{window.go(1)
},()=>{window.goTo(0)
}];
 for(let i=0;mode==='rust'&&!window.__fixtureRustReady&&i<100;i++)await new Promise(r=>setTimeout(r,30));
 if(mode==='rust'&&!window.__fixtureRustReady)throw new Error('WASM initialization did not finish');
 const sleep=ms=>new Promise(r=>setTimeout(r,ms));
 const sel=(selector,index=0)=>document.querySelectorAll(selector)[index];
 const states=[],events=[];
 function state(label){let result={label,theme:document.documentElement.getAttribute('data-theme'),themeStorage:localStorage.getItem('krds-theme'),lnbStorage:sessionStorage.getItem('krds-lnb-open'),hash:location.hash,focus:document.activeElement?.id||document.activeElement?.tagName,bodyStyle:document.body.getAttribute('style'),errors:window.__errors.slice(),copy:window.__copyRequests.slice(),fallback:window.__fallbackRequests.slice(),events:events.slice(),api:window.__fixtureApiResults,elements:{}};
 for(const selector of spec.selectors){result.elements[selector]=[...document.querySelectorAll(selector)].map(el=>({attrs:Object.fromEntries([...el.attributes].map(a=>[a.name,a.value]).sort((a,b)=>a[0].localeCompare(b[0]))),text:el.textContent,html:['#dictBody tr','.arc-issue-grid','#seminarSlide','#lintResults','#dAgencyBar','#dNeighbors','#behaviorCards'].includes(selector)?el.innerHTML:undefined,value:'value'in el?el.value:undefined,disabled:'disabled'in el?el.disabled:undefined}));}
 if(spec.network){const n=typeof network==='undefined'?window.network:network;result.network=n?{selected:n.getSelectedNodes?.(),connected:n.getSelectedNodes?.().length?n.getConnectedNodes(n.getSelectedNodes()[0]):[]}:null;}
 states.push(result);}
 await sleep(spec.settle||320);state('initial');
 for(let i=0;i<spec.steps.length;i++){const step=spec.steps[i];try{const el=step.selector?sel(step.selector,step.index||0):null;if(step.selector&&!el){events.push({step:i,missing:step.selector});state(String(i));continue;}if(step.action==='click')el.click();else if(step.action==='input'){el.value=step.value;el.dispatchEvent(new Event('input',{bubbles:true}));}else if(step.action==='key'){el.focus?.();const e=new KeyboardEvent('keydown',{key:step.key,ctrlKey:!!step.ctrlKey,metaKey:!!step.metaKey,shiftKey:!!step.shiftKey,bubbles:true,cancelable:true});el.dispatchEvent(e);events.push({step:i,prevented:e.defaultPrevented});}else if(step.action==='js'){if(spec.directActions)directActions[i]();else{let fn=new Function(step.code);fn();}}}catch(error){events.push({step:i,error:{name:error.name,message:error.message}});}await sleep(step.delay??(spec.settle||30));state(String(i));}
 return states;
})()