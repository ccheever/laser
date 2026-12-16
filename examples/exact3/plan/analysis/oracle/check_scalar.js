const fs = require("node:fs");
const name = process.argv[2];
const moduleBytes = fs.readFileSync(name + ".wasm");
const lib = new WebAssembly.Instance(new WebAssembly.Module(moduleBytes)).exports;
const address = lib.memory.grow(1) * 65536;
const view = new DataView(lib.memory.buffer);
function call(fn, ...args) {
    if (fn(...args, address) !== 0) throw new Error("Wasm trap");
    console.log(view.getUint32(address, true));
}
if (name === "integrated") call(lib.laser_pa_development_linked);
for (let i = 0; i < 256; ++i) call(lib.laser_pa_authority, i);
for (const i of [0x7fffffff, 0x80000000, 0xffffffff]) call(lib.laser_pa_authority, i);
