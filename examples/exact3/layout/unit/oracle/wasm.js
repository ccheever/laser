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
// Two Wasm slice descriptors. Point both to disjoint valid memory.
api.memory.grow(1);
const u32 = new DataView(api.memory.buffer);
for (const [descriptor, base] of [[addr,addr+64],[addr+8,addr+20000]]) {
    u32.setUint32(descriptor,base,true);
    u32.setUint32(descriptor+4,4097,true);
}
u32.setUint32(addr+20000,123,true);
assert.equal(api.laser_lu_distribute(7,addr,1,addr+8,addr+16),0);
assert.equal(u32.getUint32(addr+16,true),8);
assert.equal(u32.getUint32(addr+20000,true),123);
console.log("Wasm oversize refusal preserved destination");
