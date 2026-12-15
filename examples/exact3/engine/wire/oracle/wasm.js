const fs = require('node:fs');
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports;
const p = api.__heap_base.value;
api.memory.grow(1);
const bytes = new Uint8Array(api.memory.buffer);
const tests = Object.keys(api).filter(key => key.startsWith('laser_test_'));
if (!tests.length) throw Error('no tests');
for (const key of tests) {
  bytes[p] = 0;
  const status = api[key](p);
  if (status !== 0 || bytes[p] !== 1) throw Error(key + ' status ' + status);
}
console.log(tests.length, 'Wasm tests passed');
