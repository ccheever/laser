import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'
const {instance} = await WebAssembly.instantiate(readFileSync('test_targets.wasm'))
const {memory, laser_fx_targets_borrow, laser_fx_targets_read} = instance.exports
const p = memory.grow(1) * 65536
const words = new Uint32Array(memory.buffer, p, 34)
words.fill(0xa5a5a5a5)
words.set([p + 16, 1])
assert.equal(laser_fx_targets_borrow(p, p + 8), 4)
assert.ok(words.slice(4).every(x => x === 0xa5a5a5a5))
words[1] = 2
for (const invoke of [laser_fx_targets_borrow, laser_fx_targets_read]) {
    words[2] = 0xffffffff
    assert.equal(invoke(p, p + 8), 0)
    assert.equal(words[2], 0)
    assert.ok(words.slice(24).every(x => x === 0xa5a5a5a5))
}
const {laser_fx_targets_contract: contract, laser_fx_targets_lookup: lookup} = instance.exports
const snapshot = words.slice(4)
for (const [used, capacity, extra, answer] of [
    [0, 0, 3, 4], [0, 3, 4, 6], [2, 4, 6, 8], [1, 1, 0xfffffffe, 0xffffffff],
    [0, 1, 0xffffffff, 0xffffffff], [4, 4, 0, 4], [2, 4, 5, 8], [2, 5, 9, 11]
]) {
    assert.equal(contract(p, 0, used, capacity, extra, p+8), 0)
    assert.equal(words[2], answer)
}
assert.equal(contract(p, 0, 1, 0, 0, p+8), 4)
assert.equal(contract(p, 0, 1, 1, 0xffffffff, p+8), 4)
for (const op of [1, 2, 3]) assert.equal(contract(p, op, 2, 0, 0, p+8), 4)
assert.equal(lookup(p, 2, p+8), 4)
assert.deepEqual(words.slice(4), snapshot)
