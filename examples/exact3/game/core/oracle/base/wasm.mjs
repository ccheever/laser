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
  if (op === 'i') {
    assert.equal(k.laser_gc_chance_id(ret), 0)
    assert.equal(view.getBigUint64(ret, true), BigInt(args[0]))
    continue
  }
  if (op === 'a') {
    const [seed, tick, index, selector, kind, value, name, purpose, tag, word, expected] = args
    slice(ret + 32, ret + 64, Buffer.from(name, 'hex'))
    slice(ret + 40, ret + 128, Buffer.from(purpose, 'hex'))
    assert.equal(k.laser_gc_draw(BigInt(seed), BigInt(tick), Number(index), Number(selector),
      BigInt(kind), BigInt(value), ret + 32, ret + 40, ret), 0)
    assert.equal(view.getUint32(ret + 24, true), 0)
    assert.equal(view.getBigUint64(ret, true), BigInt(tag))
    assert.equal(view.getBigUint64(ret + 8, true), BigInt(word))
    assert.equal(view.getBigUint64(ret + 16, true), BigInt(expected), row)
    continue
  }
  assert.equal(op, 'g')
  const [seed, now, at, index, expected] = args.map(BigInt)
  assert.equal(k.laser_gc_growth(seed, now, at, Number(index), ret), 0)
  assert.equal(view.getBigUint64(ret, true), expected, row)
}
console.log(`matched ${rows.length} Rust calls on native64 and wasm32`)

function slice(descriptor, base, bytes) {
  view.setUint32(descriptor, base, true)
  view.setUint32(descriptor + 4, bytes.length, true)
  new Uint8Array(k.memory.buffer, base, bytes.length).set(bytes)
}
