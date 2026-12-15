import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'
const { instance } = await WebAssembly.instantiate(readFileSync(process.argv[2] ? 'changed.wasm' : 'driver.wasm'))
const k = instance.exports
const ret = k.__heap_base.value
k.memory.grow(1)
const bytes = readFileSync('anchors.bin')
new Uint8Array(k.memory.buffer, ret + 32, bytes.length).set(bytes)
const view = new DataView(k.memory.buffer)
view.setUint32(ret + 8, ret + 32, true)
view.setUint32(ret + 12, bytes.length, true)
assert.equal(k.laser_gc_anchors_replay(ret + 8, ret), 0)
const result = view.getUint32(ret, true)
assert.equal(result, Number(process.argv[2] ?? 0))
if (!process.argv[2]) console.log('Wasm matched four cached and uncached Anchor digests')
