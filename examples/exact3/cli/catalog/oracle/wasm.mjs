import assert from 'node:assert/strict'
import fs from 'node:fs'
const read = file => fs.readFileSync(new URL(file, import.meta.url))
const {instance:{exports:k}}=await WebAssembly.instantiate(fs.readFileSync('manual.wasm'))
const base=k.memory.grow(24)*65536
const mem=Buffer.from(k.memory.buffer), result=base+128
const start=i=>base+512+131072*i
function slice(i,size,buf){
    const p=base+8*i
    mem.writeUInt32LE(start(i),p)
    mem.writeUInt32LE(size,p+4)
    if(buf) buf.copy(mem,start(i))
    return p
}
const loan=(i,buf)=>slice(i,buf.length,buf)
function pack(args){
    const parts=args.map(s=>Buffer.from(s))
    const b=Buffer.alloc(4+8*parts.length+parts.reduce((n,p)=>n+p.length,0))
    b.writeUInt32LE(args.length)
    let i=4+4*args.length
    parts.forEach((p,j)=>{
        b.writeUInt32LE(i,4+j*4)
        b.writeUInt32LE(p.length,i)
        p.copy(b,i+4)
        i+=4+p.length
    })
    return b
}
let calls=0
function invoke(name,...args){
    mem.fill(0,result,result+8)
    assert.equal(k['laser_xcli_'+name](...args,result),0,name)
    calls++
    return Number(mem.readBigInt64LE(result))
}
const [version,envelope,verbs,diagnostics]=JSON.parse(read('meta.json'))
const g=loan(0,read('../../oracle/grammar.bin'))
assert.equal(mem.readUInt32LE(start(0)+mem.readUInt32LE(start(0)+4)),verbs)
for(const item of read('cases.jsonl').toString().trim().split('\n')){
    const [name,args,target,expected]=JSON.parse(item)
    const n=invoke('line',loan(1,pack(args)),slice(2,8192))
    const input=slice(2,n)
    const buf=loan(3,Buffer.from(target??''))
    const parameters=name==='version'
        ?[g,loan(3,Buffer.from(version)),envelope,diagnostics]
        :[g,input,buf,Number(target!==null),slice(4,128),slice(5,8192)]
    if(name==='help'){
        if(expected[0]===0){
            const required=Buffer.from(expected).readUInt32LE(8+Buffer.from(expected).readUInt32LE(4))
            assert.equal(invoke(name,...parameters.slice(0,-1),slice(5,required-1),slice(6,expected.length)),-1)
            slice(5,8192)
        }else{
            assert.equal(invoke(name,...parameters.slice(0,-2),slice(4,0),slice(5,8192),slice(6,expected.length)),-1)
            slice(4,128)
        }
    }
    for(const size of [0,expected.length-1,expected.length]){
        const len=invoke(name,...parameters,slice(6,size))
        assert.equal(len,size<expected.length?-1:expected.length,JSON.stringify(args))
    }
    assert.deepEqual(mem.subarray(start(6),start(6)+expected.length),Buffer.from(expected))
}
console.log(calls)
