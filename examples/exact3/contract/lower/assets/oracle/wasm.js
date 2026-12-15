const assert = require("node:assert/strict");
const w = new WebAssembly.Instance(new WebAssembly.Module(require("fs").readFileSync("suite.wasm"))).exports;
const tests = Object.keys(w).filter(k => k.startsWith("laser_test_cl_"));
assert.equal(tests.length, Number(process.argv[2]));
const mem = new Uint8Array(w.memory.buffer);
const ptr = mem.length-8;
for (const name of tests) {
    mem[ptr]=0;
    assert.equal(w[name](ptr),0,name);
    assert.equal(mem[ptr],1,name);
}
console.log(tests.length,"Wasm replays passed");
