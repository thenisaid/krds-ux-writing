// Verification-only extension of the immutable original/browser comparison driver.
const scenarios = require('./scenarios.cjs'), edges = require('./edge-scenarios.cjs');
scenarios.push(...edges);
if (process.argv.length < 4) process.argv.push(...edges.map(s=>s.name));
require('./run.cjs');
