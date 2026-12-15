import {readFileSync} from 'node:fs'
import assert from 'node:assert/strict'

const mod=new WebAssembly.Module(readFileSync(process.argv[2]))
assert.deepEqual(WebAssembly.Module.imports(mod),[])
const k=new WebAssembly.Instance(mod).exports
const heap=Number(k.__heap_base.value)
k.memory.grow(4)
const mem=Buffer.from(k.memory.buffer)
let cursor,descriptor,calls=0,vectors=0
function reset() {
    descriptor=heap
    cursor=heap+256
}
// wasm32 passes a slice indirectly as a pair of 32-bit words.
function loan(data,width=1) {
    cursor=Math.ceil(cursor/width)*width
    const slot=descriptor
    descriptor+=8
    mem.writeUInt32LE(cursor,slot)
    mem.writeUInt32LE(data.length/width,slot+4)
    data.copy(mem,cursor)
    cursor+=data.length
    return slot
}
function invoke(name,args) {
    assert.equal(k['laser_web_'+name](...args,heap+192),0,name)
    calls++
    return Number(mem.readBigInt64LE(heap+192))
}
function bytes(name,args,expected,scratch=false) {
    for (const capacity of expected.length?[expected.length,expected.length-1]:[0]) {
        reset()
        const values=args.map(a=>Buffer.isBuffer(a)?loan(a):a)
        const start=cursor
        values.push(loan(Buffer.alloc(capacity)))
        mem[cursor++]=0xa5
        if(scratch) values.push(loan(Buffer.alloc(16384)))
        const n=invoke(name,values)
        assert.equal(n,capacity===expected.length?capacity:-1,name)
        assert.equal(mem[start+capacity],0xa5)
        if(n>=0) assert.deepEqual(mem.subarray(start,start+n),expected,name)
    }
    vectors++
}
const rows=name=>readFileSync('oracle/'+name+'.tsv','utf8').trimEnd().split('\n')
const hex=s=>s==='-'?Buffer.alloc(0):Buffer.from(s,'hex')
for(const [i,line] of rows('build').entries()) bytes('active_build_payload',[0,i],hex(line))
for(const line of rows('web')) {
    let [op,tag,raw,status,want]=line.split(' ')
    tag=Number(tag)
    const t=hex(raw)
    const [name,args]={
        factory:['active_auth_factory',[tag,t,Buffer.from('ƒ')]],
        seen:['active_auth_seen',[tag,t,Buffer.from('read()')]],
        refusal:['active_auth_refusal',[tag,0,0,0,0,Number(raw==='31'),Buffer.alloc(0)]],
        script:['active_account_script',[tag,0]],
        patch:['active_replies_patch',[tag,t]],
        reply:['active_auth_reply_fields',[tag,t]]
    }[op]
    if(status==='0') bytes(name,args,hex(want),op==='script')
    else {
        reset()
        assert.equal(invoke(name,[tag,loan(t),loan(Buffer.alloc(128))]),-4)
        bytes('events_hook_error',[Buffer.from(op==='patch'?'if(row.text!==undefined){':'/*account.reply.raw*/')],hex(want))
    }
}
for(const line of rows('walks')) {
    const [raw,...words]=line.split(' ')
    reset()
    const code=hex(raw),root=Buffer.alloc(8),empty=Buffer.alloc(0)
    root.writeBigUInt64LE(BigInt(code.length))
    const args=[0,0,0,loan(code),loan(root,8),loan(empty,8),loan(empty,8),loan(empty,4),
                loan(empty,8),loan(empty,4),loan(Buffer.alloc(128),8),loan(Buffer.alloc(8*words.length),8)]
    const dest=mem.readUInt32LE(args.at(-1))
    assert.equal(invoke('active_walk',args),words.length)
    words.forEach((word,i)=>assert.equal(mem.readBigUInt64LE(dest+i*8),BigInt(word)))
    vectors++
}
console.log(JSON.stringify({vectors,calls}))
