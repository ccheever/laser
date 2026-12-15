const fs = require("node:fs");
const bytes = fs.readFileSync(process.env.S + "/run.wasm");
const w = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports;
const p = w.__heap_base.value;
w.memory.grow(1);
let n = 0;
for (const [name, run] of Object.entries(w)) {
    if (!name.startsWith("laser_test_ca_")) continue;
    const result = new Uint8Array(w.memory.buffer, p, 1);
    result[0] = 0;
    if (run(p) !== 0 || result[0] !== 1) throw Error(name);
    n++;
}
if (!n) throw Error("missing exports");
console.log(n, "Wasm tests passed");
