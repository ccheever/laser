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
const names=['android','ios','linux','macos','tvos','watchos','web','windows',
            'exact3-structural-v1','CONTRACT-SYNTAX','no app.contract found for --surface',
            'read app.contract: ','app.contract','app.json']
for(let i=0;i<=names.length;i++){
    const n=names[i]?.length||1
    for(const cap of [n-1,n,n+1]){
        m[start(2)+cap]=244
        assert.equal(k.laser_xcli_surface_text(i,view(2,cap),base),0)
        assert.equal(Number(m.readBigInt64LE(base)),cap<n||i===names.length?-1:n)
        assert.equal(m[start(2)+cap],244)
        if(i<names.length&&cap>=n)assert.equal(m.toString('utf8',start(2),start(2)+n),names[i])
        calls++
    }
}
for(let op=0;op<=6;op++){
    for(let size=0;size<=8;size++){
        for(const [len,shift,ok] of [[5,0,1],[6,1,1],[6,0,0],[6,0,1]]){
            m.fill(0,start(3),start(3)+24)
            m.writeUInt32LE(op+shift,start(3))
            for(let i=0;i<size;i++)m.writeUInt32LE(i+1,start(1)+4*i)
            let expect=op+1
            if(!ok&&op===1) expect=10
            if(!ok&&op===2) expect=11
            if(shift||len<6||op>4||op===3&&ok&&size%4) expect=0
            assert.equal(k.laser_xcli_surface(op,ok,view(1,size),view(0,0),view(3,len),base),0)
            assert.equal(m.readUInt32LE(base),expect)
            if(expect===4&&ok&&size===8)assert.equal(m.readUInt32LE(start(3)+12),30)
            calls++
        }
    }
}
const stale=Buffer.from('{"hosts":["ios"]}')
stale.copy(m,start(0))
m.writeUInt32LE(4,start(3))
assert.equal(k.laser_xcli_surface(4,0,view(1,0),view(0,stale.length),view(3,6),base),0)
assert.equal(m.readUInt32LE(start(3)+16),64)
calls++

console.log(calls)
