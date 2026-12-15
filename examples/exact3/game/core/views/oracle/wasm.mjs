import {readFileSync} from "node:fs"
import assert from "node:assert/strict"

const {instance} = await WebAssembly.instantiate(readFileSync("replay.wasm"))
const k = instance.exports
const slot = k.memory.grow(1) * 65536
const cases = Object.keys(k).filter(name => name.startsWith("laser_test_gc_views_"))
assert(cases.length > 0)
for (const name of cases) {
    const memory = new DataView(k.memory.buffer)
    memory.setUint8(slot, 0)
    assert.equal(k[name](slot), 0, name)
    assert.equal(memory.getUint8(slot), 1, name)
}
console.log(cases.length, "wasm32 tests passed")
