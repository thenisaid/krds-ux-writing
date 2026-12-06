// Verification infrastructure only. Rust HTML/WASM bytes come from the actual
// native preview, while the unchanged original fixture supplies local sinks.
const http = require('node:http');
let config = {mode: 'original'};
const reference = process.env.KRDS_BROWSER_REFERENCE || 'http://127.0.0.1:41836';
const product = process.env.KRDS_BROWSER_PRODUCT || 'http://127.0.0.1:41835';
const port = Number(process.env.KRDS_BROWSER_PORT || '8437');
for (const origin of [reference, product]) {
  const url = new URL(origin);
  if (url.protocol !== 'http:' || url.hostname !== '127.0.0.1' ||
      url.username || url.password || url.pathname !== '/' || url.search || url.hash) {
    throw new Error('Browser fixture origins must be loopback HTTP origins');
  }
}
if (!Number.isInteger(port) || port < 1 || port > 65535) {
  throw new Error('Invalid browser fixture listen port');
}

async function upstream(url, req, body) {
  return fetch(url, {method: req.method, body, redirect: 'manual',
    headers: {'content-type': req.headers['content-type'] || 'application/json'}});
}
http.createServer(async (req, res) => {
  try {
    const pathname = new URL(req.url, reference).pathname;
    let body;
    if (!['GET', 'HEAD'].includes(req.method)) {
      const chunks = [];
      for await (const chunk of req) chunks.push(chunk);
      body = Buffer.concat(chunks);
    }
    if (pathname === '/_fixture/config') {
      config = JSON.parse(body);
      const response = await upstream(reference + req.url, req, body);
      res.writeHead(response.status, {'content-type': 'application/json'});
      res.end(Buffer.from(await response.arrayBuffer()));
      return;
    }
    if (pathname === '/_fixture/ready.js') {
      res.writeHead(200, {'content-type': 'text/javascript;charset=utf-8'});
      res.end('import init from "/fixture/wasm/krds_web.js"; await init(); window.__fixtureRustReady = true;');
      return;
    }
    let url = reference + req.url;
    if (config.mode === 'rust' && pathname.startsWith('/fixture/') &&
        !pathname.endsWith('/api/generate') &&
        !(pathname.endsWith('/agency-graph-data.json') &&
          (config.graphMode || Object.hasOwn(config, 'graphData'))) &&
        !(pathname.includes('/derived/') && config.archiveMode)) {
      url = product + req.url.replace(/^\/fixture/, '');
    }
    const response = await upstream(url, req, body);
    const headers = Object.fromEntries(response.headers);
    delete headers['content-length'];
    delete headers['content-encoding'];
    // The original fixture disables asset caching between modes. Preserve
    // that isolation so a cached successful response cannot bypass a later
    // error/delay sink. Delivered product headers are verified separately.
    headers['cache-control'] = 'no-store';
    if (url.startsWith(product) && headers['content-type']?.startsWith('text/html')) {
      let bytes = Buffer.from(await response.arrayBuffer());
      let html = bytes.toString('utf8');
      // Self-hosted test instrumentation does not relax the delivered CSP or
      // replace the real product bootstrap, initializer, DOM or domain engine.
      html = html.replace(/<head>/i, '<head><script src="/_fixture/setup.js"></script>');
      html = html.replace(/<\/head>/i,
        '<script type="module" src="/_fixture/ready.js"></script></head>');
      if (config.graphLayoutSeed) {
        html = html.replace('id="graph"', 'id="graph" data-layout-seed="0.5:1735689600000"');
      }
      bytes = Buffer.from(html);
      res.writeHead(response.status, headers);
      res.end(bytes);
      return;
    }
    // Forward the sink's streaming chunks as they arrive. Buffering an SSE
    // response here erases the intermediate states the original cases read.
    res.writeHead(response.status, headers);
    if (response.body) {
      for await (const chunk of response.body) res.write(chunk);
    }
    res.end();
  } catch (error) {
    res.writeHead(500, {'content-type': 'text/plain;charset=utf-8'});
    res.end(String(error));
  }
}).listen(port, '127.0.0.1', () => {
  console.log(`Actual combined Rust browser verification: http://127.0.0.1:${port}/fixture/`);
});
