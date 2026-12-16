import {readFileSync} from "node:fs"
import {strict as assert} from "node:assert"
const {instance} = await WebAssembly.instantiate(readFileSync("replay.wasm"))
const k = instance.exports
const ret = k.__heap_base.value
k.memory.grow(1)
// Arena allocation can grow memory and detach an earlier view.
const bytes = () => new Uint8Array(k.memory.buffer)
const tests = Object.keys(k).filter(name=>name.startsWith("laser_test_gc_"))
assert.equal(tests.length, Number(process.argv[2]))
for (const name of tests) {
    bytes()[ret] = 0xff
    assert.equal(k[name](ret),0,name)
    assert.equal(bytes()[ret],1,name)
}
console.log("Wasm replay passed",tests.length)
