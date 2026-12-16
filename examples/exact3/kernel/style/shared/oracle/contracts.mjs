import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
const { instance: { exports: k } } = await WebAssembly.instantiate(readFileSync(process.argv[2]))
const base = Number(k.__heap_base.value)
k.memory.grow(1)
const tests = Object.keys(k).filter(name => name.startsWith('laser_test_ks_invalid_'))
assert(tests.length)
for (const key of tests) {
  assert.equal(k[key](base), 4, key)
}
console.log(JSON.stringify(tests))
