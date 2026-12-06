window.__fixtureConfig={"theme":null,"systemDark":false,"lintMode":"normal","mode":"rust"};

window.__errors=[];window.addEventListener('error',e=>window.__errors.push({name:e.error?.name||'Error',message:e.message}));window.addEventListener('unhandledrejection',e=>window.__errors.push({name:e.reason?.name||'Error',message:e.reason?.message||String(e.reason)}));


localStorage.clear();sessionStorage.clear();
window.__lintMode="normal";window.__lintResult=null;window.__copyRequests=[];window.__fallbackRequests=[];window.__copyMode='success';window.__fallbackMode='success';
Object.defineProperty(navigator,'clipboard',{configurable:true,value:{writeText(text){window.__copyRequests.push(text);if(window.__copyMode==='reject')return Promise.reject(new Error('clipboard rejected'));if(window.__copyMode==='delay-first'&&window.__copyRequests.length===1)return new Promise((resolve,reject)=>{window.__resolveFirst=resolve;window.__rejectFirst=reject;});return Promise.resolve();}}});
document.execCommand=function(){window.__fallbackRequests.push(document.querySelector('textarea:last-of-type')?.value||'');if(window.__fallbackMode==='throw')throw new Error('copy failed');return window.__fallbackMode!=='false';};
const originalMatchMedia=window.matchMedia.bind(window);window.__systemDark=false;window.__queries=[];window.matchMedia=function(query){const result=originalMatchMedia(query);if(query.includes('prefers-color-scheme')){Object.defineProperty(result,'matches',{configurable:true,get(){return window.__systemDark}});window.__queries.push(result);}return result;};window.__setSystemDark=function(dark){window.__systemDark=dark;window.__queries.forEach(q=>q.dispatchEvent(new Event('change')))};
const originalScroll=window.scrollTo.bind(window);window.__scrollCalls=[];window.scrollTo=function(...args){window.__scrollCalls.push(args);return originalScroll(...args);};
