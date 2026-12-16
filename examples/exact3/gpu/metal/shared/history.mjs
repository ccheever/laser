// The arena can grow wasm memory. Acquire a fresh view after each call.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'

const { instance } = await WebAssembly.instantiate(readFileSync(process.argv[2]))
const api = instance.exports
const cases = ['test_shared_history_arrivals', 'test_shared_history_refusals']
const out = api.memory.grow(1) * 65536
for (const name of cases) {
  new Uint8Array(api.memory.buffer)[out] = 2
  assert.equal(api['laser_' + name](out), 0, name)
  assert.equal(new Uint8Array(api.memory.buffer)[out], 1, name)
}
console.log(cases.length)
