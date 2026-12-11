// Characterization only: unchanged original CI code and a local process/effect sink.
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const cp = require('node:child_process');
const ROOT = path.resolve(__dirname, '../..');
const FIXTURE = path.join(__dirname, 'fixture' + (process.env.CI_FIXTURE_SUFFIX || ''));
class Exit extends Error { constructor(code) { super('exit'); this.code = code; } }
const own = (object, name) => Object.prototype.hasOwnProperty.call(object, name);

exports.scenario = async function scenario(input) {
  if (!input || typeof input !== 'object' || Array.isArray(input)) throw new TypeError('CI scenario input must be an object');
  if (!['comment', 'manual', 'run'].includes(input.tool)) throw new TypeError('unknown CI tool');
  if (input.tool === 'run') return shell(input);
  let stdout = '', stderr = '', code = 0;
  const writes = {}, effects = [];
  const console = {
    log: (...args) => { stdout += args.map(String).join(' ') + '\n'; },
    error: (...args) => { stderr += args.map(String).join(' ') + '\n'; },
  };
  const env = {...input.env};
  const files = {...input.files};
  const virtualFs = {
    existsSync: file => own(files, file) || Object.keys(files).some(key => key.startsWith(path.posix.normalize(file) + '/')) || file === '.',
    readFileSync: file => { if (!own(files, file)) throw new Error('fixture read failure'); return typeof files[file] === 'string' ? files[file] : Buffer.from(files[file].$bytes, 'base64').toString('utf8'); },
    appendFileSync: (file, text) => { writes[file] = (writes[file] || '') + String(text); },
    readdirSync: dir => {
      const prefix = dir === '.' ? '' : dir + '/';
      const names = [...new Set(Object.keys(files).filter(name => name.startsWith(prefix)).map(name => name.slice(prefix.length).split('/')[0]))].sort();
      return names.map(name => ({name, isDirectory: () => Object.keys(files).some(key => key.startsWith(prefix + name + '/'))}));
    },
  };
  if (input.tool === 'manual') {
    env.TARGET_FILE = env.TARGET_FILE || '';
    const context = {console, process: {env, exit: n => { throw new Exit(n); }}, require: name => {
      if (name === 'fs') return virtualFs;
      if (name === 'path') return path.posix;
      if (name === './krds-lint.js') return require(path.join(ROOT, 'krds-lint.js'));
      throw new Error('unknown reference import: ' + name);
    }};
    try { vm.runInNewContext(fs.readFileSync(path.join(__dirname, 'source-manual.js'), 'utf8'), context); }
    catch (error) { if (error instanceof Exit) code = error.code; else throw error; }
  } else {
    const context = {console, process: {env}, context: input.context || {repo:{owner:'owner',repo:'krds'},issue:{number:42}}, github: {rest:{issues:{
      async listComments(args) { effects.push({op:'listComments',args}); return {data: input.comments || []}; },
      async updateComment(args) { effects.push({op:'updateComment',args}); },
      async createComment(args) { effects.push({op:'createComment',args}); },
    }}}};
    await vm.runInNewContext('(async () => {\n' + fs.readFileSync(path.join(__dirname, 'source-comment.js'), 'utf8') + '\n})()', context);
  }
  return {stdout,stderr,code,writes,effects};
};

function shell(input) {
  fs.rmSync(FIXTURE, {recursive:true, force:true});
  fs.mkdirSync(FIXTURE, {recursive:true});
  for (const [file, text] of Object.entries(input.files || {})) {
    const target = path.resolve(FIXTURE, file);
    if (!target.startsWith(FIXTURE + '/')) throw new TypeError('CI fixture path escapes its root');
    fs.mkdirSync(path.dirname(target), {recursive:true});
    fs.writeFileSync(target, typeof text === 'string' ? text : Buffer.from(text.$bytes, 'base64'));
  }
  const list = path.join(FIXTURE, 'files.txt');
  if (input.list !== null) fs.writeFileSync(list, input.list || '');
  const caseFile = path.join(FIXTURE, 'case.json');
  fs.writeFileSync(caseFile, JSON.stringify(input));
  const output = path.join(FIXTURE, 'outputs.txt');
  const env = {
    ...process.env, LINT_FILE_LIST:list, LINT_BASE_REF: input.baseRef || '',
    LINT_BIN:path.join(__dirname,'lint-mock.cjs'), GITHUB_OUTPUT:output,
    CI_CASE_FILE:caseFile, CI_SOURCE_ROOT:ROOT, CI_WORK_DIR:path.join(FIXTURE,'work'),
    CI_GIT_MOCK:path.join(__dirname,'git-mock.cjs'), CI_RANDOM:String(input.random || 0),
  };
  const command = 'git() { node "$CI_GIT_MOCK" "$@"; }; mktemp() { mkdir -p "$CI_WORK_DIR"; printf "%s\\n" "$CI_WORK_DIR"; }; unset RANDOM; RANDOM="$CI_RANDOM"; source "$0"';
  const result = cp.spawnSync('bash', ['-c',command,path.join(ROOT,'scripts/lint-delta-run.sh')], {cwd:FIXTURE,env,encoding:'utf8',maxBuffer:64*1024*1024});
  if (result.error) throw result.error;
  return {stdout:result.stdout,stderr:result.stderr,code:result.status,writes:fs.existsSync(output) ? {GITHUB_OUTPUT:fs.readFileSync(output,'utf8')} : {},effects:[]};
}
