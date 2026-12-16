import fs from 'node:fs'
import assert from 'node:assert/strict'
const {instance:{exports:k}}=await WebAssembly.instantiate(fs.readFileSync('manual.wasm'))
const base=k.memory.grow(16)*65536
const mem=Buffer.from(k.memory.buffer)
const raw=fs.readFileSync(new URL('render.bin',import.meta.url))
const addrs=[1,2,6,8,9,10].map(i=>base+i*65536)
function view(i,len){
    const ptr=base+i*8
    mem.writeUInt32LE(addrs[i],ptr)
    mem.writeUInt32LE(len,ptr+4)
    return ptr
}
let pos=0,calls=0
function field(){
    const n=raw.readUInt32LE(pos)
    pos+=4+n
    return raw.subarray(pos-n,pos)
}
function run(g,n,want,stage=4096,stack=192,t=32768,b=131072) {
    g.copy(mem,addrs[0])
    mem[addrs[5]+n]=249
    const rc=k.laser_xcli_render(view(0,g.length),view(1,t),view(2,b),view(3,stack),
        view(4,stage),view(5,n),base+64)
    calls++
    assert.equal(rc,0)
    assert.equal(mem[addrs[5]+n],249)
    const size=Number(mem.readBigInt64LE(base+64))
    if(want===undefined)return size
    if(typeof want==='number')assert.equal(size,want)
    else{
        assert.equal(size,want.length)
        assert.deepEqual(mem.subarray(addrs[5],addrs[5]+size),want)
    }
}
let row=0
while(pos<raw.length){
    const g=field(),want=field(),n=want.length
    assert.ok(g.length<4096 && n<4096)
    if([4,5].includes(row)){
        const field=g.subarray(g.readUInt32LE(20),g.readUInt32LE(24))
        const a=want.indexOf('error[')
        const text=want.subarray(a,want.indexOf('\n\n',a)+1)
        for(const [size,tape,tmp,rc] of [[text.length+1,32768,4096,text.length],[text.length,32768,4096,-1],[4096,3,4096,-1],[4096,32768,1,-1]]){
            field.copy(mem,addrs[0])
            mem[addrs[5]+size]=249
            assert.equal(k.laser_xcli_dev_diagnostic(view(0,field.length),view(1,tape),view(2,131072),view(3,192),view(4,tmp),view(5,size),base+64),0)
            calls++
            assert.equal(Number(mem.readBigInt64LE(base+64)),rc)
            if(rc>=0)assert.deepEqual(mem.subarray(addrs[5],addrs[5]+rc),text)
            assert.equal(mem[addrs[5]+size],249)
        }
    }
    if(row===0){
        for(const v of [0,1,2]){
            mem.writeUInt32LE(v,addrs[0])
            assert.equal(k.laser_xcli_dev_diagnostic(view(0,4),view(1,32768),view(2,131072),view(3,192),view(4,0),view(5,4096),base+64),0)
            calls++
            assert.equal(Number(mem.readBigInt64LE(base+64)),v===1?-1:-2)
        }
        for(const [n,v] of [[0,1],[3,1],[4,0],[4,2],[4,1]]){
            mem.writeUInt32LE(v,addrs[0])
            assert.equal(k.laser_xcli_dev_diagnostic(view(0,n),view(1,32768),view(2,131072),view(3,192),view(4,4096),view(5,4096),base+64),0)
            calls++
            assert.equal(Number(mem.readBigInt64LE(base+64)),-2)
        }
    }
    row++
    run(g,n,want)
    const invalid=(offset,x)=>{
        const changed=Buffer.from(g)
        changed.writeUInt32LE(x,offset)
        run(changed,n,-2)
    }
    if(g.readUInt32LE(g.readUInt32LE(24))) invalid(g.readUInt32LE(24)+8,0xffffffff)
    if(g.readUInt32LE(g.readUInt32LE(28))){
        const begin=g.readUInt32LE(28)+4
        invalid(begin,g.readUInt32LE(32)-begin-8)
    }
    invalid(g.readUInt32LE(36),0)
    invalid(40,g.readUInt32LE(40)+1)
    const version=want.lastIndexOf(Buffer.from("1.0 · "))
    if(version>0)run(g,version+1,-1)
    for(const cap of [0,1,2,n>>1,n-1])run(g,cap,-1)
    run(g,n,-1,1)
    run(g,n,-1,4096,2)
    if(g.readUInt32LE(g.readUInt32LE(20))){
        run(g,n,-1,4096,192,0)
        run(g,n,-1,4096,192,32768,0)
        // Find the last capacity at which catalog ingestion succeeds
        // and the diagnostic tree runs out of nodes. A short loan must
        // request growth even when the catalog fits.
        let lo=0,hi=32768
        while(hi-lo>1){
            const mid=(lo+hi)>>1
            const r=run(g,n,undefined,4096,192,mid)
            assert.ok(r===-1||r===n)
            if(r<0)lo=mid
            else hi=mid
        }
        run(g,n,-1,4096,192,lo)
        run(g,n,want,4096,192,hi)
    }else run(g,n,want,4096,192,0,0)
    run(g.subarray(0,47),n,-2)
    for(const at of [0,16,20,24,28,32,36,40,44]){
        const short=Buffer.from(g)
        short.writeUInt32LE(0xffffffff,at)
        run(short,n,-2)
    }
}
const words=(...v)=>{
    const out=Buffer.alloc(4*v.length)
    v.forEach((value,i)=>out.writeUInt32LE(value,i*4))
    return out
}
function fieldCase(schema,g,n,expected){
    g.copy(mem,addrs[0])
    mem[addrs[5]+n]=173
    assert.equal(k.laser_xcli_render_field(view(0,g.length),schema,view(3,192),view(5,n),base+64),0)
    calls++
    assert.equal(mem[addrs[5]+n],173)
    const got=Number(mem.readBigInt64LE(base+64))
    if(typeof expected==='number')assert.equal(got,expected)
    else{
        assert.equal(got,Buffer.byteLength(expected))
        assert.equal(mem.toString('utf8',addrs[5],addrs[5]+got),expected)
    }
}
fieldCase(0,words(),2,-2)
fieldCase(20,words(),8,-2)
fieldCase(20,words(0),2,'[]')
fieldCase(20,words(0,0),8,-2)
fieldCase(30,words(6,42),64,-2)
fieldCase(30,words(6,0),2,'""')
fieldCase(30,words(6,1).subarray(0,7),64,-2)
fieldCase(30,words(7,1),1,-2)
fieldCase(30,words(7,1),0,-1)
fieldCase(30,words(7,1,7,1),1,-1)
fieldCase(30,words(8,1,2,0).subarray(0,12),64,-2)
fieldCase(30,words(8,1,0,0),9,'{"":null}')
fieldCase(30,words(8,1,0,0),2,-1)
fieldCase(30,words(8),64,-2)
fieldCase(30,words(8,1,0xffffffff,0),64,-2)
fieldCase(20,words(1,0,4),64,-2)
fieldCase(20,words(1,0,0),5,-1)
fieldCase(20,words(1,0,0),256,-2)
fieldCase(30,words(9),64,-2)
fieldCase(30,words(3,1),64,-2)
// One Diagnostic with all strings empty and all options absent.
// Invalid action tags must be rejected before choosing a variant.
const badAction=words(1, 0,0,0,0, 0,0,0,0, 0,0, 1,0,0,2, 0,0,0)
fieldCase(20,badAction,4096,-2)
const prefix='{"id":"","class":"finding","severity":"error","message":"","range":null,"lost":null,"expected":null,"actual":null,"related":[],"host_fact":null,"fixes":[{"title":"","applicability":"machine-applicable","action":{'
fieldCase(20,badAction,prefix.length,-2)
assert.equal(k.laser_xr_private_checks(view(1,32768),view(2,131072),base+64),0)
assert.equal(mem[base+64],1)
calls++
for(const index of [2,3,4,5,6,7,8,10,13]){
    const invalid=Buffer.from(badAction)
    invalid.writeUInt32LE(255,index*4)
    fieldCase(20,invalid,4096,-2)
}

for(const [kind,message,place,present,line,col,answer] of JSON.parse(fs.readFileSync(new URL('panic.json',import.meta.url)))){
    const a=Buffer.from(message),b=Buffer.from(place),want=Buffer.from(answer)
    a.copy(mem,addrs[0])
    b.copy(mem,addrs[1])
    for(const n of new Set([0,Math.max(want.length-1,0),want.length])){
        mem[addrs[5]+n]=127
        const rc=kind===4?k.laser_xcli_public_location(view(0,a.length),view(5,n),base+64):
             k.laser_xcli_process_record(kind,view(0,a.length),view(1,b.length),Number(present),line,col,view(5,n),base+64)
        assert.equal(rc,0)
        calls++
        assert.equal(mem[addrs[5]+n],127)
        assert.equal(mem.readUInt32LE(base+64),want.length)
        if(n===want.length)assert.deepEqual(mem.subarray(addrs[5],addrs[5]+n),want)
    }
}
assert.equal(k.laser_xcli_process_record(4,view(0,0),view(1,0),0,0,0,view(5,0),base+64),0)
assert.equal(mem.readUInt32LE(base+64),0)
calls++
const pretty=fs.readFileSync(new URL('pretty.bin',import.meta.url))
let at=0
function take(){
    const n=pretty.readUInt32LE(at)
    at+=4+n
    return pretty.subarray(at-n,at)
}
while(at<pretty.length){
    const g=take(),extra=take(),want=take(),n=want.length
    g.copy(mem,addrs[0])
    extra.copy(mem,addrs[1])
    const check=(cap,t=8192,s=192,a=g.length,e=extra.length)=>{
        mem[addrs[5]+cap]=246
        const rc=k.laser_xcli_process_json(view(0,a),view(1,e),view(3,s),view(4,t),view(5,cap),base+64)
        assert.equal(rc,0)
        assert.equal(mem[addrs[5]+cap],246)
        calls++
        return Number(mem.readBigInt64LE(base+64))
    }
    assert.equal(check(n,0,192,48),-1)
    if(!extra.readUInt32LE(4)){
        assert.equal(check(n,0,192,g.length,8),-1)
        assert.equal(check(n,0,192,g.length,7),-2)
        const result=want.indexOf(Buffer.from('"result": '))+10
        const prefix=want.subarray(0,result).toString().replace(/\s/g,'')
        mem.writeUInt32LE(79,addrs[1]+8)
        assert.equal(check(n,prefix.length),-2)
        extra.copy(mem,addrs[1])
    }
    assert.equal(check(n),n)
    assert.deepEqual(mem.subarray(addrs[5],addrs[5]+n),want)
    for(const cap of [0,1,2,3,n>>1,n-1])assert.equal(check(cap),-1)
    assert.equal(check(n,8192,1),-1)
    assert.equal(check(n,8192,192,47),-2)
    assert.equal(check(n,8192,192,g.length,7),-2)
    for(const t of [0,2,12,73,150,200])assert.equal(check(n,t),-1)
    let low=200, high=8192
    while(high-low>1){
        const mid=(low+high)>>1
        const result=check(n,mid)
        assert.ok(result===n||result===-1)
        if(result<0)low=mid
        else high=mid
    }
    assert.equal(check(n,high),n)
    assert.equal(check(n,low),-1)
}
const state=i=>mem.readUInt32LE(addrs[3]+i*4)
for(const json of [0,1])for(const code of [0,2,4])for(const first of [2,3,4,5,6]){
    mem.fill(0,addrs[3],addrs[3]+24)
    function step(reply,n,want,op=state(0),length=6){
        const before=Buffer.from(mem.subarray(addrs[3],addrs[3]+24))
        assert.equal(k.laser_xcli_emit(json,code,op,reply,n,view(3,length),base+64),0)
        if(want===0)assert.deepEqual(mem.subarray(addrs[3],addrs[3]+24),before)
        calls++
        assert.equal(mem.readUInt32LE(base+64),want)
    }
    const write=json||code===0?3:4
    step(0,0,0,0,5)
    step(0,0,0,1)
    step(1,0,0)
    step(0,1,0)
    step(0,0,json?1:2)
    step(0,0,0)
    step(1,8,write)
    step(2,9,0)
    step(2,1,0,write===3?4:3)
    mem.writeUInt32LE(7-write,addrs[3]+20)
    step(2,1,0)
    mem.writeUInt32LE(write,addrs[3]+20)
    step(1,0,0)
    step(3,0,0)
    step(2,1,write)
    step(5,0,write)
    assert.equal(state(1),1)
    if(first===4){
        step(4,0,9)
        assert.equal(state(3),code)
    }else{
        if(first===2)step(2,0,write+4)
        else{
            step(2,7,write+2)
            step(3,1,0)
            step(first,0,first===3?9:write+4)
        }
        if(first!==3){
            assert.equal(state(4),first===2?2:1)
            step(1,6,4)
            if(first===5)step(6,0,9)
            else{step(2,6,6);step(first===2?3:6,0,9)}
            assert.equal(state(3),3)
        }else assert.equal(state(3),code)
    }
    step(0,0,0)
    step(1,0,0)
}
for(const zero of [0,1]){
    const message=Buffer.from('failed to write whole buffer')
    const expected=zero?message:Buffer.from('failed')
    message.copy(mem,addrs[0])
    assert.equal(k.laser_xcli_emit_detail(zero,view(0,6),view(5,expected.length),base+64),0)
    calls++
    assert.equal(mem.readUInt32LE(base+64),expected.length)
    assert.deepEqual(mem.subarray(addrs[5],addrs[5]+expected.length),expected)
}
assert.equal(k.laser_xp_private_checks(base+64),0)
assert.equal(mem[base+64],1)
calls++
const argumentsData=fs.readFileSync(new URL('arguments.bin',import.meta.url))
let cursor=0
function loan(){
    const n=argumentsData.readUInt32LE(cursor)
    cursor+=4+n
    return argumentsData.subarray(cursor-n,cursor)
}
while(cursor<argumentsData.length){
    const raw=loan(),want=loan()
    const n=raw.readUInt32LE(0)
    raw.copy(mem,addrs[0])
    function read(cap,bytes=512,count=n,end=raw.length){
        mem[addrs[5]+cap]=243
        assert.equal(k.laser_xcli_os_args(view(0,end),view(1,bytes),view(3,count),view(5,cap),base+64),0)
        calls++
        assert.equal(mem[addrs[5]+cap],243)
        return Number(mem.readBigInt64LE(base+64))
    }
    assert.equal(read(want.length),want.length)
    assert.deepEqual(mem.subarray(addrs[5],addrs[5]+want.length),want)
    for(const cap of [0,1,4,8,want.length-1])assert.equal(read(cap),want.length)
    assert.equal(read(want.length,12+4*n),-1)
    if(n)assert.equal(read(want.length,512,n-1),-1)
    if(!n)assert.equal(read(want.length,13),want.length)
    if(n===1){
        mem.writeUInt32LE(1,addrs[0]+4)
        assert.equal(read(want.length,512,n,8),-2)
        raw.copy(mem,addrs[0])
    }
    assert.equal(read(want.length,512,n,raw.length-1),-2)
    assert.equal(read(want.length,512,n,raw.length+1),-2)
    let left=0,right=512
    while(right-left>1){
        const mid=(left+right)>>1
        if(read(want.length,mid)===-1)left=mid
        else right=mid
    }
    assert.equal(read(want.length,right),want.length)
    assert.deepEqual(mem.subarray(addrs[5],addrs[5]+want.length),want)
}
const projected=fs.readFileSync(new URL('projection.bin',import.meta.url))
cursor=0
function bytes(){
    const n=projected.readUInt32LE(cursor)
    cursor+=4+n
    return projected.subarray(cursor-n,cursor)
}
while(cursor<projected.length){
    const kind=projected.readUInt32LE(cursor)
    cursor+=4
    const g=bytes(),want=bytes()
    g.copy(mem,addrs[0])
    function read(n,tmp=4096,b=4096,t=4096,seen=128){
        const call=kind===0?k.laser_xcli_receipt_input:k.laser_xcli_finish
        const args=[view(0,g.length)]
        if(kind!==0)args.push(kind-1)
        mem[addrs[5]+n]=235
        assert.equal(call(...args,view(1,tmp),view(2,b),view(3,t),view(4,seen),view(5,n),base+64),0)
        calls++
        assert.equal(mem[addrs[5]+n],235)
        return Number(mem.readBigInt64LE(base+64))
    }
    assert.equal(read(want.length),want.length)
    assert.deepEqual(mem.subarray(addrs[5],addrs[5]+want.length),want)
    for(let cap=0;cap<want.length;cap++)assert.equal(read(cap),-1)
    if(kind===0)assert.equal(read(want.length,4096,4096,4096,0),-1)
    for(const short of [[0],[4096,0],[4096,4096,0]])assert.equal(read(want.length,...short),-1)
}
for(let mode=0;mode<=4;mode++){
    for(let req=0;req<=15;req++){
        for(let reply=0;reply<=3;reply++){
            function step(size=2,pending=req,entry=mode){
                mem.writeUInt32LE(entry,addrs[4])
                mem.writeUInt32LE(pending,addrs[4]+4)
                assert.equal(k.laser_xcli_invoke(mode,req,reply,view(4,size),base+64),0)
                calls++
                const value=mem.readUInt32LE(base+64)
                assert.equal(mem.readUInt32LE(addrs[4]+4),value||pending)
                return value
            }
            const normal=[0,2,4,4,5,6,7,8,10,mode?12:11,mode?12:11,mode===3?14:12,0,11,0,0]
            const next=req===0?(reply===0?[1,4,5,13,0][mode]:0):
                reply===1?normal[req]:reply===2?({2:3,4:9,6:9}[req]||0):0
            assert.equal(step(),next)
            assert.equal(step(1),0)
            assert.equal(step(2,req+1),0)
            if(req)assert.equal(step(2,req,mode+1),0)
        }
    }
}
console.log(calls)
