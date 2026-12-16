import { readFileSync } from "node:fs"
import assert from "node:assert/strict"
const [file, count] = process.argv.slice(2)
const {instance} = await WebAssembly.instantiate(readFileSync(file))
const {memory, laser_la_txn_replay} = instance.exports
// la_txn_replay(which, edit a: Slice[u64], edit b: Slice[u64]) takes each
// slice as a pointer to a {ptr, len} pair. The generated turn and root
// cases run on these two buffers (3664 and 3072 words) instead of stack
// arrays, so no case depends on the size of the fixed 64 KiB wasm stack.
// Every case body zeroes the windows it uses before reading them.
const A = 3664, B = 3072
const base = memory.grow(Math.ceil((64 + 8 * (A + B)) / 65536)) * 65536
const result = base + 16, a = base + 64, b = a + 8 * A
// Arena allocations can grow memory and detach every typed view.
const u32 = () => new Uint32Array(memory.buffer, base, 4)
const out = () => new Uint8Array(memory.buffer, result, 1)
u32().set([a, A, b, B])
for (let i=0; i<Number(count); i++) {
    out()[0] = 0
    assert.equal(laser_la_txn_replay(i, base, base + 8, result), 0, 'trap at ' + i)
    assert.equal(out()[0], 1, 'mismatch at ' + i)
    assert.deepEqual([...u32()], [a, A, b, B], 'descriptor changed at ' + i)
}
console.log(count, 'transaction cases passed on wasm32')
