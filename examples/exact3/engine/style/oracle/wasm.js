const fs = require('node:fs');
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports;
const p = api.__heap_base.value;
api.memory.grow(1);
const bytes = new Uint8Array(api.memory.buffer);
const tests = Object.keys(api).filter(key => key.startsWith('laser_test_'));
if (!tests.length) throw Error('no tests');
const fault = process.argv[3] === '--mutant';
if (fault && Number(process.argv[4]) !== tests.length) throw Error('incomplete test inventory');
for (const key of tests) {
  bytes[p] = 0;
  let status;
  try {
    status = api[key](p);
  } catch (err) {
    if (!(err instanceof WebAssembly.RuntimeError) || !fault) throw err;
    status = 'trap';
  }
  if (status !== 0 || bytes[p] !== 1) {
    if (!fault) throw Error(key + ' status ' + status);
    console.log('refused', key, status);
    process.exit(0);
  }
}
if (fault) throw Error('Wasm mutant survived');
console.log(tests.length, 'Wasm tests passed');
