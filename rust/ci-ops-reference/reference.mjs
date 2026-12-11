// The archived source is byte-identical to the base workflow, not a reimplementation.
import fs from 'node:fs';
import path from 'node:path';
import cp from 'node:child_process';
import {fileURLToPath} from 'node:url';
const here = path.dirname(fileURLToPath(import.meta.url));
const fixture = path.join(here, 'fixture');
export function program(tool) {
  const [file, label] = tool === 'sync-commit'
    ? ['sync-prompts.yml', 'Commit if changed']
    : ['deploy-vercel.yml', tool === 'deploy-capture' ? 'Vercel Production 배포' : '배포 결과 요약'];
  const source = fs.readFileSync(path.join(here, '../reference-workflows', file), 'utf8');
  const start = source.indexOf(`      - name: ${label}\n`);
  if (start < 0) throw new Error(`original step missing: ${label}`);
  const run = source.indexOf('        run: |\n', start) + '        run: |\n'.length;
  const body = [];
  for (const line of source.slice(run).split('\n')) {
    if (line.trim() && !line.startsWith('          ')) break;
    body.push(line.startsWith('          ') ? line.slice(10) : line);
  }
  return body.join('\n')
    .replaceAll('${{ secrets.VERCEL_TOKEN }}', '$VERCEL_TOKEN')
    .replaceAll('${{ github.ref_name }}', '$KRDS_REF_NAME')
    .replaceAll('${{ github.sha }}', '$KRDS_SHA')
    .replaceAll('${{ steps.deploy.outputs.deploy_url }}', '$KRDS_DEPLOY_URL');
}
export function runOriginal(input) {
  if (!input || typeof input !== 'object' || Array.isArray(input)) throw new TypeError('workflow operation input must be an object');
  if (!['sync-commit', 'deploy-capture', 'deploy-summary'].includes(input.tool)) throw new TypeError('unknown workflow operation');
  fs.rmSync(fixture, {recursive:true, force:true});
  fs.mkdirSync(path.join(fixture, 'mocks'), {recursive:true});
  fs.writeFileSync(path.join(fixture, 'case.json'), JSON.stringify(input));
  fs.writeFileSync(path.join(fixture, 'workflow.sh'), program(input.tool));
  const mock = `#!${process.execPath}\nconst fs=require('node:fs'); const input=JSON.parse(fs.readFileSync(process.env.KRDS_OPS_CASE)); const args=process.argv.slice(2); const command=require('node:path').basename(process.argv[1]); fs.appendFileSync(process.env.KRDS_OPS_TRACE, JSON.stringify({command,args})+'\\n'); const key=command==='vercel'?'vercel':args[0]==='config'?(args[1]==='user.name'?'configure-name':'configure-email'):args[0]; const result=input.results?.[key]||{}; process.stdout.write(String(result.stdout||'')); process.stderr.write(String(result.stderr||'')); process.exit(result.code||0);\n`;
  for (const name of ['git', 'vercel']) fs.writeFileSync(path.join(fixture, 'mocks', name), mock, {mode:0o755});
  const env = {...process.env, ...input.env, PATH:path.join(fixture, 'mocks')+':'+process.env.PATH,
    GITHUB_OUTPUT:path.join(fixture, 'output'), GITHUB_STEP_SUMMARY:path.join(fixture, 'summary'),
    KRDS_OPS_CASE:path.join(fixture, 'case.json'), KRDS_OPS_TRACE:path.join(fixture, 'trace')};
  const result = cp.spawnSync('/bin/bash', ['--noprofile','--norc','-e','-o','pipefail',path.join(fixture,'workflow.sh')], {env,cwd:fixture,encoding:'utf8'});
  if (result.error) throw result.error;
  const writes = {};
  for (const name of ['output','summary']) if (fs.existsSync(path.join(fixture,name))) writes[name]=fs.readFileSync(path.join(fixture,name),'utf8');
  const effects = fs.existsSync(path.join(fixture,'trace')) ? fs.readFileSync(path.join(fixture,'trace'),'utf8').trim().split('\n').map(JSON.parse) : [];
  return {stdout:result.stdout,stderr:result.stderr,code:result.status,writes,effects};
}
