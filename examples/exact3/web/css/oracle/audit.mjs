import {readFileSync} from "node:fs"
import assert from "node:assert/strict"

const {instance:{exports:k}} = await WebAssembly.instantiate(readFileSync(process.argv[2]))
const out = k.memory.grow(1)*65536
const tests=Object.keys(k).filter(x=>x.startsWith("laser_test_web_css_"))
assert(tests.length>0)
for(const name of tests){
    assert.equal(k[name](out),0,name)
    assert.equal(new Uint8Array(k.memory.buffer)[out],1,name)
}
console.log(tests.length)
