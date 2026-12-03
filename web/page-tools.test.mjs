import test from 'node:test';
import assert from 'node:assert/strict';
import {cleanPageLink,cropRegion,scanLink} from './page-tools.mjs';
test('preserves raw fields, repeated values, and fragments',()=>{
 assert.equal(cleanPageLink('https://example.com/a?x=1%20a&utm_source=mail&x=two+words&fbclid=42#keep'), 'https://example.com/a?x=1%20a&x=two+words#keep');
 assert.equal(cleanPageLink('https://example.com?%75tm_medium=foo#here'), 'https://example.com#here');
 assert.equal(cleanPageLink('https://example.com/?v=123&list=456&si=abc'),'https://example.com/?v=123&list=456&si=abc');
});
test('does not alter known signed links',()=>{
 for(const signed of ['X-Amz-Signature','access_token','Signature','X-Goog-Date']){
  const url='https://example.com?utm_source=a&'+signed+'=abc';
  assert.equal(cleanPageLink(url),url);
 }
});
test('only explicit HTTP(S) destinations without credentials or deceptive controls are openable',()=>{
 for(const value of ['example.com','//example.com','javascript:void(0)','file:///value','https://a@b.com','https://example.com\\evil','https://tauri.localhost./','https://example.com/\u202eevil','http://example.com/\nfoo'])assert.equal(scanLink(value),null,value);
 assert.deepEqual(scanLink('https://bücher.example:8443/a'),{url:'https://xn--bcher-kva.example:8443/a',host:'xn--bcher-kva.example:8443'});
});
test('reverse and out-of-bounds selections are clipped to image pixels',()=>{
 assert.deepEqual(cropRegion({x:120.7,y:75},{x:-3,y:5.5},100,60),{x:0,y:5,width:100,height:55});
});