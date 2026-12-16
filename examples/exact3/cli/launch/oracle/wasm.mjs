import fs from 'node:fs'
import assert from 'node:assert/strict'
const {instance:{exports:k}}=await WebAssembly.instantiate(fs.readFileSync('manual.wasm'))
const base=k.memory.grow(2)*65536
const m=Buffer.from(k.memory.buffer)
let calls=0
for(const name of Object.keys(k).filter(s=>s.startsWith('laser_test_xcli_'))){
    assert.equal(k[name](base),0,name)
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
console.log(calls)
