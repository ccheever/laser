const fs = require("node:fs");
const mod = new WebAssembly.Module(fs.readFileSync(process.env.S + "/schema.wasm"));
const k = new WebAssembly.Instance(mod).exports;
const ptr = k.__heap_base.value;
k.memory.grow(1);
const bytes = new Uint8Array(k.memory.buffer);
let count = 0;
for (const name of Object.keys(k).filter(n => n.startsWith("laser_test_sc_"))) {
  bytes[ptr] = 0;
  const status = k[name](ptr);
  if (status || bytes[ptr] !== 1) throw Error(name + " status " + status);
  count++;
}
if (!count) throw Error("no wasm tests");
console.log("wasm", count);
