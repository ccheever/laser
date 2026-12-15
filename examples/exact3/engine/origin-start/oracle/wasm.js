const fs = require("fs");
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]));
const api = new WebAssembly.Instance(mod).exports;
const tests = Object.keys(api).filter(x => x.startsWith("laser_test_ost_"));
if (tests.length !== Number(process.argv[3])) throw Error("missing wasm tests");
const ptr = Number(api.__heap_base.value);
if (api.memory.buffer.byteLength < ptr + 8) api.memory.grow(1);
for (const test of tests) {
    const value = new Uint8Array(api.memory.buffer, ptr, 1);
    value[0] = 0;
    if (api[test](ptr) !== 0 || value[0] !== 1) throw Error(test);
}
console.log(tests.length + " wasm32 tests passed");
