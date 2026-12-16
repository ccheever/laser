import fs from 'node:fs'
import assert from 'node:assert/strict'
const {instance:{exports:k}}=await WebAssembly.instantiate(fs.readFileSync('manual.wasm'))
const base=k.memory.grow(10)*65536
const m=Buffer.from(k.memory.buffer)
let calls=0
for(const name of Object.keys(k).filter(s=>s.startsWith('laser_test_xcli_'))){
    const args=name.startsWith('laser_test_xcli_publish_')?
        [view(3,base+65536,32768),view(4,base+327680,131072)]:[]
    assert.equal(k[name](...args,base),0,name)
    assert.equal(m[base],1,name)
    calls++
}
assert.equal(calls,Number(process.argv[2]))
const slot=base+512
function view(i,address,n){
    const ptr=base+32+8*i
    m.writeUInt32LE(address,ptr)
    m.writeUInt32LE(n,ptr+4)
    return ptr
}
const word=view(0,base+320,1)
const dst=view(1,base+640,4096)
m[base+320]=45
for(let i=0;i<2;i++){
    for(let op=0;op<11;op++){
        for(let reply=0;reply<5;reply++){
            for(let n=0;n<5;n++){
                for(const stale of [0,1]){
                    m.fill(0,slot,slot+16)
                    m.writeUInt32LE(op+stale,slot)
                    const s=view(2,slot,n)
                    const rc=i?k.laser_xcli_session(2,op,reply,word,s,dst,base):
                        k.laser_xcli_launch_step(1,1,word,op,reply,42,s,base)
                    assert.equal(rc,0)
                    const v=m.readUInt32LE(base)
                    let valid=!stale && n===4 && (op===0?reply===0:reply===1||reply===2||reply===3)
                    if(i){
                        valid=valid && op<8 && (op===4||reply<=1||([5,6].includes(op)&&reply===2))
                    }else{
                        valid=valid && op<=6 && (op===6||reply<3)
                    }
                    assert.equal(!!v,valid,JSON.stringify({i,op,reply,n,stale,v}))
                    assert.equal(m.readUInt32LE(slot),v||op+stale)
                    calls++
                }
            }
        }
    }
}
const packet=base+320
function web(utf8,size,space=15){
    assert.equal(k.laser_xcli_web_options(view(0,packet,size),utf8,view(2,slot,space),dst,base),0)
    calls++
    return Number(m.readBigInt64LE(base))
}
assert.equal(web(0,0),23)
assert.equal(m.subarray(base+640,base+663).toString(),'Arguments must be UTF-8')
assert.equal(web(1,0),-2)
assert.equal(web(1,0,14),-2)
m.writeUInt32LE(1,packet)
for(const at of [7,9]){
    m.writeUInt32LE(at,packet+4)
    assert.equal(web(1,8),-2)
}
for(let op=0;op<13;op++){
    for(let reply=0;reply<4;reply++){
        for(const [n,size,stale] of [[3,15,0],[2,15,0],[3,14,0],[3,15,1]]){
            m.fill(0,slot,slot+96)
            m.writeUInt32LE(op+stale,slot)
            assert.equal(k.laser_xcli_web_step(view(0,slot+16,size),op,reply,0,
                         view(1,packet,1),view(2,slot,n),view(3,base+1024,256),base),0)
            const v=m.readUInt32LE(base)
            calls++
            const valid=n===3&&size===15&&!stale&&op<11&&
                (op===0?reply===0:reply===1||reply===2&&(op===1||op===9))
            assert.equal(!!v,valid)
            assert.equal(m.readUInt32LE(slot),v||op+stale)
        }
    }
}
const data=fs.readFileSync(new URL('web-output.bin',import.meta.url))
let cursor=0
function field(){
    const n=data.readUInt32LE(cursor)
    cursor+=4+n
    return data.subarray(cursor-n,cursor)
}
while(cursor<data.length){
    const g=field(),extra=field(),terminal=field(),json=field()
    const start=base+1024
    g.copy(m,start)
    extra.copy(m,base+16384)
    function print(asJson,capacity,end=g.length,stack=192,tmp=8192,table=32768){
        const buf=base+32768
        m[buf+capacity]=237
        const rc=k.laser_xcli_web_print(asJson,view(0,start,end),view(1,base+16384,extra.length),
                 view(2,base+65536,table),view(3,base+327680,131072),view(4,base+458752,stack),
                 view(5,base+462848,tmp),view(6,buf,capacity),base)
        assert.equal(rc,0)
        calls++
        assert.equal(m[buf+capacity],237)
        return Number(m.readBigInt64LE(base))
    }
    const n=terminal.length
    assert.equal(print(0,n,g.readUInt32LE(24)),n)
    assert.equal(print(0,n-1),-1)
    assert.equal(print(1,json.length-1),-1)
    assert.equal(print(1,json.length,47),-2)
    assert.equal(print(0,n,47),-2)
    assert.equal(print(0,n,g.length,192,0),-1)
    if(g.readUInt32LE(24)>g.readUInt32LE(20)+4)assert.equal(print(0,n,g.length,192,8192,0),-1)
    for(const off of [16,20,24]){
        m.writeUInt32LE(0,start+off)
        assert.equal(print(0,n),-2)
        g.copy(m,start)
    }
}
const parts=view(0,slot,11)
const empty=view(1,packet,0)
for(const [n,size,room] of [[0,4,11],[1,7,11],[2,8,11],[1,8,10],[0,0,11]]){
    m.writeUInt32LE(n,packet)
    assert.equal(k.laser_xcli_entry(view(2,packet,size),1,1,view(3,slot,room),base),0)
    assert.equal(m.readUInt32LE(base),0)
    calls++
}
for(let op=0;op<=24;op++){
    for(let reply=0;reply<=3;reply++){
        for(const [n,stale] of [[11,0],[10,0],[11,1]]){
            m.fill(0,slot,slot+44)
            m.writeUInt32LE(op+stale,slot)
            m.writeUInt32LE(20,slot+4)
            const valid=!stale&&n===11&&op>0&&op<=14&&op!==9&&
                (reply===1||reply===2&&(op!==12&&op!==14))
            assert.equal(k.laser_xcli_parts(op,reply,0,empty,empty,empty,empty,view(3,slot,n),base),0)
            assert.equal(!!m.readUInt32LE(base),valid,JSON.stringify({op,reply,n,stale}))
            if(op===13)assert.equal(m.readUInt32LE(slot+40),0)
            calls++
        }
    }
}
for(const path of ['chrome','','/','.','chrome/.','a//','..','./b','/x','p/q','x/./b','../x']){
    m.fill(0,slot,slot+44)
    m.writeUInt32LE(7,slot)
    m.write(path,packet)
    assert.equal(k.laser_xcli_parts(7,1,0,empty,empty,view(2,packet,path.length),empty,parts,base),0)
    assert.equal(m.readUInt32LE(base),['./b','/x','p/q','x/./b','../x'].includes(path)?10:8)
    calls++
}
console.log(calls)
