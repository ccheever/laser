// ABI-sized loans, including ones too large for local FixedArray tests.
const fs = require('node:fs')
const assert = require('node:assert/strict')
const moduleBytes = fs.readFileSync(process.argv[2])
const api = new WebAssembly.Instance(new WebAssembly.Module(moduleBytes)).exports
const base = api.memory.grow(32)*65536
const buf = Buffer.from(api.memory.buffer)
let pos = base
let checks = 0
function loan(size, stride=1) {
    const p=pos
    pos+=8+8*Math.ceil(size*stride/8)
    buf.fill(0,p,pos)
    buf.writeUInt32LE(p+8,p)
    buf.writeUInt32LE(size,p+4)
    return p
}
function bytes(s) {
    const data=Buffer.from(s)
    const p=loan(data.length)
    data.copy(buf,p+8)
    return p
}
function words(...values) {
    const p=loan(values.length,8)
    values.forEach((v,i)=>buf.writeBigUInt64LE(BigInt(v),p+8+8*i))
    return p
}
function check(name,result,...args) {
    const answer=pos
    buf.writeBigUInt64LE(0n,answer)
    const status=api["laser_lo_receipts_"+name](...args,answer)
    assert.equal(status,0,name+" status")
    assert.equal(buf.readBigUInt64LE(answer),BigInt(result),name)
    checks++
    pos=base
}
const bad=1n<<63n
for(const [flag,hit] of [[8,1],[0,0],[136,0]]) {
    check("reads",hit,bytes("source"),flag,0,words(),bytes(""))
}
for(const n of [0,1,65534,65535,65536]) {
    check("changed_readers",n>65535?bad:2,words(n,0,0,0,0),words(),bytes(""),loan(n),loan(2,8))
}
check("changed_readers",bad,words(0,0,0,0),words(),bytes(""),loan(0),loan(2,8))
check("changed_readers",bad,words(1,0,0,0,0),words(),bytes(""),loan(0),loan(2,8))
for (const capacity of [0,16,17,18,19]) {
    const dst=loan(capacity)
    check("diagnostic",18,0,bytes("x"),dst)
    if(capacity<18) assert.deepEqual(buf.subarray(dst+8,dst+8+capacity),Buffer.alloc(capacity))
    else assert.equal(buf.toString("ascii",dst+8,dst+26),"cause not found: x")
}
// Exercise both directions of link target binary search. The two-row
// fixtures already hit the midpoint. A three-row table forces a turn.
const span=(start,length)=>(BigInt(start)<<32n)|BigInt(length)
const none=(1n<<64n)-1n
for (const [link,target] of [[0,2],[2,0]]) {
    const data="abcx100644"
    const rows=[]
    const pair=JSON.stringify('["x", "100644"]')
    const entry="[Some("+pair+"), Some("+pair+")]"
    let expected=""
    for(let i=0;i<3;i++){
        const oid=span(3,1),mode=span(4,6)
        rows.push(span(i,1),oid,mode,oid,mode,none,none,i===link?span(target,1):none,1)
        expected+=data[i]+entry
    }
    expected+='link target "'+data[link]+'" "'+data[target]+'" x'
    const dst=loan(512), result=loan(7,8)
    check("parts",expected.length,bytes("u"),words(...rows),bytes(data),loan(128),result,dst)
    assert.equal(buf.readBigUInt64LE(result+8),4n)
    assert.equal(buf.toString("ascii",dst+8,dst+8+expected.length),expected)
}
// The fourth field may end at whitespace or at the path delimiter.
for (const header of ["a b c d ", "a b c d", "a b c d e"]) {
    check("listing",3,0,0,bytes(header+"\tCargo.toml\0"),loan(5,8))
}
check("paths",bad,0,3,2)
check("paths",3,1,3,3)
check("order",bad,1,words(2),bytes("a"),loan(1,4))
check("order",0,1,words(),bytes(""),loan(0,4))
check("candidates",bad,0,words(1,2),words(),bytes("a"),loan(1,4))
check("candidates",bad,0,words(1,0,1,0),words(),bytes("a"),loan(2,4))
check("candidates",bad,0,words(2,0),words(),bytes("a"),loan(1,4))
check("candidates",bad,0,words(1,0),words(2),bytes("a"),loan(1,4))
check("candidates",bad,0,words(1,0),words(),bytes("a"),loan(0,4))
for(const flags of [0,1]) {
    check("candidates",flags,0,words(1,flags),words(),bytes("a"),loan(1,4))
}
for(let i=0;i<5;i++){
    const fields=[0,0,0,0,0].map((_,j)=>words(i===j?2:1))
    check("workspace",2,...fields,bytes("a"),loan(2))
}
console.log(checks)
