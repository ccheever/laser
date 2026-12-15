const fs = require("node:fs");
const moduleBytes = fs.readFileSync(process.argv[2]);
const api = new WebAssembly.Instance(new WebAssembly.Module(moduleBytes)).exports;
const ptr = api.memory.grow(1) * 65536;
const byte = new Uint8Array(api.memory.buffer, ptr, 1);
let count = 0;
for (const [name, run] of Object.entries(api)) {
    if (!name.startsWith("laser_test_color_")) continue;
    byte[0] = 0;
    const status = run(ptr);
    if (status || byte[0] !== 1) throw Error(name + " status " + status);
    ++count;
}
if (count !== Number(process.argv[3])) throw Error("Unexpected test count " + count);
console.log("Wasm32 passed", count);
