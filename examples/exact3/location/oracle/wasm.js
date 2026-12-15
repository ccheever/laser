const fs = require("node:fs");
const moduleBytes = fs.readFileSync(process.argv[2]);
const wasm = new WebAssembly.Instance(new WebAssembly.Module(moduleBytes)).exports;
const p = wasm.memory.grow(1) * 65536;
let tests = 0;
for (const [name, test] of Object.entries(wasm)) {
    if (!name.startsWith("laser_test_loc_")) continue;
    const status = test(p);
    if (status !== 0 || new Uint8Array(wasm.memory.buffer)[p] !== 1)
        throw Error(name + " status " + status);
    tests++;
}
if (!tests) throw Error("missing test exports");
console.log(tests + " Wasm tests passed");
