import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'

const { instance } = await WebAssembly.instantiate(readFileSync(process.argv[2]))
const api = instance.exports
const at = api.__heap_base.value
if (at >= api.memory.buffer.byteLength) api.memory.grow(1)
const output = new DataView(api.memory.buffer)
const tests = Object.keys(api).filter(name => name.startsWith('laser_test_gm_pacing_'))
assert.equal(tests.length, Number(process.argv[3]))
for (const name of tests) {
  output.setUint8(at, 2)
  assert.equal(api[name](at), 0, name)
  assert.equal(output.getUint8(at), 1, name)
}
console.log(JSON.stringify({ passed: tests.length }))
