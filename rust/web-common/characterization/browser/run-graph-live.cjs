// Verification only, preserving the original snapshots on subsequent runs.
const scenarios=require('./scenarios.cjs'),live=require('./graph-live-scenarios.cjs');
scenarios.push(...live);
if(process.argv.length<4)process.argv.push(...live.map(s=>s.name));
require('./run.cjs');
