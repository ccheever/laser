import {readFileSync} from "node:fs"
import assert from "node:assert/strict"
const {instance: {exports: k}} = await WebAssembly.instantiate(readFileSync(process.argv[2]))
const slot = k.__heap_base.value
k.memory.grow(1)
const bytes = new Uint8Array(k.memory.buffer)
const tests = Object.keys(k).filter(name => name.startsWith("laser_test_forma_"))
assert(tests.length)
for (const test of tests) {
  bytes[slot] = 0
  assert.equal(k[test](slot), 0, test)
  assert.equal(bytes[slot], 1, test)
}
console.log(JSON.stringify(tests))
