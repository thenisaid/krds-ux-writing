// Characterization only: original tool logic, deterministic clock and virtual filesystem.
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const {EventEmitter} = require('node:events');
const ROOT = '/KRDS-recording';
const SOURCE_ROOT = path.resolve(__dirname, '../..');
const TOOLS = ['lint-delta','fetch-mcst-terms','score-mcst-candidates','apply-mcst-approved'];
class Exit extends Error { constructor(code) { super('exit'); this.code = code; } }

exports.scenario = async function scenario(input) {
  if (!input || typeof input !== 'object' || Array.isArray(input)) throw new TypeError('scenario input must be an object');
  if (!TOOLS.includes(input.tool)) throw new TypeError('unknown tool');
  const files = new Map(Object.entries(input.files || {}));
  const writes = {};
  const effects = [];
  let stdout = '', stderr = '', code = 0;
  const relative = name => path.relative(ROOT, path.resolve(ROOT, name));
  const fileBuffer = name => {
    const rel = relative(name);
    if (!files.has(rel)) throw new Error(`ENOENT: no such file or directory, open '${path.resolve(ROOT, name)}'`);
    const value = files.get(rel);
    return value && value.$bytes ? Buffer.from(value.$bytes, 'base64') : Buffer.from(value);
  };
  const virtualFs = {
    existsSync: name => files.has(relative(name)),
    readFileSync: (name, encoding) => encoding ? fileBuffer(name).toString(encoding) : fileBuffer(name),
    mkdirSync: () => {},
    writeFileSync: (name, value) => {
      const rel = relative(name);
      const data = Buffer.isBuffer(value) ? {$bytes:value.toString('base64')} : String(value);
      files.set(rel, data); writes[rel] = data;
    },
    appendFileSync: (name, value) => {
      const rel = relative(name), data = (files.get(rel) || '') + value;
      files.set(rel, data); writes[rel] = data;
    },
  };
  const https = {get(url, options, callback) {
    const request = new EventEmitter();
    effects.push({method:'GET',url:String(url),headers:options.headers});
    queueMicrotask(() => {
      const mock = input.download || {};
      if (mock.error) { request.emit('error',new Error(mock.error)); return; }
      const response = new EventEmitter();
      response.statusCode = mock.status || 200;
      response.headers = mock.location ? {location:mock.location} : {};
      response.resume = () => {};
      callback(response);
      queueMicrotask(() => {
        if (mock.streamError) { response.emit('error',new Error(mock.streamError)); return; }
        if (mock.chunks) for (const chunk of mock.chunks) response.emit('data',Buffer.from(chunk));
        else response.emit('data',Buffer.from(mock.body || ''));
        response.emit('end');
      });
    });
    return request;
  }};
  const RealDate = Date;
  class PinnedDate extends RealDate {
    constructor(...args) { super(...(args.length ? args : [input.date || '2026-12-05T00:00:00.000Z'])); }
    static now() { return new RealDate(input.date || '2026-12-05T00:00:00.000Z').valueOf(); }
  }
  const output = channel => value => { if (channel === 'stdout') stdout += String(value); else stderr += String(value); };
  const context = {
    Buffer, Date:PinnedDate, __dirname:path.join(ROOT,'scripts'),
    module:{exports:{}},
    require(name) { if (name === 'fs') return virtualFs; if (name === 'path') return path; if (name === 'https') return https; throw new Error('unsupported reference import: '+name); },
    console:{log:(...args)=>{stdout+=args.map(String).join(' ')+'\n';},error:(...args)=>{stderr+=args.map(String).join(' ')+'\n';}},
    process:{argv:['node',path.join(ROOT,'scripts',input.tool+'.js'),...(input.argv || [])],stdout:{write:output('stdout')},stderr:{write:output('stderr')},exit(n){throw new Exit(n);}},
  };
  const original = fs.readFileSync(path.join(SOURCE_ROOT,'scripts',input.tool+'.js'),'utf8');
  const codeSource = original.replace(/^#![^\n]*\n/,'')
    .replace(/\nmain\(\)\.catch\(\(err\) => \{[\s\S]*?\n\}\);\s*$/,'')
    .replace(/\nmain\(\);\s*$/,'');
  vm.createContext(context);
  vm.runInContext(codeSource,context,{filename:input.tool+'.js'});
  if (input.fn) {
    context.__args = input.args || [];
    return vm.runInContext(input.fn+'(...__args)',context);
  }
  try {
    const result = await vm.runInContext('main(process.argv.slice(2))',context);
    if (typeof result === 'number') code = result;
  } catch(error) {
    if (error instanceof Exit) code = error.code;
    else if (input.tool === 'fetch-mcst-terms') { stderr += '오류: '+error.message+'\n'; code = 1; }
    else throw error;
  }
  return {stdout,stderr,code,writes,effects};
};
