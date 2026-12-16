// Exercise the public exports of either release Wasm module directly.
// Keep the ordered index across all 16 operations, reset other loans per row.
const assert = require('node:assert/strict')
const fs = require('node:fs')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
assert.equal(WebAssembly.Module.imports(mod).length, 0)
const k = new WebAssembly.Instance(mod).exports
const base = k.memory.grow(2) * 65536
const memory = Buffer.from(k.memory.buffer)
let cursor = base
function reserve(n) {
    const start = cursor
    cursor += Math.ceil(n / 8) * 8
    assert(cursor <= memory.length)
    memory.fill(0, start, cursor)
    return start
}
function slice(bytes, count = bytes.length) {
    const desc = reserve(8)
    const data = reserve(bytes.length)
    memory.writeUInt32LE(data, desc)
    memory.writeUInt32LE(count, desc+4)
    bytes.copy(memory, data)
    return desc
}
const bytes = n => slice(Buffer.alloc(n))
const text = s => slice(Buffer.from(s))
const ptr = desc => memory.readUInt32LE(desc)
const decoded = (desc,n) => memory.toString('utf8',ptr(desc),ptr(desc)+n)
function words(values) {
    const data = Buffer.alloc(8*values.length)
    values.forEach((v,i) => data.writeBigUInt64LE(BigInt(v),8*i))
    return slice(data,values.length)
}
const word = (desc,i) => memory.readBigUInt64LE(ptr(desc)+8*i)
const span = (start,n) => (BigInt(start)<<32n) | BigInt(n)
const size = Buffer.byteLength
function expect(name,width,answer,...args) {
    const out = reserve(8)
    const status = k['laser_lo_checks_'+name](...args,out)
    assert.equal(status,0,name)
    if (width===8) assert.equal(memory.readBigInt64LE(out),BigInt(answer),name)
    else assert.equal(memory.readUIntLE(out,width),Number(answer),name)
}
const rows = words(Array(48).fill(0))
const keys = bytes(64)
const start = cursor
function vectors(file) {
    return fs.readFileSync(__dirname+'/'+file+'.jsonl','utf8').trim().split('\n').map(s=>JSON.parse(s))
}
let count = 0
for (const [file,s,hits] of vectors('substitutes')) {
    cursor = start
    const lines = slice(Buffer.alloc(128),32)
    expect('substitutes',8,hits.length,text(file),text(s),lines)
    hits.forEach((line,i)=>assert.equal(memory.readUInt32LE(ptr(lines)+4*i),line))
    count++
}
for (const [tag,s,a,b,c] of vectors('extra')) {
    cursor = start
    const dst = bytes(64)
    const out = words(Array(64).fill(0))
    if (tag==='file') expect('inspect',4,b,text(s),text(a))
    else if (tag==='limit') {
        const flags = reserve(4)
        assert.equal(k.laser_lo_checks_inspect(text(s),text(a+'\n'.repeat(b)),flags),0)
        assert.equal(memory.readUInt32LE(flags)&15,c)
    } else if (tag==='path' || tag==='reserved' || tag==='digest') {
        expect(tag==='path'?'exemption_path':tag,1,a,text(s))
    } else if (tag==='under') {
        expect('eligible',1,b,text(s),text(a),text('x'),text('x'))
    } else if (tag==='scope') {
        expect('scope',8,16+size(s+a),text(s+a),size(s),bytes(256),dst)
        assert.equal(decoded(dst,64),b)
    } else if (tag==='key') {
        let pool=s, need=size(s)
        const names=[], fingerprints=[]
        for (const [name,print] of a) {
            names.push(span(size(pool),size(name)))
            pool+=name
            fingerprints.push(span(size(pool),size(print)))
            pool+=print
            need+=size(print)
        }
        expect('key',8,need,text(pool),size(s),words(names),words(fingerprints),bytes(256),dst)
        assert.equal(decoded(dst,64),b)
    } else if (tag==='owner') {
        expect('unowned',4,a,words([3n,span(3,5)]),text('srclib/x'),text(s))
    } else if (tag==='index') {
        expect('insert',8,a,rows,keys,text(s))
        assert.equal(word(rows,0),BigInt(b.length))
        b.forEach(([key,id],i)=>{
            expect('find',8,id,rows,keys,text(key))
            const range=word(rows,2+2*i)
            const at=ptr(keys)+Number(range>>32n)
            assert.equal(memory.toString('utf8',at,at+Number(range&0xffffffffn)),key)
            assert.equal(word(rows,3+2*i),BigInt(id))
        })
    } else if (tag==='privacy') {
        expect('privacy',4,a,text(s),dst)
        expect('author',4,b,text(s))
    } else if (tag==='normalize') {
        expect('target',8,a===null?-1:size(a),text('x'),text(''),text(s),1,dst)
        if (a!==null) assert.equal(decoded(dst,size(a)),a)
    } else if (tag==='diff' || tag==='include') {
        const diff=tag==='diff'
        expect(diff?'additions':'includes',8,diff?a:a.length,text(s),out)
        const want = diff?b:a.flatMap(([line,mode,index,n])=>[line,mode,span(index,n)])
        want.forEach((v,i)=>assert.equal(word(out,i),BigInt(v)))
    } else if (tag==='changes') {
        expect('format',8,b.reduce((x,y)=>x+y,0),Number(s),text(a),words([1,2,3,4,5,6,7,8]),dst)
        b.forEach((v,i)=>assert.equal(memory[ptr(dst)+i],v))
    } else if (tag==='hash') {
        expect('hash',1,true,text(s),dst)
        assert.equal(decoded(dst,64),a)
        expect('pack_valid',1,true,text(s),text(a.toUpperCase()))
    } else throw Error(tag)
    count++
}
console.log(count)
