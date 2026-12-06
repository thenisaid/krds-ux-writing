// Reference-only, in-memory request/response harness. Does not start server.js.
const fs = require('node:fs');
const vm = require('node:vm');
const url = require('node:url');
const path = require('node:path');
const crypto = require('node:crypto');
const sourcePath = path.resolve(__dirname, '../../server.js');
const source = fs.readFileSync(sourcePath, 'utf8');
const marker = 'const server = http.createServer((req, res) => {';
const start = source.indexOf(marker) + marker.length;
const end = source.indexOf('\n});', start);
if (start < marker.length || end < start) throw new Error('original server handler boundary absent');
const handler = vm.runInNewContext(`(req,res)=>{${source.slice(start,end)}\n}`, {
  url,
  stripSiteBasePath: pathname => pathname,
  getRequestHeader: (req, name) => req.headers[name],
  // The tested Origin is absent from the actual original allowlist. OPTIONS
  // ignores the allowlist; the private static-path case is also independent.
  ALLOWED_ORIGINS: [],
  SITE_BASE_PATH: '/krds-ux-writing',
  resolveStaticFilePath: pathname => path.resolve(__dirname, pathname.slice(1)),
  isWithinRoot: () => true,
  isPublicStaticPath: () => false,
  __dirname,
});
const observations = [];
for (const [method, pathname] of [['OPTIONS','/api/generate'],['POST','/api/generate'],['GET','/.env']]) {
  for (const body of ['never finishes', 'read error']) {
    let status, responseBody = '', bodyListeners = 0;
    const headers = {};
    handler({method, url:pathname, headers:{origin:'https://untrusted.invalid'}, on(){bodyListeners++;}}, {
      setHeader(name,value){headers[name]=value;},
      writeHead(code,extra){status=code;Object.assign(headers,extra);},
      end(value=''){responseBody+=value;},
    });
    observations.push({method,path:pathname,body,status,headers,response_body:responseBody,body_listeners:bodyListeners});
  }
}
console.log(JSON.stringify({original_path:'server.js',original_sha256:crypto.createHash('sha256').update(source).digest('hex'),harness:'actual handler body, early-return branches only; no service started',observations},null,2));
