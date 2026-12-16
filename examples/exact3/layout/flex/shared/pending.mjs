import {readFileSync} from 'node:fs'
import {strict as assert} from 'node:assert'
const {instance} = await WebAssembly.instantiate(readFileSync('test_pending.wasm'))
const {memory, laser_fx_check_pending: check, laser_fx_pending_guard: call} = instance.exports
const p = memory.grow(1) * 65536
const w = new Uint32Array(memory.buffer, p, 40)
w.fill(0x55555555)
assert.equal(check(p+8), 0)
assert.equal(w[2], 0)
w.set([p+16, 17])
for (const [n, h, count, op, i] of [
    [17, 1, 1, 0, 0], [17, 0, 2, 1, 17], [17, 0, 0, 1, 16], [17, 0, 0, 1, 18],
    [17, 0, 1, 2, 1], [17, 0, 2, 2, 0], [16, 0, 1, 2, 0], [18, 0, 1, 2, 0],
    [18, 0, 0, 3, 0], [17, 2, 0, 3, 0], [17, 0, 2, 3, 0], [16, 0, 1, 3, 0], [18, 0, 1, 3, 0]
]) {
    w[1] = n
    assert.equal(call(p, h, count, op, i, p+8), 4, [n,h,count,op,i].join('/'))
    assert.ok(w.slice(4).every(x => x === 0x55555555))
}
