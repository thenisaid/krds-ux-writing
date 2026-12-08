// Qualification infrastructure only. The installed product entry is a native executable.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { readFile, writeFile, mkdir, cp, readdir, lstat, realpath } from 'node:fs/promises';
import { dirname, join, resolve, delimiter } from 'node:path';

const [sourceArg, outArg, reportArg, referenceArg] = process.argv.slice(2);
assert.ok(sourceArg && outArg && reportArg && referenceArg);
const source = resolve(sourceArg), out = resolve(outArg), reportPath = resolve(reportArg);
const reference = resolve(referenceArg);
await mkdir(out, { recursive: false });
const report = { schema:'krds/installed-original-native-cli-comparison@1',
  node:process.version, platform:process.platform, architecture:process.arch,
  source_install_verified:false, tar_install_verified:false, tampered_tar_rejected:false,
  native_original_runtime_fallbacks:0, commands:[], cases:[], failures:[] };
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const bytes = data => ({ bytes:data.length, sha256:sha(data), base64:data.toString('base64') });
const regular = async path => { assert.ok((await lstat(path)).isFile(), path); return readFile(path); };
async function retainedCommand(name, program, args, { cwd=out, input=Buffer.alloc(0), env=process.env, expect=0 }={}) {
  const result = spawnSync(program, args, { cwd, input, env, encoding:null, timeout:1_800_000, maxBuffer:64*1024*1024 });
  const stdout = result.stdout || Buffer.alloc(0), stderr = result.stderr || Buffer.alloc(0);
  const prefix = String(report.commands.length+1).padStart(3,'0');
  await writeFile(join(out, prefix+'.stdout'), stdout, {flag:'wx'});
  await writeFile(join(out, prefix+'.stderr'), stderr, {flag:'wx'});
  const event = { name, program, args, cwd, input:bytes(input), exit_code:result.status, signal:result.signal,
    error:result.error?.message ?? null, stdout:{path:join(out,prefix+'.stdout'),...bytes(stdout)},
    stderr:{path:join(out,prefix+'.stderr'),...bytes(stderr)},
    cargo_target_dir:env.CARGO_TARGET_DIR ?? null, path:env.PATH ?? null };
  report.commands.push(event);
  await writeFile(reportPath, JSON.stringify(report,null,2)+'\n');
  assert.equal(result.error, undefined, name);
  if (expect !== null) assert.equal(result.status, expect, name+': '+stderr.toString());
  return { stdout, stderr, status:result.status, event };
}
async function npmPath() {
  const candidates = [process.env.npm_execpath,
    join(dirname(process.execPath),'node_modules/npm/bin/npm-cli.js'),
    resolve(dirname(process.execPath),'../lib/node_modules/npm/bin/npm-cli.js')];
  for (const part of (process.env.PATH || '').split(delimiter)) candidates.push(join(part, process.platform==='win32'?'npm.cmd':'npm'));
  for (const candidate of candidates.filter(Boolean)) {
    try {
      const path = await realpath(candidate);
      if (path.endsWith('npm-cli.js')) return path;
      if (process.platform==='win32') {
        const path = join(dirname(candidate),'node_modules/npm/bin/npm-cli.js');
        if ((await lstat(path)).isFile()) return path;
      }
    } catch {}
  }
  throw new Error('The actual pinned Node installation has no npm-cli.js');
}
const entry = prefix => join(prefix, process.platform==='win32'?'krds-lint.cmd':'bin/krds-lint');
const installedRoot = prefix => join(prefix, process.platform==='win32'?'node_modules/krds-lint':'lib/node_modules/krds-lint');
async function invoke(name, path, args, options={}) {
  if (process.platform==='win32' && path.endsWith('.cmd')) {
    // Only fixed test arguments are sent to the actual npm-generated command shim.
    assert.ok(args.every(arg=>/^[A-Za-z0-9_.\/-]+$/.test(arg)));
    return retainedCommand(name, process.env.ComSpec || join(process.env.SystemRoot,'System32/cmd.exe'),
      ['/d','/s','/c',`"${path}" ${args.join(' ')}`], options);
  }
  return retainedCommand(name,path,args,options);
}
try {
  const npm = await npmPath();
  report.npm = { path:npm,...bytes(await regular(npm)) };
  const manifestPath = join(reference,'rust/upstream-reference/fd64901/source-manifest.json');
  const manifestRaw = await regular(manifestPath);
  assert.equal(sha(manifestRaw),'90c6c328b42ce2723922dd90d920aa21786a25f4c38c570ed7134e7b54f6a696');
  const manifest = JSON.parse(manifestRaw);
  assert.equal(manifest.upstream,'fd6490132f27a103f29da14e9f5c610231de6669');
  const original = join(out,'original-source');
  await mkdir(original);
  for (const [relative, expected] of Object.entries(manifest.all_upstream_tracked_files)) {
    assert.ok(!relative.split('/').includes('..'));
    const input = join(reference,'rust/upstream-reference/fd64901/source',relative);
    const raw = await regular(input);
    assert.equal(raw.length,expected.bytes,relative); assert.equal(sha(raw),expected.sha256,relative);
    await mkdir(dirname(join(original,relative)),{recursive:true});
    await cp(input,join(original,relative));
  }
  const originalPrefix=join(out,'original-prefix'), sourcePrefix=join(out,'native-source-prefix'), tarPrefix=join(out,'native-tar-prefix');
  const npmRun = (name,args,options={}) => retainedCommand(name,process.execPath,[npm,...args],options);
  const install = (name,prefix,path) => npmRun(name,['install','--global','--prefix',prefix,'--no-audit','--no-fund','--offline',path]);
  await install('actual immutable upstream global directory install',originalPrefix,original);
  await install('actual native global directory install',sourcePrefix,source);
  const nativeEntry=await realpath(join(installedRoot(sourcePrefix),'rust/build/npm-cli/krds-lint.exe'));
  const nativeRaw=await regular(nativeEntry);
  const sourceIntegrity=JSON.parse(await regular(join(source,'rust/build/npm-cli/package-integrity.json')));
  assert.equal(sha(nativeRaw),sourceIntegrity.binary.sha256);
  assert.equal(sourceIntegrity.platform,process.platform); assert.equal(sourceIntegrity.architecture,process.arch);
  const magic = process.platform==='darwin' ? Buffer.from([0xcf,0xfa,0xed,0xfe]) : process.platform==='win32' ? Buffer.from('MZ') : Buffer.from([0x7f,0x45,0x4c,0x46]);
  assert.ok(nativeRaw.subarray(0,magic.length).equals(magic));
  await writeFile(join(out,'native-source-cli.asset'),nativeRaw,{flag:'wx'});
  report.native_binary={path:join(out,'native-source-cli.asset'),bytes:nativeRaw.length,sha256:sha(nativeRaw),mode:(await lstat(nativeEntry)).mode & 0o777};
  report.source_install_verified=true;
  const packRoot=join(out,'packed'); await mkdir(packRoot);
  const packed=await npmRun('actual current native npm pack',['pack','--json','--pack-destination',packRoot,source]);
  const packDescription=JSON.parse(packed.stdout);
  assert.equal(packDescription.length,1);
  const tarPath=join(packRoot,packDescription[0].filename);
  const tarRaw=await regular(tarPath);
  report.tar={path:tarPath,bytes:tarRaw.length,sha256:sha(tarRaw),npm:packDescription[0]};
  assert.ok(packDescription[0].files.some(row=>row.path==='rust/build/npm-cli/krds-lint.exe'));
  assert.ok(!packDescription[0].files.some(row=>row.path==='krds-lint.js' || row.path==='bin/krds-lint'));
  await install('actual prebuilt native global tar install',tarPrefix,tarPath);
  const localPrefix=join(out,'native-local-prefix');
  await npmRun('actual prebuilt native local tar install',['install','--prefix',localPrefix,'--offline','--no-audit','--no-fund',tarPath]);
  const tarBinary=join(installedRoot(tarPrefix),'rust/build/npm-cli/krds-lint.exe');
  assert.equal(sha(await regular(tarBinary)),sha(await regular(join(source,'rust/build/npm-cli/krds-lint.exe'))));
  report.tar_install_verified=true;
  const fixture=join(out,'cli-fixtures'); await mkdir(fixture);
  await writeFile(join(fixture,'clean.txt'),'안녕하세요. 신청서를 제출해 주세요.\n');
  await writeFile(join(fixture,'issues.txt'),'귀하께서는 해당 사안을 상기하여 주시기 바랍니다.\n');
  await mkdir(join(fixture,'docs')); await writeFile(join(fixture,'docs','a.txt'),'귀하\n'); await writeFile(join(fixture,'docs','b.txt'),'안녕하세요.\n');
  await mkdir(join(fixture,'empty')); await writeFile(join(fixture,'binary.dat'),Buffer.from([0,1,2,3]));
  await mkdir(join(fixture,'node_modules')); await writeFile(join(fixture,'node_modules','ignored.txt'),'귀하\n');
  const tests=[
    {id:'help',args:['--help']},{id:'short-help',args:['-h']},
    {id:'stdin-clean',args:[],input:'안녕하세요. 신청서를 제출해 주세요.\n'},
    {id:'stdin-issues',args:[],input:'귀하께서는 해당 사안을 상기하여 주시기 바랍니다.\n'},
    {id:'stdin-json',args:['--json'],input:'귀하 😀 안녕하세요.\n'},
    {id:'empty-stdin',args:[],input:''},{id:'whitespace-stdin',args:['--json'],input:' \t\n'},
    {id:'file-clean',args:['clean.txt']},{id:'file-issues',args:['issues.txt']},
    {id:'file-json',args:['--json','issues.txt']},{id:'directory',args:['docs']},
    {id:'directory-json',args:['--json','docs']},{id:'multi-files',args:['clean.txt','issues.txt']},
    {id:'multi-files-json',args:['--json','clean.txt','issues.txt']},
    {id:'empty-directory',args:['empty']},{id:'binary-input',args:['binary.dat']},
    {id:'missing-file',args:['absent.txt']},{id:'skip-node-modules',args:['--json','.']},
  ];
  const emptyPath=join(out,'no-interpreters'); await mkdir(emptyPath);
  for (const test of tests) {
    const input=Buffer.from(test.input || '');
    const options={cwd:fixture,input,expect:null};
    const expected=await invoke('original installed CLI '+test.id,entry(originalPrefix),test.args,options);
    for (const [kind,path] of [['native-source',entry(sourcePrefix)],['native-tar',entry(tarPrefix)],['native-local-tar',join(localPrefix,'node_modules/.bin',process.platform==='win32'?'krds-lint.cmd':'krds-lint')],['native-without-interpreters',tarBinary]]) {
      const actual=await invoke(kind+' '+test.id,path,test.args,{...options,...(kind==='native-without-interpreters'?{env:{...process.env,PATH:emptyPath}}:{})});
      assert.equal(actual.status,expected.status,kind+' '+test.id+' exit code');
      assert.deepEqual(actual.stdout,expected.stdout,kind+' '+test.id+' stdout');
      assert.deepEqual(actual.stderr,expected.stderr,kind+' '+test.id+' stderr');
      report.cases.push({id:test.id,kind,expected:expected.event,actual:actual.event,all_channels_exact:true});
    }
  }
  const tampered=join(out,'tampered'); await mkdir(tampered);
  await retainedCommand('extract exact tar into new negative fixture','tar',['-xzf',tarPath,'-C',tampered]);
  const altered=join(tampered,'package','rust/build/npm-cli/krds-lint.exe');
  const alteredBytes=await regular(altered); alteredBytes[alteredBytes.length-1]^=1; await writeFile(altered,alteredBytes);
  const negativePack=join(out,'negative-packed'); await mkdir(negativePack);
  const negative=await npmRun('pack tampered fixture without rerunning its producer',['pack','--ignore-scripts','--json','--pack-destination',negativePack,join(tampered,'package')]);
  const negativeTar=join(negativePack,JSON.parse(negative.stdout)[0].filename);
  const refusal=await npmRun('tampered prebuilt installation must refuse',['install','--global','--prefix',join(out,'negative-prefix'),'--offline','--no-audit','--no-fund',negativeTar],{expect:null});
  assert.notEqual(refusal.status,0); assert.match(refusal.stderr.toString(),/Installed native CLI package does not match its sealed bytes and host/);
  report.tampered_tar_rejected=true;
  const localRefusal=await npmRun('tampered local prebuilt installation must refuse',['install','--prefix',join(out,'negative-local-prefix'),'--offline','--no-audit','--no-fund',negativeTar],{expect:null});
  assert.notEqual(localRefusal.status,0); assert.match(localRefusal.stderr.toString(),/Installed native CLI package does not match its sealed bytes and host/);
  report.tampered_local_tar_rejected=true;
  assert.equal(sha(await regular(tarBinary)),report.native_binary.sha256,'qualified installed bytes changed');
  assert.equal(sha(await regular(manifestPath)),sha(manifestRaw),'immutable upstream manifest changed');
  for (const [relative, expected] of Object.entries(manifest.all_upstream_tracked_files)) {
    const raw=await regular(join(reference,'rust/upstream-reference/fd64901/source',relative));
    assert.equal(raw.length,expected.bytes,relative); assert.equal(sha(raw),expected.sha256,relative);
  }
  report.immutable_upstream_source_unchanged=true;
} catch (error) {
  report.failures.push({error:error.stack});
  process.stderr.write(error.stack+'\n');
} finally {
  report.passed=report.failures.length===0 && report.source_install_verified && report.tar_install_verified && report.tampered_tar_rejected && report.tampered_local_tar_rejected && report.cases.length===72;
  await writeFile(reportPath,JSON.stringify(report,null,2)+'\n');
}
process.stdout.write(JSON.stringify({passed:report.passed,cases:report.cases.length,failures:report.failures.length,report:reportPath})+'\n');
if (!report.passed) process.exitCode=1;
