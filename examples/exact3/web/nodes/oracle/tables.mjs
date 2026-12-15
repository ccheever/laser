// Read the committed text vectors independently of the K replay packer.
import {readFileSync} from 'node:fs'
import assert from 'node:assert/strict'
const {instance:{exports:k}}=await WebAssembly.instantiate(readFileSync(process.argv[2]))
const base=k.memory.grow(1)*65536
const memory=()=>Buffer.from(k.memory.buffer)
const result=base+64, dest=base+72, start=base+4096
function descriptor(ptr,addr,len){
    memory().writeUInt32LE(addr,ptr)
    memory().writeUInt32LE(len,ptr+4)
    return ptr
}
function input(i,bytes,width=1){
    const b=Buffer.from(bytes), addr=base+128+i*512
    assert(b.length<=512)
    b.copy(memory(),addr)
    return descriptor(base+i*8,addr,b.length/width)
}
function bytes(fn,params,expected){
    const b=Buffer.from(expected)
    assert.equal(fn(...params,descriptor(dest,start,b.length),result),0)
    assert.equal(memory().readBigInt64LE(result),BigInt(b.length))
    assert.deepEqual(memory().subarray(start,start+b.length),b)
    if(b.length){
        assert.equal(fn(...params,descriptor(dest,start,b.length-1),result),0)
        assert.equal(memory().readBigInt64LE(result),-1n)
    }
}
let count=0
for(const line of readFileSync('oracle/tables.tsv','utf8').split('\n')){
    if(!line)continue
    const [family,...args]=line.split('\t')
    if(family==='attr'){
        const [id,ns,ty,tag,value,expected]=args
        bytes(k.laser_web_props_print,[+id,+ns,+ty,input(0,tag),input(1,value),
            input(2,'target'),input(3,[6,0,0,0],4)],expected)
    }else if(family==='edges'){
        const [name,prefix,suffix,open,keyed]=args
        const params=[input(0,name),input(1,prefix),input(2,suffix)]
        for(const mode of [0,1]){
            assert.equal(k.laser_web_nodes_edges(...params,mode,result),0)
            assert.equal(memory()[result],Number(mode?keyed:open))
        }
    }else if(family==='url'){
        const [sink,hex,status,why]=args
        const params=[input(0,Buffer.from(hex,'hex')),+sink]
        assert.equal(k.laser_web_nodes_url(...params,result),0)
        assert.equal(memory().readUInt32LE(result),+status)
        bytes(k.laser_web_nodes_url_error,params,Buffer.from(why,'hex'))
    }else{
        const [id,label,kind,text,printer='0',target='0',svg='']=args
        const fn=k['laser_web_nodes_'+(family==='node'?'emit':family)]
        const fields=[text,svg,label,[+kind,+printer,+target]]
        fields.forEach((field,i)=>bytes(fn,[+id,i],field))
    }
    count++
}
assert.equal(count,1059)
console.log(count)
