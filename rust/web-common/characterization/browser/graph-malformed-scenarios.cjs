// Verification only: original graph page errors and partial DOM state on malformed data.
const original=require('./scenarios.cjs').find(s=>s.name==='graph-source');
const node={id:'한국😀',label:'한국😀',type:'term',color:'#3b82f6',size:15};
const agency={label:'정부😀',radar:{},principle:{}};
const values=[
 ['nodes-object',{nodes:{},edges:[]}],
 ['nodes-string',{nodes:'한국😀',edges:[]}],
 ['nodes-false',{nodes:false,edges:[]}],
 ['edges-object',{nodes:[],edges:{}}],
 ['edges-string',{nodes:[],edges:'한국😀'}],
 ['null-node',{nodes:[null],edges:[]}],
 ['null-edge',{nodes:[node],edges:[null]}],
 ['first-node-error',{nodes:[null],edges:null}],
 ['duplicate-id',{nodes:[node,{...node,label:'둘째😀'}],edges:[]}],
 ['null-behavior',{nodes:[],edges:[],behavior:null}],
 ['behavior-array',{nodes:[],edges:[],behavior:[]}],
 ['behavior-first-null',{nodes:[],edges:[],behavior:{jeongbu24:null}}],
 ['behavior-second-missing',{nodes:[],edges:[],behavior:{jeongbu24:agency}}],
 ['behavior-third-missing',{nodes:[],edges:[],behavior:{jeongbu24:agency,hometax:agency}}],
 ['behavior-empty',{nodes:[],edges:[],behavior:{jeongbu24:agency,hometax:agency,efamily:agency}}],
 ['behavior-string-counts',{nodes:[],edges:[],behavior:{jeongbu24:{...agency,principle:{A:'2',B:3,C:5}},hometax:agency,efamily:agency}}],
 ['behavior-null-counts',{nodes:[],edges:[],behavior:{jeongbu24:{...agency,principle:{A:null,B:3,C:5}},hometax:agency,efamily:agency}}],
 ['behavior-string-values',{nodes:[],edges:[],behavior:{jeongbu24:'한국😀',hometax:agency,efamily:agency}}],
 ['meta-zero-fallback',{nodes:[],edges:[],meta:{totalTerms:0,totalIssues:0,crossTerms:0}}],
 ['meta-string-values',{nodes:[],edges:[],meta:{totalTerms:'한국😀',totalIssues:-1,crossTerms:[]}}],
];
module.exports=values.map(([name,graphData])=>({...original,name:'graph-malformed-'+name,
 directActions:true,network:false,steps:[{action:'click',selector:'.vtab',index:2},{action:'click',selector:'.vtab'}],
 config:{graphSource:true,graphLayoutSeed:true,graphData},settle:900}));
