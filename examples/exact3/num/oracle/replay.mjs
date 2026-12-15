import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
const {instance: {exports: api}} = await WebAssembly.instantiate(readFileSync(process.argv[2] ?? 'tests.wasm'));
const base = Number(api.__heap_base.value);
api.memory.grow(3);
const view = new DataView(api.memory.buffer);
const data = new Uint8Array(api.memory.buffer);
const cases = readFileSync('cases.bin');
let tests = 0;
if (!process.argv[2]) for (const name of Object.keys(api).filter(n=>n.startsWith('laser_test_num_'))) {
  assert.equal(api[name](base),0,name);
  assert.equal(data[base],1,name);
  tests++;
}
if (!process.argv[2]) assert(tests > 0);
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
  if (status || data[base+8]!==1) {
    if (process.argv[2]) {
      console.log(`refused binary case ${count} kind ${kind} status ${status}`);
      process.exit(3);
    }
    throw Error(`case ${count} kind ${kind} status ${status} at ${i}`);
  }
  i += length;
  count++;
}
if (process.argv[2]) process.exit(0);
console.log(`wasm32 passed ${tests} tests and ${count} K oracle records`);

// Exercise the standalone library independently of the test module.
// Supply raw bits, including negative zero and all classes of NaN.
const {instance: {exports: lib}} = await WebAssembly.instantiate(readFileSync('num.wasm'));
const heap = Number(lib.__heap_base.value);
lib.memory.grow(1);
const v = new DataView(lib.memory.buffer);
v.setUint32(heap,heap+48,true);
v.setUint32(heap+4,64,true);
let strings=0;
let state=123456789n;
for (let i=0;i<20000;i++) {
  state=BigInt.asUintN(64,state*6364136223846793005n+1n);
  v.setBigUint64(heap+8,state,true);
  const expected=String(v.getFloat64(heap+8,true));
  assert.equal(lib.laser_num_js(heap,state,heap+16),0);
  assert.equal(v.getUint32(heap+32,true),0);
  const len=v.getUint32(heap+16,true);
  assert.equal(v.getUint32(heap+20,true),64-len);
  assert.equal(v.getBigUint64(heap+24,true),BigInt(len));
  assert.equal(Buffer.from(lib.memory.buffer,heap+48,len).toString(),expected);
  strings++;
}
console.log(`standalone wasm32 matched ${strings} Node strings`);
