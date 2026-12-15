import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'
const { instance } = await WebAssembly.instantiate(readFileSync('trial.wasm'))
const k = instance.exports
// Reserve an output page before the arena acquires its own pages.
// A call may grow memory and detach the previous JavaScript view.
const pos = k.memory.grow(1) * 65536
const tests = [...readFileSync('trial.lsrk', 'utf8').matchAll(/^pub fn (test_gc_\w+)\(/gm)]
assert.ok(tests.length > 0)
for (const [, name] of tests) {
  new DataView(k.memory.buffer).setUint32(pos, 0, true)
  assert.equal(k['laser_' + name](pos), 0, name)
  assert.equal(new Uint8Array(k.memory.buffer)[pos], 1, name)
}
console.log(tests.length, 'passed')
