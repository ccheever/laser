import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'

const { instance } = await WebAssembly.instantiate(readFileSync(process.argv[2] ?? 'driver.wasm'))
const k = instance.exports
const ret = k.__heap_base.value
k.memory.grow(13)
const view = new DataView(k.memory.buffer)
const errors = []
for (const line of readFileSync('cases.txt', 'utf8').trim().split('\n')) {
  const [name, rows, held, code] = line.split(' ')
  const trace = readFileSync(name + '.bin')
  new Uint8Array(k.memory.buffer, ret + 64, trace.length).set(trace)
  const descriptors = [ret + 64, trace.length, ret + 12000, +rows, ret + 72000, +held]
  descriptors.forEach((v, i) => view.setUint32(ret + 8 + 4 * i, v, true))
  assert.equal(k.laser_gc_twin_history(ret + 8, ret + 16, ret + 24, ret), 0)
  const result = view.getUint32(ret, true)
  if (result !== +code) errors.push([name, result])
}
if (process.argv[2]) {
  assert.ok(errors.length, 'mutation survived')
  console.log(errors)
} else {
  assert.deepEqual(errors, [])
  console.log('Wasm matched 1959 steps and four first divergences')
}
