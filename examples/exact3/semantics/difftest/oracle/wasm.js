const fs = require("node:fs");
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]));
const api = new WebAssembly.Instance(mod).exports;
const ptr = api.memory.grow(1) * 65536;
const view = new DataView(api.memory.buffer);
let count = 0;
for (const [name, run] of Object.entries(api)) {
    if (!name.startsWith("laser_test_dt_")) continue;
    view.setUint32(ptr, 0xffffffff, true);
    const status = run(ptr);
    const result = view.getUint32(ptr, true);
    if (status || result) throw new Error(`${name} status=${status} result=${result}`);
    count++;
}
if (!count) throw new Error("no wasm replays");
console.log(count);
