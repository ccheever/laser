import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'

const { instance } = await WebAssembly.instantiate(readFileSync(process.argv[2] ?? 'driver.wasm'))
const k = instance.exports
const ret = k.__heap_base.value
k.memory.grow(1)
const view = new DataView(k.memory.buffer)
let layouts = 0, digests = 0, ticks = 0
for (const line of readFileSync('dense.txt', 'utf8').trim().split('\n')) {
  const [op, ...fields] = line.split(' ')
  if (op === 'layout') {
    const trace = readFileSync(`dense-${layouts}.bin`)
    new Uint8Array(k.memory.buffer, ret + 32, trace.length).set(trace)
    view.setUint32(ret + 8, ret + 32, true)
    view.setUint32(ret + 12, trace.length, true)
    assert.equal(k.laser_gc_twin_trace(ret + 8, ret), 0)
    assert.equal(view.getUint32(ret, true), 0, `layout ${layouts}, first wrong tick + 6`)
    layouts++
    ticks += +fields[3]
  } else if (op === 'digest') {
    assert.equal(k.laser_gc_dense_digest(+fields[0], ret), 0)
    assert.equal(view.getBigUint64(ret, true), BigInt(fields[1]), `digest for ${fields[0]} ticks`)
    digests++
  }
}
assert.deepEqual([layouts, ticks, digests], [21, 1912, 6])
console.log('Wasm matched 21 initial worlds, 1912 steps and 6 dense digests')
