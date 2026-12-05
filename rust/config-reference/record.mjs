// Characterization only. Execute the unchanged original dotenv block, and
// Node's real listen argument normalization without opening a socket.
import fs from 'node:fs';
import vm from 'node:vm';
import net from 'node:net';
import path from 'node:path';
import assert from 'node:assert/strict';
import crypto from 'node:crypto';

const source = fs.readFileSync('server.js', 'utf8');
const block = source.slice(source.indexOf('function parseEnvValue('), source.indexOf('const PORT ='));
const inputs = [
  {text: ''},
  {text: 'A=first\nA=second\nB=a=b=c\nEMPTY=\nBARE\n# ignored=x\n =missing'},
  {text: 'A=from-file\nB=from-file', env: {A:'', B:'from-process', C:'kept'}},
  {text: 'A="  한국어 😀 = preserved  "\r\nB=\'x=y\'\nC="half\nD=bare # retained\nexport E=x'},
  {text: '\ufeffA\ufeff=\ufeffvalue\ufeff\n\u0085B\u0085=\u0085value\u0085'},
  {text: Buffer.from([65,61,255,10,66,61,239,187,191]).toString('utf8')},
];
for (const space of ['\t','\n','\v','\f','\r',' ','\u00a0','\u1680','\u2000','\u2001','\u2002','\u2003','\u2004','\u2005','\u2006','\u2007','\u2008','\u2009','\u200a','\u2028','\u2029','\u202f','\u205f','\u3000','\ufeff','\u0085','\u180e','\u200b']) {
  inputs.push({text: `${space}KEY${space}=${space}"한글 😀"${space}`});
}
function parse(input) {
  const env = {...input.env};
  vm.runInNewContext(block, {
    fs: {readFileSync:()=>input.text}, path, __dirname:'/fixture', process:{env},
  });
  return env;
}
const records = inputs.map(input => {
  const output=parse(input);
  assert.deepEqual(output,parse(input));
  return {input, output};
});
const ports = ['', '0', '3000', '65535', '65536', '70000', '1.5', '1e3', '0x10', '0b10', '0o10', '-0', '-1', '-1.5', 'Infinity', '-Infinity', 'NaN', 'abc', '3e', ' ', '\t', '\ufeff', '\u0085', '+3', '03', '.5', '1.', '1_0', ' 3000 ', '한국어 😀', '0x', '+0x1', '1e1000'];
async function listen(value) {
  const port=value || 3000;
  const server=net.createServer();
  return await new Promise(resolve=>{
    server._listen2=(address, port, addressType)=>{
      resolve(addressType === -1 ? {kind:'pipe',path:address} : {kind:'tcp',port});
    };
    try { server.listen(port,'127.0.0.1'); }
    catch (error) { resolve({error:error.name,message:error.message,code:error.code}); }
  });
}
const portRecords=[];
for (const value of ports) {
  const output=await listen(value);
  assert.deepEqual(output, await listen(value));
  portRecords.push({input:value,output});
}
fs.mkdirSync('rust/config-reference',{recursive:true});
fs.writeFileSync('rust/config-reference/dotenv.json',JSON.stringify(records,null,2)+'\n');
fs.writeFileSync('rust/config-reference/ports.json',JSON.stringify(portRecords,null,2)+'\n');
const callbackStart=source.indexOf('server.listen(PORT, bindHost, () => {')+'server.listen(PORT, bindHost, () => {'.length;
const callback=source.slice(callbackStart,source.indexOf('\n  });',callbackStart));
const getOllama=source.slice(source.indexOf('function getOllamaUrl()'),source.indexOf('const SERVICE_CONFIG_ERROR'));
const startupInputs=[
  {env:{},lan:null}, {env:{},lan:'192.0.2.10'},
  {env:{ALLOW_LAN_ACCESS:'true'},lan:null},
  {env:{PORT:'0',ALLOW_LAN_ACCESS:'true'},lan:'192.0.2.10'},
  {env:{OLLAMA_URL:' http://localhost:11434 ',OLLAMA_MODEL:'한국어 😀'},lan:null},
  {env:{ALLOW_LAN_ACCESS:'TRUE',OLLAMA_URL:'\ufeff',OLLAMA_MODEL:''},lan:'192.0.2.10'},
  {env:{PORT:'abc',OLLAMA_URL:'\u0085'},lan:null},
];
function startup(input) {
  let text='';
  vm.runInNewContext(getOllama+callback,{
    process:{env:input.env}, PORT:input.env.PORT||3000,
    OLLAMA_MODEL:input.env.OLLAMA_MODEL||'exaone3.5:32b',
    LOCAL_LAN_IP:input.lan, allowLan:input.env.ALLOW_LAN_ACCESS==='true',
    console:{log:(...args)=>{text+=args.map(String).join(' ')+'\n';}},
  });
  return text;
}
const startupRecords=startupInputs.map(input=>{
  const output=startup(input); assert.equal(output,startup(input)); return {input,output};
});
fs.writeFileSync('rust/config-reference/startup.json',JSON.stringify(startupRecords,null,2)+'\n');
fs.writeFileSync('rust/config-reference/original.json',JSON.stringify({
  source:'server.js', sha256:crypto.createHash('sha256').update(source).digest('hex'),
  dotenv:records.length, ports:portRecords.length, startup:startupRecords.length,
  originalSelfReplay:records.length+portRecords.length+startupRecords.length,
  node:process.version, normalization:'none', outboundRequests:0,
},null,2)+'\n');
console.log(`Original settings self-replay: ${records.length+portRecords.length+startupRecords.length}/${records.length+portRecords.length+startupRecords.length}`);
