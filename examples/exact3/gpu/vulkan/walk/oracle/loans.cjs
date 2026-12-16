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
for (const point of [39n, 40n, 4294967296n]) {
  slice[1] = 6;
  words.fill(0n);
  words[0] = point;
  if (point >= 40n) words[2] = 2n; // Invalid point takes precedence over an invalid flag.
  const before = words.slice();
  assert.equal(w.laser_gv_walk_result(base, base + 80), point < 40n ? 0 : 4);
  if (point >= 40n) assert.deepEqual(words, before);
  checks++;
}
// Every invalid scalar must leave the complete loan untouched.
const max = 4294967295n;
const output = new Uint32Array(w.memory.buffer, base + 80, 1);
for (const [name, width, limits] of [
  ["gate", 5, [max, 1n, 1n, max]],
  ["result", 6, [null, max, 1n]],
  ["install", 5, [max, max, max, 2n, max]],
]) {
  slice[1] = width;
  limits.forEach((limit, i) => {
    if (limit === null) return;
    for (const value of [limit, limit + 1n, 0xffffffffffffffffn]) {
      words.fill(0n);
      words.fill(77n, limits.length);
      words[i] = value;
      const before = words.slice();
      output[0] = 99;
      assert.equal(w["laser_gv_walk_" + name](base, base + 80), 0);
      assert.equal(output[0] === 3, value > limit);
      if (value > limit) assert.deepEqual(words, before);
      checks++;
    }
  });
}
console.log(checks);
