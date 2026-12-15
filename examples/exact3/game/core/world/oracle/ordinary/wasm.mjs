import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'

const { instance } = await WebAssembly.instantiate(readFileSync(process.argv[2] ?? 'driver.wasm'))
const k = instance.exports
const ret = k.memory.grow(3) * 65536
let view = new DataView(k.memory.buffer)
const failures = []
function transfer(path) {
  const data = readFileSync(path)
  new Uint8Array(k.memory.buffer, ret + 64, data.length).set(data)
  view.setUint32(ret + 8, ret + 64, true)
  view.setUint32(ret + 12, data.length, true)
  return data
}
let ticks = 0, shown = 0
for (let i = 0; i < 21; i++) {
  const data = transfer(`../dense/dense-${i}.bin`)
  ticks += data.readUInt32LE(12)
  assert.equal(k.laser_gc_ordinary_trace(ret + 8, ret), 0)
  const code = view.getUint32(ret, true)
  if (code) failures.push(['hash', i, code])
}
for (let i = 0; i < 6; i++) {
  const data = transfer(`shown-${i}.bin`)
  shown += (data.length - 60) / 20
  for (const dense of [0, 1]) {
    const arrays = [ret + 120000, 4800, ret + 139200, 8000]
    arrays.forEach((v, j) => view.setUint32(ret + 16 + 4 * j, v, true))
    new Uint32Array(k.memory.buffer, ret + 120000, 4800).fill(1)
    assert.equal(k.laser_gc_ordinary_publications(ret + 8, dense, ret + 16, ret + 24, ret), 0)
    view = new DataView(k.memory.buffer)
    const code = view.getUint32(ret, true)
    if (code) failures.push(['shown', i, dense, code])
  }
}
for (const n of [12, 1600]) {
  const size = n * 9 + 240
  for (const [prefix, code] of [['changes', 0], ['skipped', 7]]) {
    transfer(`../interrupt/${prefix}-${n}.bin`)
    const arrays = [ret + 512, size, ret + 512 + size * 4, size]
    arrays.forEach((v, i) => view.setUint32(ret + 16 + 4 * i, v, true))
    assert.equal(k.laser_gc_twin_interrupt(ret + 8, ret + 16, ret + 24, ret), 0)
    const result = view.getUint32(ret, true)
    if (result !== code) failures.push(['watch', n, prefix, result])
  }
}
let digests = 0
for (const line of readFileSync('../dense/dense.txt', 'utf8').trim().split('\n')) {
  const [op, steps, expected] = line.split(' ')
  if (op !== 'digest') continue
  assert.equal(k.laser_gc_ordinary_digest(+steps, ret), 0)
  if (view.getBigUint64(ret, true) !== BigInt(expected)) failures.push(['digest', steps])
  digests++
}
assert.deepEqual([ticks, shown, digests], [1912, 9092, 6])
if (process.argv[2]) {
  assert.ok(failures.some(f => f[0] === process.argv[3]), 'mutation survived')
  console.log(failures)
} else {
  assert.deepEqual(failures, [])
  console.log('Wasm matched 1912 ordinary steps, 9092 Shown rows per form and 4 watch cases with 6 digests')
}
