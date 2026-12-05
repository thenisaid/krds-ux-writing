// Verification only: adds new immutable original fixtures to the existing comparison driver.
const scenarios=require('./scenarios.cjs'),malformed=require('./graph-malformed-scenarios.cjs');
scenarios.push(...malformed);
if(process.argv.length<4)process.argv.push(...malformed.map(s=>s.name));
require('./run.cjs');
