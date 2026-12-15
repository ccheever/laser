import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'
const { instance } = await WebAssembly.instantiate(readFileSync('trial.wasm'))
const k = instance.exports
const pos = k.__heap_base.value
k.memory.grow(1)
const bytes = Buffer.from(k.memory.buffer)
const tests = [...readFileSync('trial.lsrk', 'utf8').matchAll(/^pub fn (test_gc_\w+)\(/gm)]
assert.ok(tests.length > 0)
for (const [, name] of tests) {
  bytes.writeUInt32LE(0, pos)
  assert.equal(k['laser_' + name](pos), 0, name)
  assert.equal(bytes[pos], 1, name)
}
console.log(tests.length, 'passed')
