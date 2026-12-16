// Wasm passes a pointer to the (pointer, length) pair and an output pointer.
const fs = require("node:fs");
const assert = require("node:assert/strict");
const w = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports;
const base = w.memory.grow(1) * 65536;
const slice = new Uint32Array(w.memory.buffer, base, 2);
const words = new BigUint64Array(w.memory.buffer, base + 16, 7);
slice[0] = words.byteOffset;
let checks = 0;
for (const [name, width] of [["gate", 5], ["install", 5], ["result", 6]]) {
  for (const n of [0, width - 1, width, width + 1]) {
    slice[1] = n;
    words.fill(0n);
    const rc = w["laser_gv_walk_" + name](base, base + 80);
    assert.equal(rc, n === width ? 0 : 4);
    if (rc) assert.ok(words.every(v => v === 0n));
    checks++;
  }
}
for (const point of [39n, 40n]) {
  slice[1] = 6;
  words.fill(0n);
  words[0] = point;
  assert.equal(w.laser_gv_walk_result(base, base + 80), point < 40n ? 0 : 4);
  checks++;
}
console.log(checks);
