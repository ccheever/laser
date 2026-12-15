import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'
const { instance } = await WebAssembly.instantiate(readFileSync('driver.wasm'))
const k = instance.exports
const ret = k.memory.grow(1) * 65536
const bytes = readFileSync('directory.bin')
new Uint8Array(k.memory.buffer, ret + 32, bytes.length).set(bytes)
const view = new DataView(k.memory.buffer)
view.setUint32(ret + 8, ret + 32, true)
view.setUint32(ret + 12, bytes.length, true)
assert.equal(k.laser_gc_list_replay(ret + 8, ret), 0)
assert.equal(new DataView(k.memory.buffer).getUint32(ret, true), 0)
assert.deepEqual(Buffer.from(k.memory.buffer, ret + 32, bytes.length), bytes)
console.log('Wasm matched', bytes.length, 'resource directory bytes')
