import { readFileSync } from "node:fs"
import assert from "node:assert/strict"
const bytes = readFileSync(process.argv[2])
const { instance: { exports: k } } = await WebAssembly.instantiate(bytes)
const at = Number(k.__heap_base?.value ?? k.memory.buffer.byteLength)
if (at + 4 > k.memory.buffer.byteLength) k.memory.grow(1)
const tests = Object.keys(k).filter(name => name.startsWith("laser_test_web_design_"))
assert.equal(tests.length, Number(process.argv[3]))
for (const name of tests) {
    new Uint8Array(k.memory.buffer)[at] = 0
    assert.equal(k[name](at), 0, name)
    assert.equal(new Uint8Array(k.memory.buffer)[at], 1, name)
}
console.log(JSON.stringify({passed: tests.length, bytes: bytes.length}))
