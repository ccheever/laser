import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'

const { instance } = await WebAssembly.instantiate(readFileSync('gc.wasm'))
const k = instance.exports
const ret = k.__heap_base.value
k.memory.grow(1)
const view = new DataView(k.memory.buffer)
const rows = readFileSync('reference.txt', 'utf8').trimEnd().split('\n')
for (const row of rows) {
  const [op, ...args] = row.split(' ')
  assert.equal(op, 'g')
  const [seed, now, at, index, expected] = args.map(BigInt)
  assert.equal(k.laser_gc_growth(seed, now, at, Number(index), ret), 0)
  assert.equal(view.getBigUint64(ret, true), expected, row)
}
console.log(`matched ${rows.length} Rust calls on native64 and wasm32`)
