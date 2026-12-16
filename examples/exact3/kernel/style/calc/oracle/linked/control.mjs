import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'

const { instance: { exports: k } } = await WebAssembly.instantiate(readFileSync(process.argv[2]))
const base = Number(k.__heap_base.value)
k.memory.grow(1)
const output = new Uint8Array(k.memory.buffer)
const tests = Object.keys(k).filter(key => key.startsWith('laser_test_'))
assert(tests.length)
const failed = []
for (const key of tests) {
  output[base] = 0
  assert.equal(k[key](base), 0, key)
  if (output[base] !== 1) failed.push(key)
}
console.log(JSON.stringify({ tests, failed }))
