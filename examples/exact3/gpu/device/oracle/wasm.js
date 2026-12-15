const fs = require("node:fs");
const m = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.env.S+"/device.wasm"))).exports;
const p = Number(m.__heap_base.value);
m.memory.grow(1);
let count = 0;
for (const name of Object.keys(m).filter(x=>x.startsWith("laser_test_gd_"))) {
    if (m[name](p) || !new Uint8Array(m.memory.buffer)[p]) throw Error(name);
    count++;
}
console.log(count, "wasm tests");
