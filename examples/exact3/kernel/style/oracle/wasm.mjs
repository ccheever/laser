import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
const { instance: { exports: k } } = await WebAssembly.instantiate(readFileSync(process.argv[2]))
const base = Number(k.__heap_base.value)
k.memory.grow(1)
const output = new Uint8Array(k.memory.buffer)
const tests = Object.keys(k).filter(key => key.startsWith('laser_test_ks_'))
assert(tests.length)
for (const key of tests) {
  output[base] = 0
  assert.equal(k[key](base), 0, key)
  assert.equal(output[base], 1, key)
}
console.log(JSON.stringify(tests))
