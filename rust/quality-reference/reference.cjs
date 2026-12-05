// Verification only: execute the unchanged Python embedded in the original
// command documents, in a fresh owned directory and a secret-free environment.
const fs = require('node:fs');
const path = require('node:path');
const cp = require('node:child_process');
exports.scenario = function scenario(input) {
  input = input && typeof input === 'object' && !Array.isArray(input) ? input : {};
  const root = path.join(__dirname, 'target');
  fs.mkdirSync(root, {recursive:true});
  const directory = fs.mkdtempSync(path.join(root, 'process-'));
  try {
    if (input.kind === 'directory') fs.mkdirSync(path.join(directory, 'principles.md'));
    else if (input.kind !== 'missing') fs.writeFileSync(path.join(directory, 'principles.md'),
      typeof input.bytes === 'string' ? Buffer.from(input.bytes, 'base64') :
      typeof input.content === 'string' ? input.content : '');
    const script = fs.readFileSync(path.join(__dirname,
      input.mode === 'deploy' ? 'deploy-principles.py' : 'principles-lint.py'), 'utf8');
    const result = cp.spawnSync('python3', ['-'], {
      input:script,cwd:directory,encoding:'utf8',timeout:10000,
      env:{PATH:'/opt/homebrew/bin:/usr/bin:/bin',LC_ALL:'C.UTF-8',PYTHONHASHSEED:'0'}
    });
    if (result.error) throw result.error;
    return {stdout:result.stdout,stderr:result.stderr,code:result.status};
  } finally {
    fs.rmSync(directory, {recursive:true,force:true});
  }
};
