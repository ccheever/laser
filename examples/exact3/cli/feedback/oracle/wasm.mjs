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
function view(i,n){
    const p=base+32+8*i
    m.writeUInt32LE(start(i),p)
    m.writeUInt32LE(n,p+4)
    return p
}
const start=i=>base+512+8192*i
for(const s of [Buffer.from([0xff]),Buffer.from('https://a.b'),Buffer.from('--token a'),Buffer.from('pwd=abcd'),Buffer.from('')]){
    s.copy(m,start(0))
    for(let room=0;room<=20;room++){
        for(const [tmp,d,stats] of [[room,64,2],[64,room,2],[room,room,1]]){
            for(const [i,n] of [[1,tmp],[2,d],[3,stats*4]])m[start(i)+n]=233
            assert.equal(k.laser_xcli_redact(view(0,s.length),view(1,tmp),view(2,d),view(3,stats),base),0)
            const n=s[0]===45?18:s[0]===112?14:s.length
            assert.equal(Number(m.readBigInt64LE(base)),s[0]===255||stats<2?-2:Math.min(tmp,d)<n?-1:n)
            for(const [i,n] of [[1,tmp],[2,d],[3,stats*4]])assert.equal(m[start(i)+n],233)
            calls++
        }
        assert.equal(k.laser_xcli_repro_url(view(0,s.length),view(2,room),base),0)
        assert.equal(Number(m.readBigInt64LE(base)),s[0]===255?-2:s[0]!==104?0:room<s.length?-1:s.length)
        calls++
    }
}
console.log(calls)
