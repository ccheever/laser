import {readFileSync} from 'node:fs'
import assert from 'node:assert/strict'
const {instance:{exports:k}}=await WebAssembly.instantiate(readFileSync(process.argv[2]))
const p=Number(k.__heap_base.value)
k.memory.grow(1)
const mem=Buffer.from(k.memory.buffer)
const slice=(at,start,len)=>{
    mem.writeUInt32LE(start,at)
    mem.writeUInt32LE(len,at+4)
}
slice(p+8,p+1024,512)
let count=0
for(const line of readFileSync('oracle/links.tsv','utf8').trimEnd().split('\n')){
    const [kind,src,expected]=line.split('\t')
    const data=Buffer.from(src,'hex')
    slice(p,p+32,data.length)
    data.copy(mem,p+32)
    assert.equal(k['laser_web_nodes_'+kind](p,p+8,p+16),0)
    const n=Number(mem.readBigInt64LE(p+16))
    assert.equal(n,expected.length/2)
    assert.equal(mem.subarray(p+1024,p+1024+n).toString('hex'),expected)
    count++
}
console.log(count)
