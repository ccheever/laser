const fs = require("node:fs");
const bytes = fs.readFileSync(process.env.S + "/" + (process.argv[3] || "engine") + ".wasm");
const m = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports;
const base = m.__heap_base.value;
m.memory.grow(1);
// Arena growth can detach a previously acquired view of linear memory.
let count = 0;
for (const [name,fn] of Object.entries(m)) {
    if (!name.startsWith("laser_test_gp_")) continue;
    new Uint8Array(m.memory.buffer)[base] = 0;
    if (fn(base) || new Uint8Array(m.memory.buffer)[base] !== 1) throw Error(name);
    count++;
}
if (count !== +process.argv[2]) throw Error(count);
