import { strict as assert } from 'node:assert'
import { readFileSync } from 'node:fs'

const { instance } = await WebAssembly.instantiate(readFileSync('tests.wasm'))
const k = instance.exports
const ret = k.__heap_base.value
k.memory.grow(20)
const mem = Buffer.from(k.memory.buffer)
const tests = [...readFileSync('replay.lsrk', 'utf8').matchAll(/^pub fn (test_gc_delivery_\w+)\(/gm)]
for (const [, name] of tests) {
  mem.writeUInt32LE(0, ret)
  assert.equal(k['laser_' + name](ret), 0, name)
  assert.equal(mem[ret], 1, name)
}
const data = readFileSync('folds.bin')
let pos = 0, count = 0
while (pos < data.length) {
  const start = pos
  while (pos < data.length && pos - start < 200000) {
    pos += 29 + data.readUInt32LE(pos + 25)
    count++
  }
  assert.ok(pos <= data.length)
  mem.writeUInt32LE(ret + 32, ret + 8)
  mem.writeUInt32LE(pos - start, ret + 12)
  data.copy(mem, ret + 32, start, pos)
  mem.writeUInt32LE(0, ret)
  assert.equal(k.laser_gc_delivery_folds(ret + 8, ret), 0)
  assert.equal(mem[ret], 1)
}
console.log(JSON.stringify({ tests: tests.length, folds: count }))
