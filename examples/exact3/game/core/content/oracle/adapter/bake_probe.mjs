import {readFileSync,writeFileSync} from "node:fs"
import assert from "node:assert/strict"
async function load(path, imports={}) {
    return (await WebAssembly.instantiate(readFileSync(path),imports)).instance.exports
}
const k=await load("content.wasm")
const ret=k.__heap_base.value
k.memory.grow(1)
let calls=[]
const env={
    request(p,d){
        calls.push([p,d])
        assert.equal(k.laser_gc_content_describe_request(p,d,ret),0)
        return new DataView(k.memory.buffer).getUint8(ret)
    },
    validate(f,e,p,d){
        assert.equal(k.laser_gc_authoring_look_bake(f,e,p,d,ret),0)
        return new DataView(k.memory.buffer).getUint32(ret,true)
    }
}
const stock=await load("bake_stock.wasm")
const adapter=await load("bake_adapted.wasm",{env})
for (const name of ["mismatch","matching","absent","layout"]) {
    const expected=stock[name]()
    const got=adapter[name]()
    console.log("release wasm32",name,"stock",expected,"adapter",got)
    assert.equal(got,expected,name)
}
assert.deepEqual(calls,[[1,1],[1,1],[0,1]])
writeFileSync("bake-probe.count",String(calls.length))
