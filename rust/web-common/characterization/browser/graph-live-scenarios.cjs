// Verification-only live property accesses and exact native addition/error behavior.
const original=require('./scenarios.cjs').find(s=>s.name==='graph-source');
module.exports=[{
 ...original,name:'graph-live-properties',network:false,directActions:true,
 config:{graphSource:true,graphData:{nodes:[],edges:[]}},settle:500,
 steps:[{action:'js',delay:40,code:`
  function run(method, target, index=0) {
   const reads=[];
   const value=new Proxy(target,{get(o,k,r){reads.push(typeof k==='symbol'?k.toString():k);return Reflect.get(o,k,r)}});
   try { const out=method==='node'?buildVisNode(value):buildVisEdge(value,index);
    const keys=Object.keys(out);const result=JSON.parse(JSON.stringify(out));return {reads,keys,result};
   } catch(error) {return {reads,error:{name:error.name,message:error.message}}}
  }
  let typeRead=0,colorRead=0;
  window.__fixtureApiResults=[
   run('node',{id:'한국😀',label:'😀',type:'term',color:'#123456',size:0}),
   run('edge',{from:'한국😀',to:'😀',color:'#123456',width:0,type:'term'}),
   run('node',{id:'한국😀',get type(){return ['term','category','agency','term','alt'][typeRead++]||'term'},get color(){return ['#123456','#abcdef','#334455','#556677'][colorRead++]||'#8899aa'}}),
   run('node',{id:'한국😀',type:'term',get label(){throw new RangeError('한국😀 label failed')}}),
  ];
 `}]
},{
 ...original,name:'graph-live-addition',network:false,directActions:true,
 config:{graphSource:true,graphData:{nodes:[],edges:[]}},settle:500,
 steps:[{action:'js',delay:40,code:`
  const results=[];
  function run(color,index) {
   const reads=[];
   try {const value=buildVisNode({id:'한국😀',type:'term',color:color(reads)});
    const edge=buildVisEdge({from:'한국😀',to:'😀'},index?.(reads));
    const result=JSON.parse(JSON.stringify({value,edge}));results.push({reads,result});
   }catch(error){results.push({reads,error:{name:error.name,message:error.message}})}
  }
  run(reads=>({[Symbol.toPrimitive](hint){reads.push(hint);return '한국'+String.fromCharCode(0xd800)+'😀'}}),
    reads=>({[Symbol.toPrimitive](hint){reads.push('index:'+hint);return '한국😀'}}));
  run(reads=>({valueOf(){reads.push('valueOf');return {}},toString(){reads.push('toString');return '한국😀'}}));
  run(reads=>({valueOf(){reads.push('valueOf');return {}},toString(){reads.push('toString');return {}}}));
  run(reads=>({[Symbol.toPrimitive]:23}));
  run(reads=>({[Symbol.toPrimitive](){return {}}}));
  run(reads=>Symbol('한국😀'));
  run(reads=>({get [Symbol.toPrimitive](){throw new URIError('한국😀 primitive failed')}}));
  const hints=[];const kind={[Symbol.toPrimitive](hint){hints.push(hint);return 'agency'}};
  const result=JSON.parse(JSON.stringify(buildVisNode({id:'한국😀',color:'#123456',type:kind})));
  results.push({hints,result});window.__fixtureApiResults=results;
 `}]
}];
