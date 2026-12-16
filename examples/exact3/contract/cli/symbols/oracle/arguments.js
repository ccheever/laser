const words=(...xs)=>Buffer.from(new Uint32Array(xs).buffer)
const check=(bytes,size)=>invoke("symbol_arguments",bytes,size)
for(const input of [words(1),words(1,0xffffffff),words(1,9,0),Buffer.concat([words(1,8,1),Buffer.from([255])])]) {
    assert.equal(check(input,512),-2)
}
const one=words(1,8,0)
assert.equal(check(one,0),-1)
assert.equal(check(one,1),-1)
assert.equal(check(one,2).toString(),"00")
const two=words(2,12,12,0)
assert.equal(check(two,0),-1)
assert.equal(check(two,1).toString(),"E")
for (const [name,p,s] of cases) {
    for (let n=0;n<Buffer.byteLength(s);++n) assert.equal(check(p,n),-1)
}
