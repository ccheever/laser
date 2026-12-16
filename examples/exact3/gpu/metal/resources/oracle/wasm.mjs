import { readFileSync } from "node:fs"
import assert from "node:assert/strict"

const { instance } = await WebAssembly.instantiate(readFileSync(process.argv[2]))
const api = instance.exports
const at = Number(api.__heap_base.value)
if (api.memory.buffer.byteLength <= at) api.memory.grow(1)
const names = Object.keys(api).filter(k => k.startsWith("laser_test_gm_resources_"))
assert.equal(names.length, Number(process.argv[3]))
for (const name of names) {
    new Uint8Array(api.memory.buffer)[at] = 2
    assert.equal(api[name](at), 0, name)
    assert.equal(new Uint8Array(api.memory.buffer)[at], 1, name)
}
console.log(JSON.stringify({passed: names.length}))
