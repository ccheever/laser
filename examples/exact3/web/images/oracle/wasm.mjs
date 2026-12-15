import {readFileSync} from "node:fs"
import assert from "node:assert/strict"
const {instance:{exports:k}}=await WebAssembly.instantiate(readFileSync(process.argv[2]))
const ptr=Number(k.__heap_base.value)
k.memory.grow(1)
const ram=Buffer.from(k.memory.buffer)
let count=0
for(const line of readFileSync("oracle/headers.tsv","utf8").trimEnd().split("\n")){
    const [hex,w,h]=line.split("\t")
    const data=Buffer.from(hex,"hex")
    ram.writeUInt32LE(ptr+16,ptr)
    ram.writeUInt32LE(data.length,ptr+4)
    data.copy(ram,ptr+16)
    assert.equal(k.laser_web_img_dims_decode(ptr,ptr+8),0)
    assert.equal(ram.readBigUInt64LE(ptr+8),(BigInt(w)<<32n)|BigInt(h))
    count++
}
console.log(count)
