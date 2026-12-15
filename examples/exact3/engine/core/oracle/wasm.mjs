import fs from 'node:fs'
import assert from 'node:assert/strict'

const mod = new WebAssembly.Module(fs.readFileSync('core.wasm'))
const k = new WebAssembly.Instance(mod).exports
const ptr = k.__heap_base.value
k.memory.grow(1)
const data = new DataView(k.memory.buffer)
const cases = fs.readFileSync('bounds.txt', 'utf8').trim().split('\n')
for (const row of cases) {
    const values = row.split(' ').map(Number)
    const expected = values.pop()
    data.setUint32(ptr, 99, true)
    assert.equal(k.laser_core_window_bounds(...values, ptr), 0)
    assert.equal(data.getUint32(ptr, true), expected, row)
}
console.log('wasm bounds', cases.length)

// A wasm32 slice is passed by address as two u32 words.
const buf = fs.readFileSync('traces.bin')
let pos = 0, steps = 0, words = 0
while (pos < buf.length) {
    const n = buf.readUInt32LE(pos), size = buf.readUInt32LE(pos + 4)
    pos += 8
    const input = ptr + 32, dest = (input + n * 4 + 7) & ~7
    const end = dest + (size + 1) * 8
    if (end > k.memory.buffer.byteLength)
        k.memory.grow(Math.ceil((end - k.memory.buffer.byteLength) / 65536))
    const mem = new DataView(k.memory.buffer)
    const raw = new Uint8Array(k.memory.buffer)
    raw.set(buf.subarray(pos, pos + n * 4), input)
    pos += n * 4
    raw.fill(255, dest, end)
    for (const [i,v] of [input,n,dest,size+1,0].entries())
        mem.setUint32(ptr + i * 4,v,true)
    assert.equal(k.laser_core_window_trace(ptr, ptr+8, ptr+16),0)
    assert.equal(mem.getUint32(ptr+16,true),size)
    assert.equal(mem.getBigUint64(end-8,true),0xffffffffffffffffn)
    assert.ok(buf.subarray(pos,pos+size*8).equals(raw.subarray(dest,end-8)), 'trace at '+pos)
    pos += size*8
    steps += (n - 4) / 6
    words += size
}
console.log('wasm viewport', steps, 'steps,', words, 'words')

const held = fs.readFileSync('held.bin')
const result = new DataView(k.memory.buffer)
for (let i=0; i<held.length; i+=16) {
    assert.equal(k.laser_core_held_bits(held.readBigUInt64LE(i), ptr), 0)
    assert.equal(result.getBigUint64(ptr,true), held.readBigUInt64LE(i+8))
}
console.log('wasm held',held.length/16)
