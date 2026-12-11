// Reference-only handler probe with controlled headers/rate and real JSON.parse.
// No startup code, environment files, listener, credentials, or outbound calls.
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const { EventEmitter } = require('node:events');
const { TextDecoder } = require('node:util');
const root = path.resolve(__dirname, '../..');
const source = fs.readFileSync(path.join(root, 'server.js'), 'utf8');
const marker = 'const server = http.createServer((req, res) => {';
const start = source.indexOf(marker) + marker.length;
const end = source.indexOf('\n});', start);
if (start < marker.length || end < start) throw new Error('original handler missing');
const helperStart = source.indexOf('function isRequestPayloadObject(');
const helperEnd = source.indexOf('\n}', helperStart) + 2;
if (helperStart < 0 || helperEnd <= helperStart) throw new Error('original object predicate missing');
const predicate = vm.runInNewContext('(' + source.slice(helperStart, helperEnd) + ')');
const handler = vm.runInNewContext(`(req,res)=>{${source.slice(start,end)}\n}`, {
  url: require('node:url'),
  stripSiteBasePath: pathname => pathname,
  getRequestHeader: (req, name) => req.headers[name],
  ALLOWED_ORIGINS: ['http://localhost:8300'],
  SITE_BASE_PATH: '/krds-ux-writing',
  getClientIp: () => '127.0.0.1',
  checkRateLimit: () => true,
  isRequestPayloadObject: predicate,
  TextDecoder,
});
const req = new EventEmitter();
req.method = 'POST'; req.url = '/api/generate';
req.headers = { origin: 'http://localhost:8300' };
const headers = {}; let status, body = '';
const res = {
  setHeader(name, value) { headers[name] = value; },
  writeHead(code, extra) { status = code; Object.assign(headers, extra || {}); },
  end(value = '') { body += value; },
};
handler(req, res);
req.emit('data', fs.readFileSync(0)); req.emit('end');
if (status === undefined) throw new Error('probe unexpectedly reached an unmodeled branch');
console.log(JSON.stringify({status, body, headers}));
