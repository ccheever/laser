import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
const {instance:{exports:r}}=await WebAssembly.instantiate(readFileSync(process.argv[2]));
const rows=readFileSync(process.argv[3],'utf8').trimEnd().split('\n');
for(const line of rows){
  const [hex,expected]=line.split(':');
  const input=Buffer.from(hex,'hex');
  const ptr=r.prepare(input.length);
  assert(ptr);
  new Uint8Array(r.memory.buffer,ptr,input.length).set(input);
  const start=r.parse(),len=r.size();
  if(!start) assert.equal(len,0);
  const actual=start?Buffer.from(r.memory.buffer,start,len).toString('hex'):'-';
  assert.equal(actual,expected,hex.slice(0,100));
}
assert.equal(r.prepare(16385),0);
console.log(rows.length);
