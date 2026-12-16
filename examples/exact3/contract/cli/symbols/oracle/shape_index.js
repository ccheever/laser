const words=(...xs)=>Buffer.from(new Uint32Array(xs).buffer)
for(const p of [words(2,0,0,0),words(0,1,0,0),words(1,0,0,99),words(0,1,0,0,0,99)]) assert.equal(invoke("symbol_shape_index",p,512),-2)
for(const [name,p,s] of cases) for(let n=0;n<s.length;n++) assert.equal(invoke(name,p,n),-1)
