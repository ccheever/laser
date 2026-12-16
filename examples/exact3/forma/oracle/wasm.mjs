import {readFileSync} from "node:fs"
import assert from "node:assert/strict"
const {instance: {exports: k}} = await WebAssembly.instantiate(readFileSync(process.argv[2]))
const slot = k.__heap_base.value
k.memory.grow(1)
const tests = Object.keys(k).filter(name => name.startsWith("laser_test_forma_"))
assert(tests.length)
for (const test of tests) {
  new Uint8Array(k.memory.buffer)[slot] = 0
  assert.equal(k[test](slot), 0, test)
  // Growing a K arena can detach every view of the previous buffer.
  assert.equal(new Uint8Array(k.memory.buffer)[slot], 1, test)
}
console.log(JSON.stringify(tests))
