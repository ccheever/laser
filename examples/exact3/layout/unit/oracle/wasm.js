const fs = require("node:fs");
const assert = require("node:assert/strict");
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]));
assert.deepEqual(WebAssembly.Module.imports(mod), []);
const api = new WebAssembly.Instance(mod).exports;
const addr = Number(api.__heap_base.value);
api.memory.grow(1);
const bytes = new Uint8Array(api.memory.buffer);
const tests = Object.keys(api).filter(x => x.startsWith("laser_test_lu_"));
assert(tests.length>0);
for(const name of tests) {
    bytes[addr] = 0;
    assert.equal(api[name](addr),0,name);
    assert.equal(bytes[addr],1,name);
}
console.log(tests.length, "Wasm tests passed");
