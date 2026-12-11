// Additional bounded transport verification; excluded from deployable source roots.
import {createHash} from 'node:crypto';
import {createServer} from 'node:http';
import {lookup} from 'node:dns/promises';
import {readFile,writeFile,mkdir} from 'node:fs/promises';
import {resolve,join} from 'node:path';

export const work=process.cwd();
export const evidence=resolve(process.env.KRDS_WIRE_EVIDENCE || 'rust/research/platform-runner/target/additional-wire');
export const sha=b=>createHash('sha256').update(b).digest('hex');
export const nativeFetch=globalThis.fetch.bind(globalThis);
export const delay=ms=>new Promise(r=>setTimeout(r,ms));
const closers=new Set();
export function own(close){closers.add(close);return()=>closers.delete(close);}
export async function closeOwned(){for(const close of [...closers]){try{await close();}catch{}}}
for(const signal of ['SIGTERM','SIGINT']) process.once(signal,()=>{closeOwned().finally(()=>process.exit(signal==='SIGTERM'?143:130));});
export function errorEvidence(error){return error?{name:error.name,message:error.message,code:error.code??null,stack:error.stack??null,cause:error.cause?errorEvidence(error.cause):null}:null;}
export async function blob(bytes){
 const data=Buffer.from(bytes),hash=sha(data),path=join(evidence,'wire-assets',hash+'.asset');
 await mkdir(join(evidence,'wire-assets'),{recursive:true});
 try{const old=await readFile(path);if(!old.equals(data))throw new Error('Owned blob byte collision');}
 catch(error){if(error.code!=='ENOENT')throw error;await writeFile(path,data);}
 return {path,bytes:data.length,sha256:hash};
}
export async function save(name,data){await writeFile(join(evidence,name),JSON.stringify(data,null,2)+'\n');}
export function literalSettings(input){
 const source=input.env||{};
 return {
  ANTHROPIC_API_KEY:source.ANTHROPIC_API_KEY===undefined?'recording-only':String(source.ANTHROPIC_API_KEY),
  ANTHROPIC_BASE_URL:source.ANTHROPIC_BASE_URL===undefined?'https://api.anthropic.com/v1':String(source.ANTHROPIC_BASE_URL),
  KV_REST_API_URL:source.KV_REST_API_URL||'',KV_REST_API_TOKEN:source.KV_REST_API_TOKEN||'',
  OLLAMA_URL:'',ALLOW_INSECURE_TLS:'',
 };
}
export async function snapshot(response){
 const chunks=[];let error=null;
 if(response.body){const reader=response.body.getReader();try{for(;;){const step=await reader.read();if(step.done)break;chunks.push(Buffer.from(step.value));}}catch(e){error=errorEvidence(e);}finally{try{reader.releaseLock();}catch{}}}
 const bytes=Buffer.concat(chunks);
 return {status:response.status,headers:[...response.headers],body:await blob(bytes),body_text:bytes.toString('utf8'),
  read_chunks:await Promise.all(chunks.map(blob)),read_error:error};
}
const sourceHeaders=['content-type','cache-control','access-control-allow-origin','vary','access-control-allow-methods','access-control-allow-headers'];
export function compareResponse(original,rust){
 if(!original||!rust)return {comparable:false};
 const a=Object.fromEntries(original.headers),b=Object.fromEntries(rust.headers);
 const differences=[...new Set([...Object.keys(a),...Object.keys(b)])].filter(k=>a[k]!==b[k]).map(name=>({name,original:a[name]??null,rust:b[name]??null}));
 const sourceDiff=differences.filter(d=>sourceHeaders.includes(d.name));
 return {comparable:true,status_equal:original.status===rust.status,body_bytes_equal:original.body.sha256===rust.body.sha256,
  body_read_error_equal:JSON.stringify(original.read_error)===JSON.stringify(rust.read_error),all_header_differences:differences,
  source_controlled_headers_equal:sourceDiff.length===0,source_controlled_header_differences:sourceDiff,
  full_response_headers_equal:differences.length===0,stream_chunk_sizes:{original:original.read_chunks.map(c=>c.bytes),rust:rust.read_chunks.map(c=>c.bytes)},
  response_status_body_source_headers_match:original.status===rust.status&&original.body.sha256===rust.body.sha256&&sourceDiff.length===0};
}
export function compareEffects(original,rust){
 if(original.length!==rust.length)return {count_equal:false,original_count:original.length,rust_count:rust.length,source_controlled_equal:false};
 const rows=original.map((a,i)=>{
  const b=rust[i],ah=Object.fromEntries(a.headers),bh=Object.fromEntries(b.headers);
  const sourceKeys=['host','content-type','x-api-key','anthropic-version'];
  const differences=[...new Set([...Object.keys(ah),...Object.keys(bh)])].filter(k=>ah[k]!==bh[k]).map(name=>({name,original:ah[name]??null,rust:bh[name]??null}));
  const controlled=differences.filter(d=>sourceKeys.includes(d.name));
  return {method_equal:a.method===b.method,path_equal:a.path===b.path,body_bytes_equal:a.body.sha256===b.body.sha256,
   all_header_differences:differences,source_controlled_header_differences:controlled,source_controlled_equal:a.method===b.method&&a.path===b.path&&a.body.sha256===b.body.sha256&&controlled.length===0,
   physical_ipv6_original:a.socket.local_address==='::1'&&a.socket.remote_family==='IPv6',
   physical_ipv6_rust:b.socket.local_address==='::1'&&b.socket.remote_family==='IPv6'};
 });
 return {count_equal:true,original_count:original.length,rust_count:rust.length,rows,source_controlled_equal:rows.every(r=>r.source_controlled_equal),full_wire_identity_claimed:false};
}
export async function loopbacks(addresses=['127.0.0.1','::1']){
 const resolved=await lookup('localhost',{all:true});
 if(!resolved.length||resolved.some(x=>!['127.0.0.1','::1'].includes(x.address)))throw new Error('localhost did not resolve exclusively to loopback');
 let capture=null,mode='normal',nextConnection=0;
 const servers=[],sockets=new Set(),connectionEvents=[];
 const stream=Buffer.from('data: {"type":"content_block_delta","delta":{"type":"text_delta","text":"한글 😀"}}\n\ndata: {"type":"message_stop"}\n');
 const firstEvent=Buffer.from('data: {"type":"content_block_delta","delta":{"type":"text_delta","text":"한글 😀"}}\n\n');
 try{
  for(const address of addresses){
   const server=createServer(async(req,res)=>{
    const scope=capture;if(!scope){res.writeHead(500);res.end('No owned capture');return;}
    const chunks=[];for await(const chunk of req)chunks.push(Buffer.from(chunk));
    const bytes=Buffer.concat(chunks),record={path:req.url,method:req.method,headers:Object.entries(req.headers),raw_header_order:req.rawHeaders,
     body:bytes,socket:{connection_id:req.socket.__owned_id,local_address:req.socket.localAddress,local_port:req.socket.localPort,remote_address:req.socket.remoteAddress,remote_port:req.socket.remotePort,remote_family:req.socket.remoteFamily},response_mode:mode};
    scope.requests.push(record);res.sendDate=false;
    if(!['/krds/v1/messages','/v1/messages'].includes(req.url)){res.writeHead(404);res.end('Unexpected original target');return;}
    if(mode==='status-503'){res.writeHead(503,{'content-type':'text/plain','x-loopback-fixture':'bounded-v1'});res.end('loopback unavailable');return;}
    res.writeHead(200,{'content-type':'text/event-stream','x-loopback-fixture':'bounded-v1'});res.flushHeaders();
    if(mode==='stream-disconnect'){res.write(firstEvent);await delay(6);req.socket.destroy();return;}
    let at=0;for(const n of [1,7,19,3]){res.write(stream.subarray(at,at+n));at+=n;await delay(2);}res.end(stream.subarray(at));
   });
   server.on('connection',socket=>{
    socket.__owned_id=++nextConnection;sockets.add(socket);
    connectionEvents.push({phase:'accepted',connection_id:socket.__owned_id,local_address:socket.localAddress,remote_address:socket.remoteAddress,remote_family:socket.remoteFamily});
    socket.on('data',bytes=>{if(capture)capture.tcp.push({connection_id:socket.__owned_id,bytes:Buffer.from(bytes),observed_ms:Date.now()});});
    socket.on('close',()=>{sockets.delete(socket);connectionEvents.push({phase:'closed',connection_id:socket.__owned_id});});
   });
   await new Promise((ok,no)=>{server.once('error',no);server.listen({host:address,port:8200,ipv6Only:address==='::1'},ok);});
   servers.push(server);
  }
 }catch(error){for(const socket of sockets)socket.destroy();await Promise.all(servers.map(s=>new Promise(ok=>s.close(ok))));throw error;}
 let closed=false;
 const close=async()=>{if(closed)return;closed=true;for(const socket of sockets)socket.destroy();await Promise.all(servers.map(s=>new Promise(ok=>s.close(ok))));unown();};
 const unown=own(close);
 return {
  localhost_resolution:resolved,
  async begin(info,responseMode='normal'){if(capture)throw new Error('Owned captures overlap');mode=responseMode;capture={info,requests:[],tcp:[]};},
  async end(){await delay(3);const scope=capture;capture=null;
   const requests=[];for(const r of scope.requests)requests.push({...r,body:await blob(r.body)});
   const tcp=await Promise.all(scope.tcp.map(async r=>({...r,bytes:await blob(r.bytes)})));
   return {info:scope.info,requests,raw_incoming_TCP_chunks:tcp};
  },
  async close(){await close();return {owned_listener_addresses:addresses.map(address=>address==='::1'?'[::1]:8200':address+':8200'),listeners_closed:servers.every(s=>s.address()===null),remaining_owned_sockets:sockets.size,connection_events:connectionEvents};}
 };
}
