// Characterization only: these calls reach the original functions and CLIs.
import assert from 'node:assert/strict';
import test from 'node:test';
import * as reference from './native.ts';
test('navigation markers retain UTF16 positions and exact surrounding content',()=>{
 const value=JSON.parse(reference.navApi(JSON.stringify({fn:'readMarkerRegion',args:['한국😀\n  <!-- gnb:start -->old<!-- gnb:end -->','gnb']})));
 assert.equal(value.value.index,5);
 assert.equal(value.value.indent,'  ');
});
test('prompt matching keeps regex metacharacters literal and exact markup',()=>{
 const value=JSON.parse(reference.promptApi(JSON.stringify({fn:'extractSnippets',args:['<p data-principle="a.b">한국😀</p><p data-principle="axb">skip</p>','a.b']})));
 assert.deepEqual(value.value,['<p data-principle="a.b">한국😀</p>']);
});
test('navigation CLI treats a missing print path as an authored error',()=>{
 const value=JSON.parse(reference.navCli(JSON.stringify({args:['--print']})));
 assert.equal(value.code,2);
 assert.match(value.stdout,/--print 에 파일 경로가 필요합니다/);
 assert.equal(value.stderr,'');
});
test('prompt CLI missing source returns success without writes',()=>{
 const value=JSON.parse(reference.promptCli(JSON.stringify({files:{'principles/no-translation/index.html':'한국😀'}})));
 assert.equal(value.stdout,'prompt-library.html not found — nothing to sync\n');
 assert.equal(value.code,0);
 assert.equal(value.files['principles/no-translation/index.html'],'한국😀');
});
