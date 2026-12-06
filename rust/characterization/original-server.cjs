// Reference-only original server with deterministic, synthetic configuration.
process.env.ANTHROPIC_API_KEY = 'recording-only';
process.env.OLLAMA_URL = '';
process.env.ANTHROPIC_BASE_URL = process.env.RUST_ANYTHING_HTTP_SINK || process.env.ANTHROPIC_BASE_URL || 'http://127.0.0.1:9';
Date.now = () => 1807000000000;
const { server } = require('../../server.js');
server.listen(Number(process.env.PORT || 3000), '127.0.0.1');

