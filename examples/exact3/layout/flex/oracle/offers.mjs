import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'

const {instance} = await WebAssembly.instantiate(readFileSync('offer.wasm'))
const {memory, __heap_base, laser_fx_start, laser_fx_target, laser_fx_run} = instance.exports
const base = __heap_base.value
memory.grow(1)
const cells = new DataView(memory.buffer, base, 256)
const rows = base + 96
const word = (at, n) => cells.setUint32(at, n, true)
const wide = (at, n) => cells.setBigInt64(at, n, true)
const max = (1n << 63n) - 1n
const min = -(1n << 63n)
function start(cap = 10n, n = 2) {
    assert.equal(laser_fx_start(cap, 1, base), 0)
    word(72, rows)
    word(76, n)
    for (let i = 0; i < n; i++)
        assert.equal(laser_fx_target(1, 0, 2147483647, 0x3f800000, 0, rows + 40*i), 0)
}
function offer(credit, status, paid) {
    word(80, 0xffffffff)
    word(84, 0xffffffff)
    assert.equal(laser_fx_run(base, base+72, credit, base+80, base+84), 0, 'offer ABI')
    assert.equal(cells.getUint32(84, true), status, 'offer status')
    assert.equal(cells.getUint32(80, true), paid, 'offer charge')
}

start()
offer(0, 1, 0)
offer(4, 1, 4)
offer(5, 2, 5)
offer(4, 2, 0)
assert.equal(cells.getInt32(128, true), 5, 'first size')
assert.equal(cells.getInt32(168, true), 5, 'last size')
for (const [at, value] of [[56,3], [60,3], [64,5], [68,2]]) {
    start()
    word(at, value)
    offer(2, 0, 0)
}
start()
word(64, 1)
word(56, 1)
offer(2, 0, 2)
start(min+1n)
offer(9, 3, 2)
start(max, 1)
offer(8, 3, 5)
start(0n, 0)
offer(2, 2, 2)
// Seed a frozen row and a nonfrozen row immediately before a subtraction.
for (const frozen of [0, 1]) {
    start()
    word(64, 1)
    word(132, frozen)
    wide(16, min)
    offer(1, 3, 1)
}
// Force the signed violation sum below MIN and a clamped difference above MAX.
start()
word(64, 2)
wide(24, 20n)
wide(32, min)
wide(96, 0x3ff0000000000000n)
word(116, 2)
offer(1, 3, 1)
start()
word(64, 2)
wide(24, min)
wide(96, 0x3ff0000000000000n)
word(108, 0)
offer(1, 3, 1)
start()
offer(12, 2, 9)
// A corrupted negative through value would assign a share of the wrong sign.
start()
word(64, 2)
wide(24, max)
wide(96, -0x4010000000000000n)
offer(1, 3, 1)
// A base of 1 also overflows the difference after a wrapped addition.
// Base 2 isolates the first failure, since 0 - (MIN + 1) fits.
start(max, 1)
word(108, 2)
offer(8, 3, 5)

// Direct single-credit calls from the adapter need the same guard coverage
// as batch offers. A malformed request must leave both borrowed values intact.
const {laser_fx_boundary, laser_fx_advance, laser_fx_before, laser_fx_share_prefix} = instance.exports
for (const boundary of [false, true]) {
    for (const [offset, bad] of [[56,3], [60,boundary ? 1 : 2], [64,4], [68,2]]) {
        start()
        if (boundary) word(60, 2)
        word(offset, bad)
        word(84, 0xffffffff)
        const bytes = new Uint8Array(memory.buffer, base, 176)
        const before = bytes.slice()
        const result = boundary ? laser_fx_boundary(base, 2, base+84)
                                : laser_fx_advance(base, rows, 2, base+84)
        assert.equal(result, 0, 'offer direct ABI')
        assert.equal(cells.getUint32(84, true), 0, 'offer direct rejection')
        before.fill(0, 84, 88)
        assert.deepEqual(bytes, before, 'offer direct write on refusal')
    }
}
// An ABI contract trap has no valid return value.
assert.equal(laser_fx_before(0, 2, 2, 1n, base+88), 4, 'offer invalid packing index')
assert.equal(laser_fx_share_prefix(1n, 3, 2, 0, base+88), 4, 'offer invalid prefix index')
assert.equal(laser_fx_share_prefix(1n, 0, 0, 0, base+88), 4, 'offer empty prefix')
