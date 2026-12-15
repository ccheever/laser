import {readFileSync} from 'node:fs'
import assert from 'node:assert/strict'
const binary = readFileSync(process.argv[2])
const {instance: {exports: k}} = await WebAssembly.instantiate(binary)
const names = Object.keys(k).filter(n => n.startsWith("laser_test_web_"))
assert.equal(names.length, Number(process.argv[3]))
assert(names.length)
for (const name of names) {
    // Reserve an output word in low memory before any internal heap growth.
    const addr = Number(k.__heap_base.value)
    k.memory.grow(1)
    new DataView(k.memory.buffer).setUint32(addr, 0, true)
    assert.equal(k[name](addr), 0, name)
    assert.equal(new Uint8Array(k.memory.buffer)[addr], 1, name)
}
console.log(JSON.stringify({passed: names.length, bytes: binary.length}))
