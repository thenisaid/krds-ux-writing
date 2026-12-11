const original = require('../../../../../scripts/verify-offline-app-bundle.js');
exports.characterize = function characterize(input) {
  const a = JSON.parse(input);
  if (a.fn === 'verify') {
    const opts = a.args[0];
    return JSON.stringify(original.verify({ ...opts, listDir: () => opts.actualPaths.slice(), dirExists: () => opts.exists !== false, packNpm: () => { if(opts.packError) throw new Error(opts.packError); return opts.packedPaths; } }));
  }
  return JSON.stringify(original[a.fn](...a.args));
};
