const words=(...xs)=>Buffer.from(new Uint32Array(xs).buffer)
const bad=0xffffffff
for (const p of [words(4,0,0),words(0,bad,bad),words(0,0,33),words(3,12,bad,0)]) assert.equal(invoke('symbol_message',p,128),-2)
for (const [name,p,s] of cases) for(let i=0;i<Buffer.byteLength(s);i++) assert.equal(invoke(name,p,i),-1)
