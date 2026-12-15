import {readFileSync} from "node:fs"
import assert from "node:assert/strict"
const {instance:{exports:k}}=await WebAssembly.instantiate(readFileSync(process.argv[2]))
const heap = Number(k.__heap_base.value)
k.memory.grow(1)
const ram = Buffer.from(k.memory.buffer)
let count=0
function call(name,input,answer,cap=answer.length) {
    const dst=heap+32, src=dst+cap+1
    ram.writeUInt32LE(dst,heap)
    ram.writeUInt32LE(cap,heap+4)
    ram.writeUInt32LE(src,heap+8)
    ram.writeUInt32LE(input.length,heap+12)
    ram[dst+cap]=165
    input.copy(ram,src)
    ram.writeBigInt64LE(-77n,heap+16)
    const args=name==="reset"?[heap]:[heap,heap+8]
    assert.equal(k["laser_web_projection_"+name](...args,heap+16),0)
    const n=Number(ram.readBigInt64LE(heap+16))
    assert.equal(n,cap<answer.length?-1:answer.length)
    if(n>=0) assert.deepEqual(ram.subarray(dst,dst+n),answer)
    assert.equal(ram[dst+cap],165)
    count++
}
for(const line of readFileSync("oracle/vectors.tsv","utf8").split("\n").filter(Boolean)) {
    const [source,raw,text,link]=line.split("\t")
    const cases=source==="reset"?[["reset",text]]:[["escape",text],["record_region_link",link]]
    for(const [name,expected] of cases) {
        const input=Buffer.from(raw,"hex"), answer=Buffer.from(expected,"hex")
        call(name,input,answer)
        if(answer.length) call(name,input,answer,answer.length-1)
    }
}
console.log(count)
