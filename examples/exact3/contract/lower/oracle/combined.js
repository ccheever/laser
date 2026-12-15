// Feed a body only after the joined K requests its name. Re-read the
// Wasm memory after each call since an arena allocation may grow it.
const assert = require("node:assert/strict");
const fs = require("node:fs");
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("combined.wasm"))).exports;
const result = api.memory.buffer.byteLength;
api.memory.grow(1);
const mem = () => new DataView(api.memory.buffer);
let cursor = result + 8;
function slice(count, width) {
  const descriptor = cursor;
  mem().setUint32(descriptor, descriptor + 8, true);
  mem().setUint32(descriptor + 4, count, true);
  cursor += 8 + ((count * width + 7) & ~7);
  return descriptor;
}
const graph = slice(59, 1);
const data = graph + 8;
const state = slice(3, 4);
const slots = slice(17, 8);
const words = slice(128, 8);
const bytes = slice(64, 1);
mem().setUint32(graph + 4, 22, true);
mem().setUint8(data, 6);
mem().setUint32(data + 1, 17, true);
mem().setUint32(data + 17, 1, true);
mem().setUint8(data + 21, 97);
assert.equal(api.laser_cl_styles_fold_next(graph, state, slots, 0, result), 0);
assert.equal(mem().getBigUint64(result, true), 0x100000011n);
mem().setUint32(graph + 4, 59, true);
mem().setUint8(data + 22, 3);
mem().setUint32(data + 23, 39, true);
mem().setUint32(data + 27, 3, true);
new Uint8Array(api.memory.buffer, data + 39, 3).set(Buffer.from("ink"));
mem().setUint8(data + 42, 7);
mem().setUint32(data + 51, 22, true);
assert.equal(api.laser_cl_styles_fold_next(graph, state, slots, 42, result), 0);
assert.equal(mem().getBigUint64(result, true), 0n);
assert.equal(mem().getUint32(data + 1, true), 42);
assert.equal(api.laser_cl_styles_fold(graph, 0, words, bytes, result), 0);
assert.equal(mem().getUint32(result, true), 0);
const range = mem().getBigUint64(words + 8 + 7 * 8, true);
assert.equal(range & 0xffffffffn, 3n);
assert.equal(Buffer.from(api.memory.buffer, bytes + 8 + Number(range >> 32n), 3).toString(), "ink");
console.log("3 joined Wasm calls passed");
