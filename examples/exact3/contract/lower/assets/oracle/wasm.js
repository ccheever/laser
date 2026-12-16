const assert = require("node:assert/strict");
const w = new WebAssembly.Instance(new WebAssembly.Module(require("fs").readFileSync("suite.wasm"))).exports;
const tests = Object.keys(w).filter(k => k.startsWith("laser_test_cl_"));
assert.equal(tests.length, Number(process.argv[2]));
// Document arenas can grow linear memory during the call. The offset
// remains valid, but memory.grow detaches the previous JavaScript view.
const ptr = w.memory.buffer.byteLength-8;
for (const name of tests) {
    new Uint8Array(w.memory.buffer)[ptr]=0;
    assert.equal(w[name](ptr),0,name);
    assert.equal(new Uint8Array(w.memory.buffer)[ptr],1,name);
}
console.log(tests.length,"Wasm replays passed");
