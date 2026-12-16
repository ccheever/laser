import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'

const [file, ...tests] = process.argv.slice(2)
const positive = tests[0] === "--positive"
if (positive) tests.shift()
const module = new WebAssembly.Module(readFileSync(file))
function passes(name, contract = false) {
  // Fresh memory and fuel even after a trap in the previous mutant.
  const api = new WebAssembly.Instance(module).exports
  const p = api.__heap_base.value
  api.memory.grow(1)
  assert.equal(typeof api['laser_' + name], 'function')
  try {
    const status = api['laser_' + name](p)
    if (contract) return status === 4
    return status === 0 && new Uint8Array(api.memory.buffer)[p] === 1
  } catch (e) {
    if (e instanceof WebAssembly.RuntimeError) return false
    throw e
  }
}
const survived = []
for (const [i, test] of tests.entries()) {
  const negative = test.startsWith('test_la_text_contract_')
  assert.ok(passes(test, negative), test)
  if (!positive && passes('test_fault_' + i) === !negative) survived.push(i)
}
console.log(JSON.stringify(survived))
