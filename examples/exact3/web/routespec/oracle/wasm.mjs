import {readFileSync} from "node:fs"
import assert from "node:assert/strict"

const binary = readFileSync(process.argv[2])
const {instance: {exports: k}} = await WebAssembly.instantiate(binary)
const names = Object.keys(k).filter(n => n.startsWith("laser_test_web_routespec_"))
assert.equal(names.length, Number(process.argv[3]))
const ptr = Number(k.__heap_base.value)
k.memory.grow(1)
for (const name of names) {
    new Uint8Array(k.memory.buffer)[ptr] = 0
    assert.equal(k[name](ptr), 0, name)
    assert.equal(new Uint8Array(k.memory.buffer)[ptr], 1, name)
}
console.log(JSON.stringify({passed:names.length, bytes:binary.length}))
