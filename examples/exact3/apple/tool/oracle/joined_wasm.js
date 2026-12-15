// Exercise the generated aggregate's public scalar and slice ABI directly.
const fs = require("node:fs")
const assert = require("node:assert/strict")
const moduleBytes = fs.readFileSync(process.argv[2])
const api = new WebAssembly.Instance(new WebAssembly.Module(moduleBytes)).exports
const base = api.memory.grow(1) * 65536
const view = () => new DataView(api.memory.buffer)
const descriptor = base, result = base + 16, buffer = base + 32
function lend(count) {
  view().setUint32(descriptor, buffer, true)
  view().setUint32(descriptor + 4, count, true)
}
lend(3)
assert.equal(api.laser_at_store_new(23, 8589934592n, descriptor, result), 0)
assert.equal(view().getUint8(result), 1)
assert.equal(view().getBigUint64(buffer, true), 23n)
assert.equal(view().getBigUint64(buffer + 8, true), 8589934592n)
assert.equal(view().getBigUint64(buffer + 16, true), 0n)
for (const once of [1, 0]) {
  assert.equal(api.laser_at_store_disable(descriptor, result), 0)
  assert.equal(view().getUint8(result), once)
  assert.equal(view().getBigUint64(buffer + 16, true), 1n)
}
for (const [key, expected] of [["RUSTC_BOOTSTRAP", 1], ["RUSTC_BOOTSTRAP_", 0]]) {
  lend(key.length)
  new Uint8Array(api.memory.buffer, buffer, key.length).set(Buffer.from(key))
  assert.equal(api.laser_at_catalogue_declared(descriptor, result), 0)
  assert.equal(view().getUint8(result), expected)
}
console.log(JSON.stringify({exports: Object.keys(api).length, calls: 5}))
