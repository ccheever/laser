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
        if (seed === 0 || timing) {
            assert.equal(k.laser_gc_frames_fixed(n, timing ? 120 : 9, addr), 0)
            assert.equal(new DataView(k.memory.buffer).getBigUint64(addr, true), result)
        }
        if (seed >= 1 && seed <= 3) {
            const fault = (await WebAssembly.instantiate(readFileSync(`control${seed}.wasm`))).instance.exports
            const out = fault.__heap_base.value
            fault.memory.grow(1)
            assert.equal(fault.laser_gc_frames_control(n, out), 0)
            assert.equal(new DataView(fault.memory.buffer).getBigUint64(out, true), result)
        }
        console.log(n, seed, result.toString())
    }
}
