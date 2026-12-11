import test from 'node:test';
import assert from 'node:assert/strict';
import {graphBoundary} from './graph-boundary.ts';
test('null graph constructors retain their first property error', () => {
  assert.deepEqual(JSON.parse(graphBoundary(JSON.stringify({fn:'buildVisNode',value:null}))),
    {error:{name:'TypeError',message:"Cannot read properties of null (reading 'id')"}});
  assert.deepEqual(JSON.parse(graphBoundary(JSON.stringify({fn:'buildVisEdge',absent:true}))),
    {error:{name:'TypeError',message:"Cannot read properties of undefined (reading 'from')"}});
});
test('color concatenation uses the original default primitive hint', () => {
  const result = JSON.parse(graphBoundary(JSON.stringify({fn:'buildVisNode',value:{id:'한국😀',type:'term'},
    colorObject:{primitive:'한국😀',string:'다른 값'}})));
  assert.equal(result.value.color.background,'한국😀60');
});
