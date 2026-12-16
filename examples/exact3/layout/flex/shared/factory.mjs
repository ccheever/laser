import {readFileSync} from 'node:fs'
import {strict as assert} from 'node:assert'
const {instance} = await WebAssembly.instantiate(readFileSync('test_factory.wasm'))
const {memory, laser_fx_check_factory: check, laser_fx_factory_guard: open} = instance.exports
const p = memory.grow(1) * 65536
const w = new Uint32Array(memory.buffer, p, 10)
w.fill(92)
assert.equal(check(p+8), 0)
assert.equal(w[2], 0)
w.set([p+16, 4])
assert.equal(open(1, p, p+8), 4)
w[1] = 5
assert.equal(open(2, p, p+8), 4)
assert.ok(w.slice(4).every(x => x === 92))
for (const mode of [1, 0, 1]) {
    assert.equal(open(mode, p, p+8), 0)
    assert.deepEqual([...w.slice(4)], [1-mode, 1, 17, 4, mode ? 0 : 0xffffffff, 92])
}
