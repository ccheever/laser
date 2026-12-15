import fs from 'node:fs'
import assert from 'node:assert/strict'

const {instance: {exports: k}} = await WebAssembly.instantiate(fs.readFileSync(process.argv[2]))
const ptr = Number(k.__heap_base.value)
if (k.memory.buffer.byteLength < ptr + 16) k.memory.grow(1)
let n = 0
for (const name of Object.keys(k).filter(key => key.startsWith('laser_test_web_facts_'))) {
    new Uint8Array(k.memory.buffer)[ptr] = 0
    assert.equal(k[name](ptr), 0, name)
    assert.equal(new Uint8Array(k.memory.buffer)[ptr], 1, name)
    n++
}
assert.equal(n, Number(process.argv[3]))
console.log(n)
