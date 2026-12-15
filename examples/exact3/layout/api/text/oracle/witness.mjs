import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'

const [file, count, ...tests] = process.argv.slice(2)
const module = new WebAssembly.Module(readFileSync(file))
function passes(name) {
  // Fresh memory and fuel even after a trap in the previous mutant.
  const api = new WebAssembly.Instance(module).exports
  const p = api.__heap_base.value
  api.memory.grow(1)
  assert.equal(typeof api['laser_' + name], 'function')
  try {
    return api['laser_' + name](p) === 0 && new Uint8Array(api.memory.buffer)[p] === 1
  } catch (e) {
    if (e instanceof WebAssembly.RuntimeError) return false
    throw e
  }
}
for (const test of tests) assert.ok(passes(test), test)
const survived = []
for (let i = 0; i < Number(count); i++) {
  if (passes('test_fault_' + i)) survived.push(i)
}
console.log(JSON.stringify(survived))
