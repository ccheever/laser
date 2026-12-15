const fs = require('node:fs');
const moduleBytes = fs.readFileSync(process.argv[2]);
const api = new WebAssembly.Instance(new WebAssembly.Module(moduleBytes), {}).exports;
const tests = Object.keys(api).filter(name => name.startsWith("laser_test_gr_"));
if (tests.length !== Number(process.argv[3])) throw Error("missing Wasm test exports");
const word = new Uint32Array(api.memory.buffer, 16, 1);
for (const name of tests) {
    word[0] = 0xffffffff;
    const status = api[name](word.byteOffset);
    if (status || word[0]) throw Error(name + " status " + status + " event " + word[0]);
}
console.log(tests.length + " Wasm batches passed");
