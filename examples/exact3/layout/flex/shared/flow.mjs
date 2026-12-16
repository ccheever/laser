import {readFileSync} from 'node:fs'
import {strict as assert} from 'node:assert'
const {instance} = await WebAssembly.instantiate(readFileSync('test_flow.wasm'))
const {memory, laser_fx_check_flow: check, laser_fx_guard_flow: guard} = instance.exports
const p = memory.grow(1) * 65536
const w = new Uint32Array(memory.buffer, p, 38)
w.set([p+16, 16, 99])
assert.equal(check(p+8), 0)
assert.equal(w[2], 0)
assert.equal(guard(p, p+8), 4)
w[1] = 17
for (const i of [5,10]) {
    w[4+2*i] = 2
    assert.equal(guard(p, p+8), 4)
    w[4+2*i] = 1
}
w[5] = 93
assert.equal(guard(p, p+8), 0)
assert.equal(w[2], 93)
