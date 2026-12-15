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
// Six disjoint columns, including one guard word at the end of each.
api.memory.grow(2);
const view = new DataView(api.memory.buffer);
const columns = Array.from({length: 6}, (_, i) => addr + 8*i);
const [base, lower, upper, grow, shrink, dst] = columns;
const status = addr + 48;
const start = descriptor => addr + 64 + (descriptor-addr)/8 * 4098*4;
const out = new Int32Array(api.memory.buffer, start(dst), 4098);
let checks = 0;
for (const n of [0, 1, 4095, 4096, 4097]) {
    for (const descriptor of columns) {
        view.setUint32(descriptor, start(descriptor), true);
        view.setUint32(descriptor+4, n, true);
    }
    for (const descriptor of [grow,shrink])
        new Float32Array(api.memory.buffer, start(descriptor), n).fill(1);
    for (const descriptor of [base,lower,upper])
        new Int32Array(api.memory.buffer, start(descriptor), n).fill(descriptor===upper ? 2 : 0);
    // With a total of n and n equal weights both rules deliver one per row.
    for (const rule of [0,1]) {
        for (const solve of [
            () => api.laser_lu_distribute(n,grow,rule,dst,status),
            () => api.laser_lu_flex(n,base,lower,upper,grow,shrink,rule,dst,status)
        ]) {
            out.fill(-123);
            view.setUint32(status,99,true);
            assert.equal(solve(),0);
            assert.equal(view.getUint32(status,true),n>4096 ? 8 : 0);
            for (let i=0; i<out.length; ++i)
                assert.equal(out[i],n<=4096 && i<n ? 1 : -123);
            ++checks;
        }
    }
}
console.log(checks, "Wasm boundary checks passed at 0, 1, 4095, 4096, 4097 rows");
console.log("Wasm oversize refusal preserved destination");
