const fs = require("fs");
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports;
const ptr = api.memory.grow(1) * 65536;
let n = 0;
for (const [name, test] of Object.entries(api)) {
    if (!name.startsWith("laser_test_")) continue;
    new Uint8Array(api.memory.buffer)[ptr] = 0;
    if (test(ptr) || new Uint8Array(api.memory.buffer)[ptr] !== 1) throw Error(name);
    n++;
}
if (!n) throw Error("no exports");
console.log(n);
