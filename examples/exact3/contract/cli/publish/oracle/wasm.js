const fs = require('node:fs')
const assert = require('node:assert/strict')
const { exports: w } = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2])))
const base = w.memory.grow(1) * 65536
// K arena growth replaces the backing buffer during a call.
let count = 0
for (const [name, test] of Object.entries(w)) {
  if (!name.startsWith('laser_test_cli_publish_')) continue
  new DataView(w.memory.buffer).setUint32(base, 0, true)
  assert.equal(test(base), 0, name)
  assert.equal(new DataView(w.memory.buffer).getUint8(base), 1, name)
  count++
}
assert.ok(count)
console.log('wasm',count)
