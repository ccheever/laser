// Exercise the actual record-slice ABI, including refusal atomicity.
// Stored floats are transported without arithmetic, so compare all bits.
import {readFileSync} from 'node:fs'
import assert from 'node:assert/strict'
const {instance}=await WebAssembly.instantiate(readFileSync('pages.wasm'))
const k=instance.exports
const base=k.__heap_base.value
k.memory.grow(1)
const mem=Buffer.from(k.memory.buffer)
const src=base+64, dst=base+80, row=base+96, data=base+128, copy=base+256
const get=i=>mem.readUInt32LE(i)
const put=(i,v)=>mem.writeUInt32LE(v>>>0,i)
function loan(desc,start,n){put(desc,start);put(desc+4,n)}
loan(src,data,3)
loan(dst,copy,3)
function call(name,...args) {
    assert.equal(k['laser_gc_pages_'+name](...args,base),0,name)
    return get(base)
}
let edits=0
function change(at,tag,payload,expected) {
    put(row,tag);put(row+4,payload);put(row+8,~payload);put(row+12,payload)
    const before=Buffer.from(mem.subarray(data,data+48))
    assert.equal(call('exchange_cell',src,at,row),expected)
    if(expected===5) assert.deepEqual(mem.subarray(data,data+48),before)
    else {
        assert.deepEqual(mem.subarray(base,base+16),before.subarray(16*at,16*at+16))
        mem.copy(before,16*at,row,row+16)
        assert.deepEqual(mem.subarray(data,data+48),before)
    }
    edits++
}
for(const at of [0,1,2]){
    for(const tag of [1,2,3,4]) {
        assert.equal(call('cell_at',src,at),0)
        change(at,0,0,5)
        change(at,tag,0,0)
        assert.equal(call('cell_at',src,at),tag)
        for(const bits of [0,0x80000000,0x7f800000,0xff800000,0x7fc12345,1,0xffffffff]) {
            change(at,tag,bits,tag)
            assert.equal(call('copy_cells',src,dst),1)
            assert.deepEqual(mem.subarray(data,data+48),mem.subarray(copy,copy+48))
        }
        change(at,tag===4?1:tag+1,13,5)
        change(at,5,0,5)
        change(at,0,0,tag)
    }
}
for(const i of [3,0xffffffff]){
    assert.equal(call('cell_at',src,i),0)
    change(i,1,14,5)
}
for(const n of [2,4]){
    loan(dst,copy,n)
    mem.fill(173,copy,copy+64)
    assert.equal(call('copy_cells',src,dst),0)
    assert.deepEqual(mem.subarray(copy,copy+64),Buffer.alloc(64,173))
}
console.log(edits,'wasm32 cell edits and refusals matched')
