import {test} from 'node:test';
import assert from 'node:assert/strict';
import * as api from './functional.ts';

test('navigation keeps segment boundaries and Korean code points',()=>{
  assert.equal(api.normalizePath(JSON.stringify('/krds-ux-writing//dictionary/full.HTML?가=😀#내용')),'/dictionary/full');
  assert.equal(api.activeTabFor(JSON.stringify('/lint-x.html')),'null');
  assert.equal(api.activeSubFor(JSON.stringify('/dictionary/full.html')),'"dictionary-full"');
  assert.equal(api.labelProblems(JSON.stringify('😀')),'["2자 미만"]');
});
test('archive parses repeated principle codes and emoji without rewriting text',()=>{
  const rows=JSON.parse(api.parseDerivedGuide('## Cycle 2\n### H7 — 오류 😀 ★★★ [A/B/A]\n**원문**: 실패하였습니다\n**수정 제안**: 다시 시도해 주세요.'));
  assert.equal(rows.length,1);assert.equal(rows[0].title,'오류 😀');assert.equal(rows[0].principle,'A/B');assert.equal(rows[0].recommendation,'다시 시도해 주세요.');assert.equal(rows[0].aiConfigurator,true);
});
test('base prefix keeps query/hash and resolves actual script URL',()=>{
  const result=JSON.parse(api.basePaths(JSON.stringify({scriptSrc:'/preview/shared/base-path.js',href:'https://example.test/preview/index.html'}),JSON.stringify('/krds-ux-writing#가😀')));
  assert.equal(result.siteRootPath,'/preview');assert.equal(result.normalize,'/preview/#가😀');assert.equal(result.relative,'/#가😀');
});
test('dictionary keeps order and fallback categories',()=>{
  const result=JSON.parse(api.buildFullEntries(JSON.stringify({entries:[{banned:'😀',cat:'외래어'},{banned:'한국',cat:'새 분류'}]})));
  assert.deepEqual(result.map(x=>[x.banned,x.cat]),[['😀','foreign'],['한국','admin']]);assert.equal(api.normalizeDictionary(JSON.stringify('한 국\u00a0😀')),'한국😀');
});
test('invalid JSON retains a thrown SyntaxError',()=>{assert.throws(()=>api.normalizePath('{'),SyntaxError);});
