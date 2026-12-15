const fs = require("node:fs");
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("run.wasm"))).exports;
const result = new Uint8Array(api.memory.buffer);
let count = 0;
for (const [key, test] of Object.entries(api)) {
  if (!key.startsWith("laser_test_")) continue;
  result[64] = 0;
  if (test(64) || result[64] !== 1) throw new Error(key);
  count++;
}
console.log(count);
