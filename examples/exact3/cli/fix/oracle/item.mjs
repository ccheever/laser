import assert from 'node:assert/strict'
import fs from 'node:fs'

export function checkItem(k){
    const base=k.memory.grow(1)*65536
    const mem=Buffer.from(k.memory.buffer)
    const at=i=>base+512+i*8192
    function slice(i,n){
        const ptr=base+8*i
        assert.ok(n<=8192)
        mem.writeUInt32LE(at(i),ptr)
        mem.writeUInt32LE(n,ptr+4)
        return ptr
    }
    let calls=0
    function check(code){assert.equal(code,0);calls++}
    function write(p,values){values.forEach((value,i)=>mem.writeUInt32LE(value,p+i*4))}
    function words(p,n){return Array.from({length:n},(_,i)=>mem.readUInt32LE(p+i*4))}
    const s=at(2),items=at(3),out=at(4)
    for(const [groups,tail,links] of JSON.parse(fs.readFileSync('item.json'))){
        const n=links.length
        write(s,[n,n,4])
        Buffer.from(tail).copy(mem,at(0))
        const data=slice(0,tail.length)
        const slots=slice(1,n)
        check(k.laser_xcli_item_index(s,groups,data,slots,items))
        assert.deepEqual(words(items,2),[n,tail.length])
        assert.deepEqual(words(at(1),n),links.map(row=>row[0]))
        for(const [,i,group,detail] of links){
            check(k.laser_xcli_item_get(items,data,slots,i,out))
            assert.deepEqual(words(out,3),[i,group,detail])
        }
        check(k.laser_xcli_item_get(items,data,slots,n,out))
        assert.deepEqual(words(out,3),[0xffffffff,0,0])
    }
    const row=Array.from({length:14},(_,i)=>0xfffff100+i)
    write(s,row)
    write(at(1),[12])
    for(const n of [0,55,56]){
        check(k.laser_xcli_item_append(s,0,slice(0,n),out))
        assert.equal(mem[out],Number(n===56))
    }
    assert.deepEqual(words(at(0),14),row)
    check(k.laser_xcli_item_append(s,12,slice(0,68),out))
    assert.equal(mem[out],1)
    assert.deepEqual(words(at(0)+12,14),row)
    for(const n of [68,75,76]){
        check(k.laser_xcli_item_commit(slice(1,1),68,slice(0,n),out))
        assert.equal(mem[out],Number(n===76))
    }
    assert.equal(mem.readUInt32LE(at(0)),68)
    assert.deepEqual(words(at(0)+68,2),[1,12])
    return calls
}

if(process.argv[2]==='item'){
    const {instance:{exports:k}}=await WebAssembly.instantiate(fs.readFileSync('item.wasm'))
    console.log(checkItem(k))
}
