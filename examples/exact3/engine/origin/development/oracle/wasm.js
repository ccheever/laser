const fs = require("node:fs");
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]));
const api = new WebAssembly.Instance(mod).exports;
const dst = api.__heap_base.value;
api.memory.grow(1);
const memory = new Uint8Array(api.memory.buffer);
const tests = Object.keys(api).filter(name => name.startsWith("laser_test_eod_"));
if (!tests.length) throw Error("no tests exported");
for (const test of tests) {
    memory[dst] = 0;
    if (api[test](dst) !== 0 || memory[dst] !== 1) throw Error(test);
}
console.log(tests.length);
