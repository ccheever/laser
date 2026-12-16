import { readFileSync } from "node:fs"
import assert from "node:assert/strict"
const report=JSON.parse(readFileSync("seams.test.json"))
const module=await WebAssembly.compile(readFileSync("seams.wasm"))
for (const {name} of report.entries[0].tests) {
    const k=(await WebAssembly.instantiate(module)).exports
    const ret=k.__heap_base.value
    k.memory.grow(1)
    assert.equal(k["laser_"+name](ret),0,name)
    assert.equal(new Uint8Array(k.memory.buffer)[ret],1,name)
    console.log("wasm32",name)
}
