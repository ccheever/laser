import {readFileSync,writeFileSync} from "node:fs"
import assert from "node:assert/strict"
const {instance}=await WebAssembly.instantiate(readFileSync("driver.wasm"))
const k=instance.exports
const ret=k.memory.grow(1)*65536
let count=0
for(const line of readFileSync("vectors","utf8").trimEnd().split("\n")){
    const [op,...fields]=line.split(" ")
    if(op!=="sealed" && op!=="origins") continue
    const [kind,setup,current,fill,digest]=op==="sealed"?fields.map(BigInt):[0n,...fields.slice(0,2).map(BigInt),0n,0n]
    const rc=k.laser_gc_content_owner_replay(kind,digest,Number(setup),Number(current),Number(fill),Number(op==="sealed"),ret)
    assert.equal(rc,0,line)
    assert.equal(new DataView(k.memory.buffer).getUint32(ret,true),0,line)
    count++
}
assert.equal(count,Number(readFileSync("owner.count","utf8")))
writeFileSync("wasm.count",String(count))
console.log("Wasm owner histories",count)
