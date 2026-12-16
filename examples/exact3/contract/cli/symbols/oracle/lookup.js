const lookup=(p,n=512)=>invoke("symbol_lookup",p,n)
const words=(...xs)=>Buffer.from(new Uint32Array(xs).buffer)
for(const x of [words(0),words(3,0,0,0,0,0),words(0,0,0,0,1,0),words(0,0,0,0,0,1)]) assert.equal(lookup(x),-2)
const first=cases.find(([name,p])=>p[16] && p[20])[1]
for (const at of [4,8,12,24,28,32,36,40]) {
    const p=Buffer.from(first)
    p.writeUInt32LE(0xffffffff,at)
    assert.equal(lookup(p),-2)
}
for (const [name,p,s] of cases) {
    for(let n=0;n<s.length;++n) assert.equal(lookup(p,n),-1)
}
