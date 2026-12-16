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
while(pos<raw.length){
    const g=field(),want=field(),n=want.length
    assert.ok(g.length<4096 && n<4096)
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
console.log(calls)
