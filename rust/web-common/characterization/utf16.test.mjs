import test from 'node:test';
import assert from 'node:assert/strict';
import {utf16Api} from './utf16.ts';
test('navigation preserves unpaired surrogate units between path segments',()=>{
 const value=JSON.parse(utf16Api(JSON.stringify({fn:'normalizePath',value:'/krds-ux-writing/한국\ud800/index.html?😀'})));
 assert.equal(value,'/한국\ud800');
 assert.equal(value.charCodeAt(3),0xd800);
});
test('full rows preserve independent high and low surrogate characters',()=>{
 const value=JSON.parse(utf16Api(JSON.stringify({fn:'fullRows',value:{entries:[{banned:'한국\ud800',alt:'\udc00😀'}]}})));
 assert.ok(value.includes('한국\ud800'));
 assert.ok(value.includes('\udc00😀'));
});
test('invalid transport JSON throws the native SyntaxError',()=>{assert.throws(()=>utf16Api('{'),SyntaxError);});
