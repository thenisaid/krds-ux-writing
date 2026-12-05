import test from 'node:test';
import assert from 'node:assert/strict';
import {scenario} from '../index.ts';
test('missing base ref blocks even when the file has no errors',async()=>{
  const result=await scenario({tool:'run',random:0,list:'a.md\n',files:{'a.md':'안녕하세요.'},baseRef:'main',baseValid:false});
  assert.equal(result.code,1);
  assert.match(result.stdout,/fail-closed/);
  assert.match(result.writes.GITHUB_OUTPUT,/new_errors=1\n/);
});
test('existing Bot report is updated while human and unrelated reports remain',async()=>{
  const result=await scenario({tool:'comment',comments:[{id:1,user:{type:'User'},body:'<!-- krds-lint-comment -->'},{id:2,user:{type:'Bot'},body:'<!-- krds-lint-comment -->'}]});
  assert.equal(result.effects.length,2);
  assert.equal(result.effects[1].op,'updateComment');
  assert.equal(result.effects[1].args.comment_id,2);
  assert.match(result.effects[1].args.body,/신규 오류 없음/);
});
test('manual HTML cleanup retains emoji columns and Korean diagnostics',async()=>{
  const result=await scenario({tool:'manual',files:{'a.html':'<p>😀귀하</p>'},env:{TARGET_FILE:'a.html',GITHUB_OUTPUT:'outputs'}});
  assert.equal(result.code,0);
  assert.match(result.stdout,/📄 a.html/);
  assert.match(result.stdout,/총 오류: 1건/);
  assert.match(result.writes.outputs,/total_errors=1/);
});
