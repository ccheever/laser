import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'

const module = await WebAssembly.compile(readFileSync('field.wasm'))
for (const n of [1000, 64000]) {
    for (const seed of [0, 1, 2, 3, 4]) {
        if (seed === 4 && n !== 64000) continue
        const k = (await WebAssembly.instantiate(module)).exports
        const addr = k.__heap_base.value
        k.memory.grow(1)
        const timing = seed === 4
        const status = k.laser_gc_frames_field(n, timing ? 120 : 9, timing ? 0 : seed, addr)
        assert.equal(status, 0)
        const result = new DataView(k.memory.buffer).getBigUint64(addr, true)
        console.log(n, seed, result.toString())
    }
}
