// Original workflow characterization, build-excluded from every Rust product.
import fs from 'node:fs';
import path from 'node:path';
import os from 'node:os';
import cp from 'node:child_process';
import {fileURLToPath} from 'node:url';
const here=path.dirname(fileURLToPath(import.meta.url));
function step(file,name) {
  const source=fs.readFileSync(path.join(here,'original',file),'utf8');
  const start=source.indexOf(`      - name: ${name}`);
  if (start<0) throw new Error(`missing original step ${name}`);
  const run=source.indexOf('        run: |',start)+'        run: |'.length;
  let end=source.indexOf('\n      - name:',run);
  if(end<0) end=source.length;
  return source.slice(run,end).split('\n').map(line=>line.startsWith('          ')?line.slice(10):line).join('\n');
}
export function program(tool) {
  if(tool==='collect') return step('krds-lint.yml','변경된 파일 목록 수집')
    .replaceAll('${{ github.event_name }}','$GITHUB_EVENT_NAME')
    .replaceAll('${{ github.base_ref }}','$GITHUB_BASE_REF')
    .replaceAll('${{ inputs.target_file }}','$TARGET_FILE')
    .replaceAll('/tmp/changed_files.filtered','"$LINT_FILE_FILTERED"')
    .replaceAll('/tmp/changed_files.txt','"$LINT_FILE_LIST"')
    .replaceAll('"$LINT_FILE_LIST""','"$LINT_FILE_LIST"');
  const file=tool==='summary-manual'?'ux-lint.yml':'krds-lint.yml';
  const name=tool==='summary-manual'?'린팅 결과 요약 출력':'워크플로우 요약 작성';
  return step(file,name).replace(/\$\{\{ steps\.([^.]+)\.outputs\.([^ ]+) \}\}/g,(_,step,name)=>`$OUT_${step.replaceAll('-','_')}_${name}`);
}
export function runOriginal(input) {
  if (!input || typeof input!=='object' || Array.isArray(input)) throw new TypeError('workflow scenario input must be an object');
  if (!['collect','summary','summary-manual'].includes(input.tool)) throw new TypeError('unknown workflow tool');
  const root=fs.mkdtempSync(path.join(os.tmpdir(),'krds-ci-workflow-'));
  try {
    for (const [name,value] of Object.entries(input.files||{})) {
      const full=path.join(root,name); fs.mkdirSync(path.dirname(full),{recursive:true}); fs.writeFileSync(full,value);
    }
    const mocks=path.join(root,'mocks'); fs.mkdirSync(mocks);
    for (const tool of ['git','find']) {
      fs.writeFileSync(path.join(root,`${tool}.out`),String(input[`${tool}_stdout`]||''));
      fs.writeFileSync(path.join(root,`${tool}.err`),String(input[`${tool}_stderr`]||''));
      fs.writeFileSync(path.join(mocks,tool),`#!/bin/sh\ncat "$KRDS_${tool.toUpperCase()}_OUT"\ncat "$KRDS_${tool.toUpperCase()}_ERR" >&2\nexit "$KRDS_${tool.toUpperCase()}_STATUS"\n`,{mode:0o755});
    }
    let script=program(input.tool);
    if(input.real_find) script=script.replace('find . -name','/usr/bin/find . -name');
    const scriptPath=path.join(root,'workflow.sh'); fs.writeFileSync(scriptPath,script);
    const env={PATH:`${mocks}:${process.env.PATH}`,LC_ALL:'C',...input.env,
      LINT_FILE_LIST:path.join(root,'changed'),LINT_FILE_FILTERED:path.join(root,'filtered'),
      GITHUB_OUTPUT:path.join(root,'outputs'),GITHUB_STEP_SUMMARY:path.join(root,'summary'),
    };
    for(const tool of ['git','find']) {
      env[`KRDS_${tool.toUpperCase()}_OUT`]=path.join(root,`${tool}.out`);
      env[`KRDS_${tool.toUpperCase()}_ERR`]=path.join(root,`${tool}.err`);
      env[`KRDS_${tool.toUpperCase()}_STATUS`]=String(input[`${tool}_status`]||0);
    }
    const result=cp.spawnSync('/bin/bash',['--noprofile','--norc','-e','-o','pipefail',scriptPath],{cwd:root,env,encoding:'utf8'});
    if(result.error) throw result.error;
    const writes={};
    for(const name of ['changed','filtered','outputs','summary']) if(fs.existsSync(path.join(root,name))) writes[name]=fs.readFileSync(path.join(root,name),'utf8');
    return {stdout:result.stdout,stderr:result.stderr,code:result.status,writes,effects:[]};
  } finally { fs.rmSync(root,{recursive:true,force:true}); }
}
