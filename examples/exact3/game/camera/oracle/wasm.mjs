import {readFileSync} from "node:fs"
import assert from "node:assert/strict"

const {exports: k} = new WebAssembly.Instance(new WebAssembly.Module(readFileSync(process.argv[2])))
const base = k.memory.grow(1)*65536
const words = new Uint32Array(k.memory.buffer, base)
const rows = name => readFileSync("oracle/"+name+".tsv","utf8").trim().split(/\n+/).map(line=>line.split(/\s+/).map(Number))
let count=0
for (const row of rows("rect")) {
    words.set([base+64,6])
    words.set(row.slice(0,6),16)
    assert.equal(k.laser_cam_rect(base,base+32),0)
    assert.equal(words[8],row[12])
    assert.deepEqual([...words.slice(16,22)],row.slice(6,12))
    count++
}
words.fill(0)
for (const [op,n,status,offset,size,...data] of rows("rigs")) {
    if(op===5) words.fill(0,16,216)
    words.set([base+64,200,base+864,200,base+1664,50,base+1864,Math.max(0,n-50)])
    words.fill(0,416,466)
    words.set(data.slice(0,n),416)
    assert.equal(k.laser_cam_call(base,base+8,op,base+16,base+24,base+32),0)
    assert.equal(words[8],status,"status at row "+count)
    if(status<100) words.copyWithin(16,216,416)
    const normalize=(x,i)=>{
        const float=offset===29 || offset===91 || (offset===183 && i<15 && i!==10)
        const arg=i>=2 && [111,114,115,117,119,150,151,152,153,154].includes(status)
        return (float||arg) && (x&0x7fffffff)>0x7f800000 ? 0x7fc00000 : x
    }
    assert.deepEqual([...words.slice(216+offset,216+offset+size)].map(normalize),data.slice(n).map(normalize),"output at row "+count)
    count++
}
console.log("wasm32",count,"rows")
let checkpoints=0
for (const row of readFileSync("oracle/digest.tsv","utf8").trim().split("\n")){
    checkpoints++
    const [n,h]=row.split(" ")
    assert.equal(k.laser_cam_digest(+n,base),0)
    const result=()=>new DataView(k.memory.buffer).getBigUint64(base,true)
    assert.equal(result(),BigInt("0x"+h),n)
    if(+n===600){
        assert.equal(BigInt.asUintN(64,k.camera_digest()),BigInt("0x"+h))
        assert.equal(k.laser_cam_camera_digest(base),0)
        assert.equal(result(),BigInt("0x"+h))
    }
}
console.log(checkpoints,"digest checkpoints")
