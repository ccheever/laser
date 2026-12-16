import {readFileSync} from "node:fs"
import assert from "node:assert/strict"

const [binary, ...files]=process.argv.slice(2)
const {instance:{exports:k}}=await WebAssembly.instantiate(readFileSync(binary))
const heap=Number(k.__heap_base.value)
k.memory.grow(4)
let calls=0
const scalars=new Set(["pin","retained","enabled","floating","varies","final","managed","handler","dynamic","candidate","bare","token","ink_token","color_kind","literal_text","fixed","changing","conflict","more","attached"])
function check(row,short=false) {
    const [name,...args]=row.split("\t")
    let expected=args.pop()
    const scalar=scalars.has(name.slice("web_modes_".length))||name==="web_mode_read"||name==="kh_tuples"
    const result=heap+96
    let desc=heap
    let offset=heap+128
    let ram=Buffer.from(k.memory.buffer)
    function slice(data) {
        const d=desc
        ram.writeUInt32LE(offset,d)
        ram.writeUInt32LE(data.length,d+4)
        data.copy(ram,offset)
        offset+=data.length
        desc+=8
        return d
    }
    const inputs=args.map(x=>x[0]==="n"?Number(x.slice(1)):slice(Buffer.from(x.slice(1),"hex")))
    const answer=expected[0]==="x"?Buffer.from(expected.slice(1),"hex"):null
    const pos=offset
    if(!scalar)inputs.push(slice(Buffer.alloc((answer?.length??0)-(short?1:0),0xa5)))
    ram[offset]=0xa5
    ram.writeBigUInt64LE(0n,result)
    assert.equal(k["laser_"+name](...inputs,result),0,name)
    ram=Buffer.from(k.memory.buffer)
    const n=name==="kh_tuples"?Number(ram.readBigUInt64LE(result)):scalar?ram.readUInt32LE(result):Number(ram.readBigInt64LE(result))
    assert.equal(n,short?-1:(answer?.length??Number(expected.slice(1))),name)
    if(answer&&!short)assert.deepEqual(ram.subarray(pos,pos+n),answer,name)
    assert.equal(ram[offset],0xa5,name)
    calls++
    if(!short&&answer?.length)check(row,true)
}
for(const file of files)for(const row of readFileSync(file,"utf8").trimEnd().split("\n"))check(row)
for(const name of Object.keys(k).filter(n=>n.startsWith("laser_test_web_"))){
    assert.equal(k[name](heap),0,name)
    assert.equal(Buffer.from(k.memory.buffer)[heap],1,name)
    calls++
}
console.log(JSON.stringify({calls}))
