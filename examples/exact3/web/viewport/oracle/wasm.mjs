import {readFileSync} from "node:fs"
import assert from "node:assert/strict"
const binary=readFileSync(process.argv[2])
const {instance:{exports:k}}=await WebAssembly.instantiate(binary)
const heap=Number(k.__heap_base.value)
let calls=0
// Reserve space below the allocator's next growth. Reacquire views after calls.
const inputs=process.argv[4]==="pointer"?["guards"]:process.argv[4]==="fixture"?["repeated"]:["vectors","boundaries","color","guards","comparisons"]
if(process.argv[3] && process.argv[4]!=="fixture")inputs.push("repeated")
const pointer=process.argv[4]==="pointer"
const mismatches=[]
const rows=inputs.map(n=>readFileSync("oracle/"+n+".jsonl","utf8")).join("").trim().split("\n").map(JSON.parse)
const need=Math.max(...rows.map(r=>Buffer.byteLength(JSON.stringify(r))*4))+65536
k.memory.grow(Math.ceil((need+heap)/65536))
for(const [op,f,id,s,x,m,answer] of rows){
    if(pointer && !(op===14 && f===1280 && m.length===6 && m[0]===8)) continue
    let b=Buffer.from(k.memory.buffer)
    let addr=heap, at=heap+96
    function slice(data,width=1){
        const slot=addr
        b.writeUInt32LE(at,addr)
        b.writeUInt32LE(data.length/width,addr+4)
        data.copy(b,at)
        addr+=8
        at=(at+data.length+7)&~7
        return slot
    }
    const a=slice(Buffer.from(s)), extra=slice(Buffer.from(x))
    const meta=slice(Buffer.from(new Uint32Array(m).buffer),4)
    const tag=at, status=slice(Buffer.alloc(4),4)
    const expected=Buffer.from(answer.Ok??answer.Err)
    const out=at, cap=Math.max(expected.length,Buffer.byteLength(s)+Buffer.byteLength(x)+8192)
    const dst=slice(Buffer.alloc(cap)), result=heap+48
    b[out+cap]=0xa5
    assert.equal(k.laser_web_viewport_emit(op,f,id,a,extra,meta,status,dst,result),0)
    b=Buffer.from(k.memory.buffer)
    if(pointer){
        const actual=Number(b.readBigInt64LE(result))
        assert.equal(b.readUInt32LE(tag),0)
        assert(actual>=0 && actual<=cap)
        if(!b.subarray(out,out+actual).equals(expected)){
            mismatches.push({mask:m[5],expected:expected.length,actual})
        }
        calls++
        continue
    }
    assert.equal(Number(b.readBigInt64LE(result)),expected.length)
    assert.equal(b.readUInt32LE(tag),answer.Ok===undefined?5:0)
    assert.deepEqual(b.subarray(out,out+expected.length),expected)
    assert.equal(b[out+cap],0xa5)
    calls++
}
if(pointer){
    console.log(JSON.stringify({calls,mismatches}))
    process.exit(mismatches.length ? 1 : 0)
}
let names=0
for (const line of readFileSync("oracle/fields.tsv","utf8").trimEnd().split("\n")) {
    const [hex,tag]=line.split("\t")
    const src=Buffer.from(hex,"hex")
    const b=Buffer.from(k.memory.buffer)
    src.copy(b,heap+64)
    b.writeUInt32LE(heap+64,heap)
    b.writeUInt32LE(src.length,heap+4)
    assert.equal(k.laser_web_viewport_field(heap,heap+16),0)
    assert.equal(b.readInt32LE(heap+16),Number(tag))
    names++
}
const tests=Object.keys(k).filter(n=>n.startsWith("laser_test_web_"))
assert.equal(tests.length,Number(process.argv[3]??0))
for (const t of tests) {
    assert.equal(k[t](heap+16),0,t)
    assert.equal(Buffer.from(k.memory.buffer)[heap+16],1,t)
}
console.log(JSON.stringify({calls,names,bytes:binary.length,private:tests.length}))
