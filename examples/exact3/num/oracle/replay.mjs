import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
const {instance: {exports: api}} = await WebAssembly.instantiate(readFileSync('tests.wasm'));
const base = Number(api.__heap_base.value);
api.memory.grow(3);
const view = new DataView(api.memory.buffer);
const data = new Uint8Array(api.memory.buffer);
const cases = readFileSync('cases.bin');
let tests = 0;
for (const name of Object.keys(api).filter(n=>n.startsWith('laser_test_num_'))) {
  assert.equal(api[name](base),0,name);
  assert.equal(data[base],1,name);
  tests++;
}
assert(tests > 0);
let count = 0;
for (let i=0; i<cases.length;) {
  const kind = cases.readUInt32LE(i), param = cases.readUInt32LE(i+4);
  const a = cases.readBigUInt64LE(i+8), b = cases.readBigUInt64LE(i+16);
  const length = cases.readUInt32LE(i+24);
  i += 28;
  assert(i+length <= cases.length);
  view.setUint32(base,base+16,true);
  view.setUint32(base+4,length,true);
  data.set(cases.subarray(i,i+length),base+16);
  data[base+8] = 0;
  const status = api.laser_num_case(kind,param,a,b,base,base+8);
  if (status || data[base+8]!==1) throw Error(`case ${count} kind ${kind} status ${status} at ${i}`);
  i += length;
  count++;
}
console.log(`wasm32 passed ${tests} tests and ${count} K oracle records`);
