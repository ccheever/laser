import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'
const graph = process.argv.at(-1) === '--graph'
if (graph) process.argv.pop()
const { instance } = await WebAssembly.instantiate(readFileSync(graph ? 'graph.wasm' : 'suite.wasm'))
const k = instance.exports
const dst = k.__heap_base.value
k.memory.grow(1)
for (const name of process.argv.slice(2)) {
  const memory = new Uint8Array(k.memory.buffer)
  memory[dst] = 0
  assert.equal(k[name](dst), 0, name)
  assert.equal(memory[dst], 1, name)
}
