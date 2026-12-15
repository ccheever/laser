const fs = require("node:fs");
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]));
const api = new WebAssembly.Instance(mod).exports;
const ptr = api.memory.grow(1) * 65536;
let view = new DataView(api.memory.buffer);
let count = 0;
for (const [name, run] of Object.entries(api)) {
    if (!name.startsWith("laser_test_dt_")) continue;
    view.setUint32(ptr, 0xffffffff, true);
    const status = run(ptr);
    if (view.buffer !== api.memory.buffer) view = new DataView(api.memory.buffer);
    const result = view.getUint32(ptr, true);
    if (status || result) throw new Error(`${name} status=${status} result=${result}`);
    count++;
}
if (!count) throw new Error("no wasm replays");
console.log(count);
if (process.argv[3] === "strings") {
    // Each rejected call can trap. Give the next call fresh Wasm state.
    for (let op = 0; op < 6; op++) {
        const scope = new WebAssembly.Instance(mod).exports;
        const dst = scope.memory.grow(1) * 65536;
        let status;
        try {
            status = scope.laser_dt_strings_invalid(op, dst);
        } catch (e) {
            if (e instanceof WebAssembly.RuntimeError) continue;
            throw e;
        }
        if (!status) throw new Error("accepted invalid strings cursor " + op);
    }
}
