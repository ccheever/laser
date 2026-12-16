import { readFileSync } from "node:fs"
import assert from "node:assert/strict"
const [file, count] = process.argv.slice(2)
const {instance} = await WebAssembly.instantiate(readFileSync(file))
const {memory, laser_la_txn_replay} = instance.exports
// Arena allocations can grow memory and detach every typed view.
const ptr = memory.grow(1) * 65536
const result = () => new Uint8Array(memory.buffer, ptr, 1)
for (let i=0; i<Number(count); i++) {
    result()[0] = 0
    assert.equal(laser_la_txn_replay(i, ptr), 0, 'trap at ' + i)
    assert.equal(result()[0], 1, 'mismatch at ' + i)
}
console.log(count, 'transaction cases passed on wasm32')
