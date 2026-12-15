import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'

const [wasm, ...tests] = process.argv.slice(2)
const { instance } = await WebAssembly.instantiate(readFileSync(wasm))
const { memory, __heap_base } = instance.exports
memory.grow(1)
const result = new Uint32Array(memory.buffer, __heap_base.value, 1)
for (const name of tests) {
  result[0] = 0xffffffff
  assert.equal(instance.exports['laser_' + name](__heap_base.value), 0, name)
  assert.equal(result[0], 0, name)
}
console.log(tests.length, 'joined session checks passed in Wasm')
