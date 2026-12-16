import {readFileSync} from 'node:fs'
import assert from 'node:assert/strict'
const {instance: {exports: k}} = await WebAssembly.instantiate(readFileSync(process.argv[2]))
const base = Number(k.__heap_base.value)
k.memory.grow(1)
const data = new Uint8Array(k.memory.buffer)
const tests = Object.keys(k).filter(s => s.startsWith('laser_test_motion_clock_'))
assert(tests.length > 0)
for (const name of tests) {
  data[base] = 11
  assert.equal(k[name](base), 4, name)
  assert.equal(data[base], 11, name)
}
console.log(JSON.stringify(tests.map(s => s.slice(6)).sort()))
