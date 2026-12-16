const fs = require("node:fs");
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports;
const tests = JSON.parse(fs.readFileSync(process.argv[3])).entries[0].tests;
const ptr = api.memory.grow(1) * 65536;
const result = new Uint8Array(api.memory.buffer, ptr, 1);
for (const {name} of tests) {
    result[0] = 0;
    const status = api["laser_" + name](ptr);
    if (status || result[0] !== 1) throw Error(name + " status " + status);
}
